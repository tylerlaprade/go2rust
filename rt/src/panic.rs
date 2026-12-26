//! Panics, runtime errors, defers and recover.

use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell, UnsafeCell};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::func::Frame;
use crate::iface::{Iface, Kind, Method, Receiver, Type, Val, Wrapper};
use crate::mem::{Ptr, Zero};
use crate::native::runtime::{PanicNilError, TypeAssertionError};
use crate::print::{Dyn, Printable};
use crate::string::GoString;

enum Unwinding {
    ReturningFrom { depth: usize },
    BackToGoexit { panic: usize },
    EndingGoroutine,
}

static UNRECOVERED: AtomicUsize = AtomicUsize::new(0);
static RUNNING_GO_CODE: AtomicUsize = AtomicUsize::new(0);
static CRASHES_STARTED: AtomicUsize = AtomicUsize::new(0);
static CRASHES_PRINTED: AtomicUsize = AtomicUsize::new(0);

struct Unrecovered;

impl Unrecovered {
    fn new() -> Unrecovered {
        UNRECOVERED.fetch_add(1, Ordering::SeqCst);
        Unrecovered
    }

    fn runs_go_code(&self) -> RunningGoCode {
        RUNNING_GO_CODE.fetch_add(1, Ordering::SeqCst);
        RunningGoCode
    }
}

struct RunningGoCode;

impl Drop for RunningGoCode {
    fn drop(&mut self) {
        RUNNING_GO_CODE.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Drop for Unrecovered {
    fn drop(&mut self) {
        UNRECOVERED.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(crate) fn start_crash() {
    CRASHES_STARTED.fetch_add(1, Ordering::SeqCst);
}

fn finish_crash() -> ! {
    if CRASHES_PRINTED.fetch_add(1, Ordering::SeqCst) + 1 < CRASHES_STARTED.load(Ordering::SeqCst) {
        wait_for_exit();
    }
    std::process::exit(2)
}

fn wait_for_exit() -> ! {
    loop {
        crate::sched::yield_now();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

pub(crate) fn let_crashes_finish() {
    let mut yields = 0;
    while yields < 1000 {
        let unrecovered = UNRECOVERED.load(Ordering::SeqCst);
        if unrecovered == 0 {
            break;
        }
        if RUNNING_GO_CODE.load(Ordering::SeqCst) >= unrecovered {
            yields += 1;
        }
        crate::sched::yield_a_turn_to_each_running_goroutine();
        std::thread::yield_now();
    }
    if CRASHES_STARTED.load(Ordering::SeqCst) != 0 {
        wait_for_exit();
    }
}

/// `panic(v)`.
pub fn go_panic(v: Iface) -> ! {
    // panic(nil) panics with a *runtime.PanicNilError, as Go's has since
    // 1.21.
    let v = if v.is_nil() { Iface::new(Ptr::new(PanicNilError::zero())) } else { v };
    start_panic(v)
}

/// The runtime's errors, with the Go type each has.
#[derive(Clone, Copy, PartialEq)]
pub struct RtError {
    pub msg: GoString,
}

fn rterror_error(v: Receiver) -> GoString {
    let e = v.get::<RtError>();
    GoString::lit_bytes(b"runtime error: ").concat(&e.msg)
}
fn plain_error(v: Receiver) -> GoString {
    v.get::<RtError>().msg
}
fn rterror_marker(_: Receiver) {}

macro_rules! rt_error_type {
    ($name:ident, $go:expr, $err:expr, $runtime:expr) => {
        pub static $name: Type = Type {
            name: $go,
            named: $go,
            pkg_path: "runtime",
            kind: Kind::String,
            given_size: 16,
            methods: {
                const ERROR: Method = Method { name: "Error() string", f: Wrapper::new(&($err as fn(Receiver) -> GoString)), typ: <fn(Receiver) -> GoString as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(Receiver) -> GoString> };
                const RUNTIME_ERROR: Method = Method { name: "RuntimeError()", f: Wrapper::new(&(rterror_marker as fn(Receiver))), typ: <fn(Receiver) as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(Receiver)> };
                if $runtime {
                    &[ERROR, RUNTIME_ERROR]
                } else {
                    &[ERROR]
                }
            },
            mnames: if $runtime { &["Error() string", "RuntimeError()"] } else { &["Error() string"] },
            given_eq: Some(crate::iface::eq_at::<RtError>),
            given_hash: None,
            from_parts: std::sync::OnceLock::new(),
            comparable_by_parts: false,
            zero: rterror_zero,
            elem: None,
            key: None,
            len: 0,
            fields: &[],
            params: &[],
            results: &[],
            variadic: false,
            sig: None,
            itab: false,
            chan_dir: 0,
            imethods: &[],
            itypes: &[],
            rsize: std::mem::size_of::<RtError>(),
            copy: crate::iface::copy_erased::<RtError>,
            boxv: crate::iface::box_erased::<RtError>,
            as_val: crate::iface::as_val_erased::<RtError>,
            rust: std::any::TypeId::of::<RtError>(),
            ops: crate::iface::Ops::None,
            ptr: None,
            slice_of: None,
            direct: false,
            abi: crate::abi::AbiSlot::new(),
        };
    };
}

impl Zero for RtError {
    fn zero() -> Self {
        RtError { msg: GoString::lit_bytes(b"") }
    }
}

fn rterror_zero() -> crate::mem::Gc<Val> {
    crate::mem::boxed(RtError::zero())
}

rt_error_type!(ERROR_STRING, "runtime.errorString", rterror_error, true);
rt_error_type!(BOUNDS_ERROR, "runtime.boundsError", rterror_error, true);
rt_error_type!(PLAIN_ERROR, "runtime.plainError", plain_error, true);
rt_error_type!(BUBBLE_DEADLOCK, "runtime.synctestDeadlockError", plain_error, false);

fn raise(t: &'static Type, msg: String) -> ! {
    go_panic(Iface::with_type(t, RtError { msg: GoString::from_str(&msg) }))
}

/// An error value like errors.New's, for natives that return an error.
pub fn error_value(msg: &str) -> Iface {
    Iface::with_type(&NATIVE_ERROR, RtError { msg: GoString::from_str(msg) })
}

fn native_error_error(v: Receiver) -> GoString {
    v.get::<RtError>().msg
}

pub static NATIVE_ERROR: Type = Type {
    name: "*errors.errorString",
    named: "",
    pkg_path: "",
    kind: Kind::Pointer,
    given_size: 8,
    methods: &[Method { name: "Error() string", f: Wrapper::new(&(native_error_error as fn(Receiver) -> GoString)), typ: <fn(Receiver) -> GoString as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(Receiver) -> GoString> }],
    mnames: &["Error() string"],
    given_eq: None,
    given_hash: None,
    from_parts: std::sync::OnceLock::new(),
    comparable_by_parts: false,
    zero: rterror_zero,
    elem: None,
    key: None,
    len: 0,
    fields: &[],
    params: &[],
    results: &[],
    variadic: false,
    sig: None,
    itab: false,
    chan_dir: 0,
    imethods: &[],
    itypes: &[],
    rsize: std::mem::size_of::<RtError>(),
    copy: crate::iface::copy_erased::<RtError>,
    boxv: crate::iface::box_erased::<RtError>,
            as_val: crate::iface::as_val_erased::<RtError>,
            rust: std::any::TypeId::of::<RtError>(),
    ops: crate::iface::Ops::None,
    ptr: None,
    slice_of: None,
    direct: false,
    abi: crate::abi::AbiSlot::new(),
};

/// A runtime error of type runtime.errorString.
pub fn runtime_error(msg: &str) -> ! {
    raise(&ERROR_STRING, msg.to_string())
}

pub fn plain_runtime_error(msg: &str) -> ! {
    raise(&PLAIN_ERROR, msg.to_string())
}

pub fn bubble_deadlock(msg: &str) -> ! {
    raise(&BUBBLE_DEADLOCK, msg.to_string())
}

#[cold]
pub fn nil_deref() -> ! {
    crate::sched::local().signal.set(Some(Signal::NilPointer));
    runtime_error(NIL_DEREFERENCE)
}

const NIL_DEREFERENCE: &str = "invalid memory address or nil pointer dereference";

#[derive(Clone, Copy)]
pub(crate) enum Signal {
    NilPointer,
    #[cfg(unix)]
    Fault(Fault),
}

impl Signal {
    fn line(self) -> String {
        match self {
            Signal::NilPointer => format!("[signal {} addr=0x0 pc={:#x}]\n", crate::platform::NIL_POINTER_SIGNAL, nil_deref as *const () as usize),
            #[cfg(unix)]
            Signal::Fault(f) => format!("[signal {} code={:#x} addr={:#x} pc={:#x}]\n", f.name(), f.code, f.address, f.pc),
        }
    }
}

#[cfg(unix)]
#[derive(Clone, Copy)]
pub(crate) struct Fault {
    pub(crate) bus: bool,
    pub(crate) code: i32,
    pub(crate) address: usize,
    pub(crate) pc: usize,
}

#[cfg(unix)]
impl Fault {
    pub(crate) fn name(&self) -> &'static str {
        if self.bus { "SIGBUS: bus error" } else { "SIGSEGV: segmentation violation" }
    }

    fn is_of_a_nil_pointer(&self) -> bool {
        self.address < 0x1000 && if self.bus { self.code == 2 } else { matches!(self.code, 0..=2) }
    }
}

#[cfg(unix)]
pub(crate) fn faulted(fault: Fault) -> ! {
    #[cfg(go_watches_variables)]
    if let Some(name) = crate::watched::variable_that_ended(fault.address as *const u8) {
        start_crash();
        crate::print::flush_stdout();
        eprintln!("fatal error: go2rust: a pointer outlived its variable, {}\n\n{}", String::from_utf8_lossy(name.as_bytes()), crate::lines::traceback());
        finish_crash()
    }
    let local = crate::sched::local();
    if cfg!(not(go_recovers_by_unwinding)) {
        if fault.is_of_a_nil_pointer() {
            local.signal.set(Some(Signal::Fault(fault)));
            runtime_error(NIL_DEREFERENCE)
        }
        if local.panics_on_fault.get() {
            local.signal.set(Some(Signal::Fault(fault)));
            go_panic(Iface::new(crate::native::runtime::ErrorAddressString { msg: GoString::lit(NIL_DEREFERENCE), addr: fault.address }))
        }
    }
    start_crash();
    crate::print::flush_stdout();
    eprintln!("unexpected fault address {:#x}\nfatal error: fault\n{}\n{}", fault.address, Signal::Fault(fault).line(), crate::lines::traceback_with_the_runtime());
    finish_crash()
}

/// A value method called through a nil pointer by the wrapper Go makes
/// for the pointer type's method set, through an interface or a method
/// expression: runtime.panicwrap's message, for the method `pkg.T.M`.
#[cold]
pub fn value_method_nil(method: &str, typ: &str) -> ! {
    plain_runtime_error(&format!("value method {method} called using nil *{typ} pointer"))
}

#[cold]
pub fn divide_by_zero() -> ! {
    runtime_error("integer divide by zero")
}

#[cold]
pub fn nil_map_write() -> ! {
    plain_runtime_error("assignment to entry in nil map")
}

#[cold]
pub fn negative_shift() -> ! {
    runtime_error("negative shift amount")
}

/// The kinds of runtime.boundsError.
#[derive(Clone, Copy)]
pub enum Bounds {
    Index,
    SliceAlen,
    SliceAcap,
    SliceB,
    Slice3Alen,
    Slice3Acap,
    Slice3B,
    Slice3C,
    Convert,
}

/// A bounds check failed: x against y, as Go words each case.
#[cold]
pub fn bounds(k: Bounds, x: isize, y: isize) -> ! {
    let msg = if x < 0 {
        match k {
            Bounds::Index => format!("index out of range [{}]", x),
            Bounds::SliceAlen | Bounds::SliceAcap => format!("slice bounds out of range [:{}]", x),
            Bounds::SliceB => format!("slice bounds out of range [{}:]", x),
            Bounds::Slice3Alen | Bounds::Slice3Acap => format!("slice bounds out of range [::{}]", x),
            Bounds::Slice3B => format!("slice bounds out of range [:{}:]", x),
            Bounds::Slice3C => format!("slice bounds out of range [{}::]", x),
            Bounds::Convert => format!("cannot convert slice with length {} to array or pointer to array with length {}", x, y),
        }
    } else {
        match k {
            Bounds::Index => format!("index out of range [{}] with length {}", x, y),
            Bounds::SliceAlen => format!("slice bounds out of range [:{}] with length {}", x, y),
            Bounds::SliceAcap => format!("slice bounds out of range [:{}] with capacity {}", x, y),
            Bounds::SliceB => format!("slice bounds out of range [{}:{}]", x, y),
            Bounds::Slice3Alen => format!("slice bounds out of range [::{}] with length {}", x, y),
            Bounds::Slice3Acap => format!("slice bounds out of range [::{}] with capacity {}", x, y),
            Bounds::Slice3B => format!("slice bounds out of range [:{}:{}]", x, y),
            Bounds::Slice3C => format!("slice bounds out of range [{}:{}:]", x, y),
            Bounds::Convert => format!("cannot convert slice with length {} to array or pointer to array with length {}", x, y),
        }
    };
    raise(&BOUNDS_ERROR, msg)
}

#[cold]
pub fn index_out_of_range(i: isize, len: isize) -> ! {
    bounds(Bounds::Index, i, len)
}

#[cold]
pub fn slice_bounds_string_hi(hi: isize, len: isize) -> ! {
    bounds(Bounds::SliceAlen, hi, len)
}

#[cold]
pub fn slice_bounds_lo_hi(lo: isize, hi: isize) -> ! {
    bounds(Bounds::SliceB, lo, hi)
}

/// A failed type assertion: `iface` is the static interface type, `have`
/// the dynamic type, `want` the asserted one, `missing` the method `have`
/// lacks when `want` is an interface.
#[cold]
pub fn type_assertion(iface: &str, have: Option<&'static Type>, want: &str, missing: Option<&str>) -> ! {
    let msg = match (have, missing) {
        // Go names the asserted interface's static type for x.(T), and
        // says only "interface" for x.(I) (its callers pass that).
        (None, _) => format!("interface conversion: {} is nil, not {}", iface, want),
        (Some(h), Some(m)) => format!("interface conversion: {} is not {}: missing method {}", h.name, want, m),
        (Some(h), None) => format!("interface conversion: {} is {}, not {}", iface, h.name, want),
    };
    go_panic(Iface::new(Ptr::new(TypeAssertionError { message: GoString::from_str(&msg) })))
}

/// A failed assertion to a concrete type, `want`. When the dynamic type
/// prints as the asserted one, Go says why they differ.
#[cold]
pub fn type_assertion_to(iface: &str, have: Option<&'static Type>, want: &'static Type) -> ! {
    match have {
        Some(h) if h.name == want.name => {
            // The package of a defined type, or of a pointer's.
            let pkg = |t: &'static Type| match (t.kind, t.elem) {
                (crate::iface::Kind::Pointer, Some(e)) if t.pkg_path.is_empty() => e().pkg_path,
                _ => t.pkg_path,
            };
            let why = if pkg(h) != pkg(want) { "types from different packages" } else { "types from different scopes" };
            let msg = format!("interface conversion: {} is {}, not {} ({})", iface, h.name, want.name, why);
            go_panic(Iface::new(Ptr::new(TypeAssertionError { message: GoString::from_str(&msg) })))
        }
        _ => type_assertion(iface, have, want.name, None),
    }
}

/// A panic in progress in this goroutine, while its defers run.
pub(crate) struct Panicking {
    value: Iface,
    goexit: bool,
    recovered: bool,
    began_in: usize,
    unrecovered: Option<Unrecovered>,
    running: Option<RunningGoCode>,
}

impl Panicking {
    fn begin(value: Iface, goexit: bool) -> usize {
        let began_in = depth_of(innermost());
        let unrecovered = (!goexit).then(Unrecovered::new);
        panics(|s| {
            let mut s = s.borrow_mut();
            s.push(Panicking { value, goexit, recovered: false, began_in, unrecovered, running: None });
            s.len() - 1
        })
    }
}

/// The goroutine's panics in progress, innermost last.
fn panics<R>(f: impl FnOnce(&RefCell<Vec<Panicking>>) -> R) -> R {
    f(&crate::sched::local().panics)
}

/// The panic, by its index in the goroutine's panics, whose deferred
/// call the runner is making: set for each call run_defers_panicking_
/// makes.
fn pending<R>(f: impl FnOnce(&Cell<Option<usize>>) -> R) -> R {
    f(&crate::sched::local().pending)
}

fn armed<R>(f: impl FnOnce(&Cell<Option<(usize, Callee)>>) -> R) -> R {
    f(&crate::sched::local().armed)
}

/// The function a deferred call calls, as far as it knows.
#[derive(Clone, Copy)]
pub(crate) enum Callee {
    /// A function or method by its Go name, or a function literal by its
    /// place (frameID).
    Name(&'static str),
    /// A function by the Rust type of its code (Frame::Code).
    Code(TypeId),
    /// Whichever function the call reaches first that checks: the method
    /// of an interface, a method value's, a literal's own body.
    First,
    Method(&'static Type, &'static str),
}

/// The first thing a deferred call of a func value does: name the function
/// the value's calls reach first (Func::frame).
pub fn deferred_func<F: ?Sized>(f: &crate::func::Func<F>) {
    arm(match f.frame() {
        Some(Frame::Code(t, _)) => Callee::Code(t),
        Some(Frame::Method(t, name)) => Callee::Method(t, name),
        Some(Frame::Named(id, _)) => Callee::Name(id),
        // Calling nil panics before any function runs.
        Some(Frame::First(_)) | None => Callee::First,
    });
}

pub fn deferred_method(t: Option<&'static Type>, name: &'static str) {
    arm(t.map_or(Callee::First, |t| Callee::Method(t, name)));
}

fn is_method_of(id: &str, t: &'static Type, name: &str) -> bool {
    fn without_arguments(s: &str) -> &str {
        s.split('[').next().unwrap_or(s)
    }
    fn has(t: &'static Type, receiver: &str, name: &str, seen: &mut Vec<&'static Type>) -> bool {
        let t = match (t.kind, t.elem) {
            (Kind::Pointer, Some(elem)) => elem(),
            _ => t,
        };
        if seen.iter().any(|s| std::ptr::eq(*s, t)) {
            return false;
        }
        seen.push(t);
        let promotes = |m: &&str| m.split('(').next() == Some(name);
        receiver.strip_prefix(t.pkg_path).and_then(|r| r.strip_prefix('.')) == Some(without_arguments(t.named))
            || (t.kind == Kind::Interface && t.imethods.iter().any(promotes))
            || t.fields.iter().any(|f| f.embedded && has((f.typ)(), receiver, name, seen))
    }
    let Some((receiver, method)) = id.rsplit_once('.') else { return false };
    let receiver = receiver.strip_prefix('(').and_then(|r| r.strip_suffix(')')).map_or(receiver, |r| r.strip_prefix('*').unwrap_or(r));
    method == name && has(t, without_arguments(receiver), name, &mut Vec::new())
}

fn arm(callee: Callee) {
    if let Some(pi) = pending(|p| p.take()) {
        armed(|a| a.set(Some((pi, callee))));
    }
}

/// What a function literal that calls recover() does on entry: when the
/// panic runner called it as a deferred call, the panic it may recover.
/// Go's recover stops a panic only when the deferred function calls it
/// directly, not a function that one calls.
pub fn deferred_frame(id: &'static str) -> Option<usize> {
    claim(|c| match c {
        Callee::Name(n) => n == id,
        Callee::Method(t, name) => is_method_of(id, t, name),
        Callee::Code(_) => false,
        Callee::First => true,
    })
}

/// What a named function that calls recover() does on entry: as
/// deferred_frame, for the function `me`, which a deferred call names by
/// its Go name, or a deferred func value by its code.
pub fn deferred_frame_of<F: 'static>(id: &'static str, _me: F) -> Option<usize> {
    claim(|c| match c {
        Callee::Name(n) => n == id,
        Callee::Code(t) => t == TypeId::of::<F>(),
        Callee::Method(..) => false,
        Callee::First => true,
    })
}

fn claim(is_me: impl Fn(Callee) -> bool) -> Option<usize> {
    armed(|a| match a.get() {
        Some((pi, callee)) if is_me(callee) => {
            a.set(None);
            Some(pi)
        }
        _ => None,
    })
}

pub fn deferred_recover(frame: Option<usize>) {
    if pending(|p| p.get()).is_none() {
        recover(frame);
    }
}

/// The runner is between deferred calls: none is armed.
fn disarm() {
    pending(|p| p.set(None));
    armed(|a| a.set(None));
}

const CAPTURED_WORDS: usize = 4;

struct Call {
    callee: Option<&'static str>,
    captured: [std::mem::MaybeUninit<usize>; CAPTURED_WORDS],
    take: unsafe fn(*mut usize, run: bool),
}

impl Call {
    #[inline]
    fn write<F: FnOnce() + 'static>(slot: &mut std::mem::MaybeUninit<Call>, callee: Option<&'static str>, f: F) {
        unsafe fn take<F: FnOnce()>(captured: *mut usize, run: bool) {
            let f = unsafe { captured.cast::<F>().read() };
            if run {
                f()
            }
        }
        if size_of::<F>() > size_of::<[usize; CAPTURED_WORDS]>() || align_of::<F>() > align_of::<usize>() {
            return Call::write(slot, callee, Box::new(f) as Box<dyn FnOnce()>);
        }
        let call = slot.as_mut_ptr();
        unsafe {
            (&raw mut (*call).callee).write(callee);
            (&raw mut (*call).captured).cast::<F>().write(f);
            (&raw mut (*call).take).write(take::<F>);
        }
    }

    fn new<F: FnOnce() + 'static>(callee: Option<&'static str>, f: F) -> Call {
        let mut call = std::mem::MaybeUninit::uninit();
        Call::write(&mut call, callee, f);
        unsafe { call.assume_init() }
    }

    fn run(self) {
        let mut call = std::mem::ManuallyDrop::new(self);
        unsafe { (call.take)(call.captured.as_mut_ptr().cast(), true) }
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        unsafe { (self.take)(self.captured.as_mut_ptr().cast(), false) }
    }
}

/// The deferred calls of one function, run last first.
#[repr(C, align(16))]
pub struct Defers {
    local: &'static crate::sched::Local,
    first: UnsafeCell<std::mem::MaybeUninit<Call>>,
    more: RefCell<Vec<Call>>,
    range: Cell<Option<RangeDefers>>,
    outer: *const Defers,
    depth: usize,
    has_first: Cell<bool>,
    #[cfg(not(go_recovers_by_unwinding))]
    has_landing: bool,
}

#[cfg(not(go_recovers_by_unwinding))]
#[repr(C)]
struct DefersWithLanding {
    defers: Defers,
    landing: crate::landing::Landing,
}

enum Left {
    Returned,
    #[cfg(not(go_recovers_by_unwinding))]
    Landed,
    Unwound(Box<dyn Any + Send>),
}

impl Defers {
    #[inline]
    fn inside(local: &'static crate::sched::Local, #[cfg(not(go_recovers_by_unwinding))] has_landing: bool) -> Defers {
        let outer = local.defers.get();
        Defers { local, first: UnsafeCell::new(std::mem::MaybeUninit::uninit()), has_first: Cell::new(false), more: RefCell::new(Vec::new()), range: Cell::new(None), outer, depth: depth_of(outer) + 1, #[cfg(not(go_recovers_by_unwinding))] has_landing }
    }

    #[inline]
    pub fn push(&self, callee: &'static str, f: impl FnOnce() + 'static) {
        self.write(Some(callee), f)
    }

    #[inline]
    pub fn push_any(&self, f: impl FnOnce() + 'static) {
        self.write(None, f)
    }

    #[inline]
    fn write(&self, callee: Option<&'static str>, f: impl FnOnce() + 'static) {
        if self.has_first.get() {
            return self.more.borrow_mut().push(Call::new(callee, f));
        }
        Call::write(unsafe { &mut *self.first.get() }, callee, f);
        self.has_first.set(true)
    }

    #[inline]
    fn run_only(&self) -> bool {
        if self.range.get().is_some() || !self.more.borrow().is_empty() {
            return false;
        }
        if self.has_first.replace(false) {
            self.local.pending.set(None);
            self.local.armed.set(None);
            let call = unsafe { (*self.first.get()).assume_init_mut() };
            unsafe { (call.take)(call.captured.as_mut_ptr().cast(), true) }
        }
        true
    }

    fn add(&self, call: Call) {
        if self.has_first.replace(true) {
            self.more.borrow_mut().push(call)
        } else {
            unsafe { (*self.first.get()).write(call) };
        }
    }

    fn pop(&self) -> Option<Call> {
        if let Some(call) = self.range.get().and_then(RangeDefers::pop) {
            return Some(call);
        }
        if !self.has_first.get() {
            return None;
        }
        let last = self.more.borrow_mut().pop();
        last.or_else(|| {
            self.has_first.set(false);
            Some(unsafe { (*self.first.get()).assume_init_read() })
        })
    }

    #[cfg(not(go_recovers_by_unwinding))]
    #[inline]
    unsafe fn landing<'a>(at: *const Defers) -> Option<&'a crate::landing::Landing> {
        unsafe { (*at).has_landing.then(|| &(*at.cast::<DefersWithLanding>()).landing) }
    }

    unsafe fn leave(at: *const Defers, f: impl FnOnce()) -> Left {
        #[cfg(not(go_recovers_by_unwinding))]
        if let Some(landing) = unsafe { Defers::landing(at) } {
            return leave_or_land(landing, f);
        }
        leave_by_unwinding(f)
    }

    #[cold]
    #[inline(never)]
    unsafe fn finish(at: *const Defers, mut left: Left) {
        loop {
            left = match left {
                Left::Returned => break,
                #[cfg(not(go_recovers_by_unwinding))]
                Left::Landed => unsafe { Defers::run_the_rest(at) },
                Left::Unwound(p) => unsafe { Defers::caught(at, p) },
            }
        }
    }

    unsafe fn run_the_rest(at: *const Defers) -> Left {
        let d = unsafe { &*at };
        d.local.defers.set(at);
        unsafe { Defers::leave(at, || run_defers(d)) }
    }

    unsafe fn caught(at: *const Defers, p: Box<dyn Any + Send>) -> Left {
        let d = unsafe { &*at };
        match p.downcast::<Unwinding>() {
            Ok(u) if matches!(*u, Unwinding::ReturningFrom { depth } if depth == d.depth) => unsafe { Defers::run_the_rest(at) },
            Ok(u) => {
                d.local.defers.set(d.outer);
                resume_unwind(u)
            }
            Err(p) => {
                d.local.defers.set(at);
                unsafe { Defers::leave(at, || start_panic(internal_error(p))) }
            }
        }
    }
}

#[inline]
fn leave_by_unwinding(f: impl FnOnce()) -> Left {
    catch(f).map_or_else(Left::Unwound, |()| Left::Returned)
}

#[cfg(not(go_recovers_by_unwinding))]
#[inline]
fn leave_or_land(landing: &crate::landing::Landing, f: impl FnOnce()) -> Left {
    landing.run(|| leave_by_unwinding(f)).unwrap_or(Left::Landed)
}

impl Drop for Defers {
    #[inline]
    fn drop(&mut self) {
        if self.has_first.get() {
            unsafe { self.first.get_mut().assume_init_drop() }
        }
    }
}

fn innermost() -> *const Defers {
    crate::sched::local().defers.get()
}

fn set_innermost(d: *const Defers) {
    crate::sched::local().defers.set(d)
}

#[inline]
fn depth_of(d: *const Defers) -> usize {
    unsafe { d.as_ref() }.map_or(0, |d| d.depth)
}

pub fn defer_scope(body: impl FnOnce(&Defers)) {
    let d = Defers::inside(crate::sched::local(), #[cfg(not(go_recovers_by_unwinding))] false);
    d.local.defers.set(&d);
    let returned = catch(|| {
        body(&d);
        run_defers(&d)
    });
    if let Err(p) = returned {
        unsafe { Defers::finish(&d, Left::Unwound(p)) }
    }
    d.local.defers.set(d.outer);
}

#[cfg(go_recovers_by_unwinding)]
pub fn recovering_defer_scope(body: impl FnOnce(&Defers)) {
    defer_scope(body)
}

#[cfg(not(go_recovers_by_unwinding))]
pub fn recovering_defer_scope(body: impl FnOnce(&Defers)) {
    let scope = DefersWithLanding { defers: Defers::inside(crate::sched::local(), true), landing: crate::landing::Landing::new() };
    let at = (&raw const scope).cast::<Defers>();
    let d = &scope.defers;
    d.local.defers.set(at);
    let left = leave_or_land(&scope.landing, || {
        body(d);
        run_defers(d)
    });
    if !matches!(left, Left::Returned) {
        unsafe { Defers::finish(at, left) }
    }
    d.local.defers.set(d.outer);
}

/// The calls deferred in the body of a range over a function: the body
/// is a closure, and its deferred calls are the function's, so they wait
/// here until the range ends and move to the function's list.
#[derive(Clone, Copy)]
pub struct RangeDefers(crate::mem::Gc<std::sync::Mutex<RangeCalls>>);

struct RangeCall(Call);

unsafe impl Send for RangeCall {}

#[derive(Default)]
struct RangeCalls {
    calls: Vec<RangeCall>,
    range: Option<RangeDefers>,
}

impl Default for RangeDefers {
    fn default() -> Self {
        RangeDefers(crate::mem::Gc::new(std::sync::Mutex::default()))
    }
}

impl RangeDefers {
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, RangeCalls> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn push(&self, callee: &'static str, f: impl FnOnce() + Send + 'static) {
        self.state().calls.push(RangeCall(Call::new(Some(callee), f)))
    }

    pub fn push_any(&self, f: impl FnOnce() + Send + 'static) {
        self.state().calls.push(RangeCall(Call::new(None, f)))
    }

    fn pop(self) -> Option<Call> {
        let inner = self.state().range;
        match inner.and_then(RangeDefers::pop) {
            Some(call) => Some(call),
            None => self.state().calls.pop().map(|call| call.0),
        }
    }

    fn take(self) -> Vec<RangeCall> {
        let RangeCalls { mut calls, range } = std::mem::take(&mut *self.state());
        if let Some(skipped) = range {
            calls.extend(skipped.take());
        }
        calls
    }

    /// Moves the deferred calls to the function's list when the guard
    /// drops: when the range ends, also by a panic.
    pub fn flush_on_drop<'a>(&self, d: &'a Defers) -> FlushDefers<'a> {
        d.range.set(Some(*self));
        FlushDefers { from: *self, to: DeferTarget::Function(d) }
    }

    /// As flush_on_drop, to the list of the range around this one.
    pub fn flush_on_drop_to(&self, r: &RangeDefers) -> FlushDefers<'static> {
        r.state().range = Some(*self);
        FlushDefers { from: *self, to: DeferTarget::Range(*r) }
    }
}

enum DeferTarget<'a> {
    Function(&'a Defers),
    Range(RangeDefers),
}

pub struct FlushDefers<'a> {
    from: RangeDefers,
    to: DeferTarget<'a>,
}

impl Drop for FlushDefers<'_> {
    fn drop(&mut self) {
        let calls = self.from.take();
        match &self.to {
            DeferTarget::Function(d) => {
                d.range.set(None);
                calls.into_iter().for_each(|call| d.add(call.0));
            }
            DeferTarget::Range(r) => {
                let mut r = r.state();
                r.range = None;
                r.calls.extend(calls);
            }
        }
    }
}

#[inline(always)]
fn run_calls(d: &Defers) {
    if d.run_only() {
        return;
    }
    if let Some(last) = d.pop() {
        // A deferred call on a return recovers nothing.
        d.local.pending.set(None);
        d.local.armed.set(None);
        last.run();
        while let Some(call) = d.pop() {
            call.run()
        }
    }
}

/// Runs a function's deferred calls as it returns normally.
#[inline]
pub fn run_defers(d: &Defers) {
    run_calls(d)
}

#[inline]
pub fn run_defers_at_return(d: &Defers) {
    run_calls(d)
}

fn internal_error(p: Box<dyn Any + Send>) -> Iface {
    let msg = if let Some(s) = p.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    };
    Iface::with_type(&crate::types::STRING, GoString::from_str(&format!("go2rust internal: {}", msg)))
}

fn stands_for_goexit(v: &Iface) -> bool {
    v.is_nil()
}

#[inline(always)]
fn run_deferred_calls(panic: usize) -> Option<usize> {
    let mut at = innermost();
    while let Some(d) = unsafe { at.as_ref() } {
        while let Some(call) = d.pop() {
            disarm();
            pending(|p| p.set(Some(panic)));
            if let Some(callee) = call.callee {
                arm(Callee::Name(callee));
            }
            panics(|s| {
                let p = &mut s.borrow_mut()[panic];
                p.running = p.unrecovered.as_ref().map(Unrecovered::runs_go_code);
            });
            call.run();
            panics(|s| s.borrow_mut()[panic].running = None);
            disarm();
            if panics(|s| s.borrow()[panic].recovered) {
                return Some(d.depth);
            }
        }
        at = d.outer;
    }
    None
}

#[inline(never)]
fn run_defers_panicking_(panic: usize) -> Option<usize> {
    run_deferred_calls(panic)
}

#[inline(never)]
fn run_defers_exiting_(panic: usize) {
    run_deferred_calls(panic);
}

fn start_panic(value: Iface) -> ! {
    match run_defers_panicking_(Panicking::begin(value, false)) {
        Some(depth) => return_from(depth),
        None => die(),
    }
}

#[cfg(any(go_reports_skipped_drops, not(go_recovers_by_unwinding)))]
fn scope_at(depth: usize) -> *const Defers {
    let mut at = innermost();
    while let Some(d) = unsafe { at.as_ref() }.filter(|d| d.depth != depth) {
        at = d.outer;
    }
    at
}

#[cfg(not(go_recovers_by_unwinding))]
#[inline(never)]
fn land_if_possible(depth: usize) {
    if let Some(landing) = unsafe { Defers::landing(scope_at(depth)) } {
        unsafe { landing.land() }
    }
}

#[inline(never)]
fn drop_panics_since(depth: usize) -> Unwinding {
    panics(|s| {
        let mut s = s.borrow_mut();
        while let Some(p) = s.last().filter(|p| p.began_in >= depth) {
            if p.goexit {
                return Unwinding::BackToGoexit { panic: s.len() - 1 };
            }
            s.pop();
        }
        if s.is_empty() {
            crate::sched::local().signal.set(None);
        }
        Unwinding::ReturningFrom { depth }
    })
}

#[inline(never)]
fn land_or_choose_unwinding(depth: usize) -> Unwinding {
    let to = drop_panics_since(depth);
    #[cfg(go_reports_skipped_drops)]
    if let Unwinding::ReturningFrom { depth } = to {
        crate::skipped_drops::report_frames_below(scope_at(depth));
    }
    #[cfg(not(go_recovers_by_unwinding))]
    if matches!(to, Unwinding::ReturningFrom { .. }) {
        land_if_possible(depth)
    }
    to
}

fn return_from(depth: usize) -> ! {
    #[cfg(go_reports_skipped_drops)]
    let _planted = crate::skipped_drops::Planted;
    let to = land_or_choose_unwinding(depth);
    resume_unwind(Box::new(to))
}

/// `recover()` in a function whose entry found `frame` (deferred_frame):
/// the panic, when that function is the deferred call the panic's runner
/// is making, and recover has not already stopped it.
pub fn recover(frame: Option<usize>) -> Iface {
    let Some(pi) = frame else { return Iface::zero() };
    panics(|s| {
        let mut s = s.borrow_mut();
        let top = s.len().checked_sub(1);
        match s.last_mut() {
            Some(t) if top == Some(pi) && !t.recovered && !t.goexit => {
                t.recovered = true;
                t.value.clone()
            }
            _ => Iface::zero(),
        }
    })
}


fn catch<R>(f: impl FnOnce() -> R) -> Result<R, Box<dyn Any + Send>> {
    catch_unwind(AssertUnwindSafe(f))
}

pub(crate) fn recover_in_runtime() -> Iface {
    arm(Callee::First);
    recover(claim(|_| true))
}

/// runtime.Goexit.
pub fn goexit() -> ! {
    let at = innermost();
    let panic = Panicking::begin(Iface::zero(), true);
    let mut r = catch(|| run_defers_exiting_(panic));
    while let Err(p) = r {
        r = match p.downcast::<Unwinding>() {
            Ok(u) if matches!(*u, Unwinding::BackToGoexit { panic: p } if p == panic) => {
                set_innermost(at);
                catch(|| run_defers_exiting_(panic))
            }
            Ok(u) => resume_unwind(u),
            Err(p) => {
                set_innermost(at);
                catch(|| start_panic(internal_error(p)))
            }
        };
    }
    panics(|s| s.borrow_mut().clear());
    resume_unwind(Box::new(Unwinding::EndingGoroutine))
}

/// The text Go prints after "panic: " for a panic value.
fn panic_text(v: &Iface) -> Vec<u8> {
    let Some(t) = v.t else { return b"nil".to_vec() };
    for name in ["Error() string", "String() string"] {
        if t.method(name).is_some() {
            return v.method::<fn(Receiver) -> GoString>(name)(v.receiver()).as_bytes().to_vec();
        }
    }
    let (open, close) = match t.kind {
        Kind::Bool | Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64 => ("(", ")"),
        Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32 | Kind::Uint64 | Kind::Uintptr | Kind::Float32 | Kind::Float64 => ("(", ")"),
        Kind::Complex64 | Kind::Complex128 => ("", ""),
        Kind::String => ("(\"", "\")"),
        Kind::Array | Kind::Chan | Kind::Func | Kind::Interface | Kind::Map | Kind::Pointer | Kind::Slice | Kind::Struct | Kind::UnsafePointer => {
            return format!("({}) {:#x}", t.name, v.word_gc_holds()).into_bytes();
        }
        Kind::Invalid => unreachable!("go2rust: {} has no kind", t.name),
    };
    let mut value = Vec::new();
    Dyn(v.clone()).print_to(&mut value);
    if t.pkg_path.is_empty() {
        return value;
    }
    [t.name.as_bytes(), open.as_bytes(), &value, close.as_bytes()].concat()
}

fn indented(text: &[u8]) -> Vec<u8> {
    text.split_inclusive(|&b| b == b'\n').flat_map(|line| line.iter().copied().chain(line.ends_with(b"\n").then_some(b'\t'))).collect()
}

fn panic_lines(chain: &[(Iface, bool)]) -> Vec<u8> {
    let same_words = |a: &Iface, b: &Iface| match (a.t, b.t) {
        (Some(x), Some(y)) => std::ptr::eq(x, y) && a.word_gc_holds() == b.word_gc_holds(),
        (x, y) => x.is_none() && y.is_none(),
    };
    let repanics = |i: usize| i > 0 && i < chain.len() && same_words(&chain[i - 1].0, &chain[i].0);
    let newest_first: Vec<(usize, Option<Vec<u8>>)> = (0..chain.len()).rev().filter(|&i| !repanics(i)).map(|i| (i, (!stands_for_goexit(&chain[i].0)).then(|| indented(&panic_text(&chain[i].0))))).collect();
    let mut s = Vec::new();
    for (i, text) in newest_first.iter().rev() {
        if *i > 0 && !stands_for_goexit(&chain[i - 1].0) {
            s.push(b'\t');
        }
        let Some(text) = text else { continue };
        s.extend_from_slice(b"panic: ");
        s.extend_from_slice(text);
        s.extend_from_slice(match (chain[*i].1, repanics(i + 1)) {
            (true, true) => b" [recovered, repanicked]".as_slice(),
            (true, false) => b" [recovered]",
            (false, _) => b"",
        });
        s.push(b'\n');
    }
    s
}

/// Prints an unrecovered panic the way Go's runtime does and exits with
/// status 2.
fn die() -> ! {
    use std::io::Write;
    let running = panics(|s| s.borrow().last().and_then(|p| p.unrecovered.as_ref().map(Unrecovered::runs_go_code)));
    let chain: Vec<_> = panics(|s| s.borrow().iter().map(|p| (p.value.clone(), p.recovered)).collect());
    let caught = Ptr::new(Iface::zero());
    let mut lines = None;
    recovering_defer_scope(|d| {
        d.push_any(move || caught.store(recover_in_runtime()));
        lines = Some(panic_lines(&chain));
    });
    let Some(mut s) = lines else {
        let inner = caught.load();
        let what = match inner.t {
            Some(t) if std::ptr::eq(t.runtime(), &crate::types::STRING) => inner.assert::<GoString>().as_bytes().to_vec(),
            Some(t) => format!("type {}", t.name).into_bytes(),
            None => b"type nil".to_vec(),
        };
        crate::native::fatal(&GoString::from_bytes(&[b"panic while printing panic value: ", indented(&what).as_slice()].concat()))
    };
    start_crash();
    drop(running);
    panics(|s| s.borrow_mut().iter_mut().for_each(|p| p.unrecovered = None));
    if let Some(signal) = crate::sched::local().signal.get() {
        s.extend_from_slice(signal.line().as_bytes());
    }
    s.push(b'\n');
    s.extend_from_slice(crate::lines::traceback().as_bytes());
    crate::print::flush_stdout();
    let _ = std::io::stderr().write_all(&s);
    finish_crash()
}

/// Installs the hook that keeps Rust from printing its own panic message.
pub fn install_hook() {
    std::panic::set_hook(Box::new(|info| {
        if info.payload().is::<Unwinding>() {
            return;
        }
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            String::new()
        };
        let loc = info.location().map(|l| format!(" at {}:{}", l.file(), l.line())).unwrap_or_default();
        eprintln!("go2rust internal panic: {}{}", msg, loc);
    }));
}

pub enum Ended {
    Returned,
    Goexit,
}

/// Runs a goroutine's body: an unrecovered panic ends the program.
pub fn run_goroutine(f: impl FnOnce()) -> Ended {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(()) => Ended::Returned,
        Err(p) => match p.downcast::<Unwinding>() {
            Ok(_) => Ended::Goexit,
            Err(p) => start_panic(internal_error(p)),
        },
    }
}

/// A value method called through a nil pointer.
#[cold]
pub fn nil_method(_typ: crate::string::GoString, _method: crate::string::GoString) -> ! {
    nil_deref()
}

/// A Go function with no Go body that the runtime does not provide yet.
#[cold]
pub fn unimplemented_native(name: &str) -> ! {
    panic!("go2rust v2: no native implementation of {}", name)
}
