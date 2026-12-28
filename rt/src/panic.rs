//! Panics, runtime errors, defers and recover.

use crate::slice::Index;
use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell, UnsafeCell};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::func::Frame;
use crate::iface::{Iface, Kind, Method, Receiver, Type, Val, Wrapper};
use crate::mem::{Ptr, Zero};
pub use crate::native::runtime::BoundsErrorCode as Bounds;
use crate::native::runtime::{boundsError, errorString, plainError, synctestBubble, synctestDeadlockError, PanicNilError, TypeAssertionError};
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

/// The error a native returns (error_value).
#[derive(Clone, Copy, PartialEq)]
pub struct RtError {
    pub msg: GoString,
}

impl Zero for RtError {
    fn zero() -> Self {
        RtError { msg: GoString::lit_bytes(b"") }
    }
}

fn rterror_zero() -> crate::mem::Gc<Val> {
    crate::mem::boxed(RtError::zero())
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
    number: "",
    kind: Kind::Pointer,
    given_size: 8,
    methods: &[Method { name: "Error() string", f: Wrapper::new(&(native_error_error as fn(Receiver) -> GoString)), typ: <fn(Receiver) -> GoString as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(Receiver) -> GoString> }],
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
    go_panic(Iface::new(errorString(GoString::from_str(msg))))
}

pub fn plain_runtime_error(msg: &str) -> ! {
    go_panic(Iface::new(plainError(GoString::from_str(msg))))
}

pub fn bubble_deadlock(msg: &str) -> ! {
    go_panic(Iface::new(synctestDeadlockError { reason: GoString::from_str(msg), bubble: Ptr::new(synctestBubble {}) }))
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

#[cfg(unix)]
impl Signal {
    fn line(self) -> String {
        match self {
            Signal::NilPointer => format!("[signal {} addr=0x0 pc={:#x}]\n", crate::platform::NIL_POINTER_SIGNAL, nil_deref as *const () as usize),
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
    let local = crate::sched::local();
    if cfg!(not(go_recovers_by_unwinding)) {
        if fault.is_of_a_nil_pointer() {
            local.signal.set(Some(Signal::Fault(fault)));
            runtime_error(NIL_DEREFERENCE)
        }
        if local.panics_on_fault.get() {
            local.signal.set(Some(Signal::Fault(fault)));
            go_panic(Iface::new(crate::native::runtime::errorAddressString { msg: GoString::lit(NIL_DEREFERENCE), addr: crate::types::Uintptr(fault.address) }))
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

/// A bounds check failed: x against y, as Go words each case.
#[cold]
pub fn bounds(k: Bounds, i: impl Index, y: isize) -> ! {
    bounds_of(k, i.at(), k != Bounds::Convert && signed(i), y)
}

fn signed<I: Index>(_: I) -> bool {
    I::SIGNED
}

/// The same of an int, or, not `signed`, of an unsigned number's bits.
#[cold]
pub fn bounds_of(code: Bounds, x: isize, signed: bool, y: isize) -> ! {
    go_panic(Iface::new(boundsError { x: x as i64, y, signed, code }))
}

#[cold]
pub fn index_out_of_range(i: impl Index, len: isize) -> ! {
    bounds(Bounds::Index, i, len)
}

/// A failed type assertion: of a value of the interface type `iface`,
/// which Go gives only for an assertion to a concrete type, whose dynamic
/// type is `have`, to `want`. `missing` is the method `have` lacks when
/// `want` is an interface.
#[cold]
pub fn type_assertion(iface: Option<&'static Type>, have: Option<&'static Type>, want: &'static Type, missing: Option<&str>) -> ! {
    go_panic(Iface::new(Ptr::new(TypeAssertionError::new(iface, have, want, missing.unwrap_or_default()))))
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

/// The variables a function's results are in, which its deferred calls can
/// read and change: `()` for a result that none of them can.
pub trait ResultVars<T>: Copy {
    fn hold(self, returned: T);
    fn or_left(self, returned: T) -> T;
}

pub trait NamedResults<T>: ResultVars<T> {
    fn held(self) -> T;
}

impl<T> ResultVars<T> for () {
    #[inline]
    fn hold(self, _: T) {}
    #[inline]
    fn or_left(self, returned: T) -> T {
        returned
    }
}

impl<T: Copy> ResultVars<T> for Ptr<T> {
    #[inline]
    fn hold(self, returned: T) {
        Ptr::store(&self, returned)
    }
    #[inline]
    fn or_left(self, _: T) -> T {
        Ptr::load(&self)
    }
}

impl<T: Copy> NamedResults<T> for Ptr<T> {
    #[inline]
    fn held(self) -> T {
        Ptr::load(&self)
    }
}

macro_rules! result_vars {
    ($first:ident $first_type:ident $first_value:ident $($var:ident $type:ident $value:ident)*) => {
        impl<$first_type, $($type,)* $first: ResultVars<$first_type>, $($var: ResultVars<$type>),*> ResultVars<($first_type, $($type,)*)> for ($first, $($var,)*) {
            #[inline]
            #[allow(non_snake_case)]
            fn hold(self, ($first_value, $($value,)*): ($first_type, $($type,)*)) {
                let ($first, $($var,)*) = self;
                $first.hold($first_value);
                $($var.hold($value);)*
            }
            #[inline]
            #[allow(non_snake_case)]
            fn or_left(self, ($first_value, $($value,)*): ($first_type, $($type,)*)) -> ($first_type, $($type,)*) {
                let ($first, $($var,)*) = self;
                ($first.or_left($first_value), $($var.or_left($value),)*)
            }
        }
        impl<$first_type, $($type,)* $first: NamedResults<$first_type>, $($var: NamedResults<$type>),*> NamedResults<($first_type, $($type,)*)> for ($first, $($var,)*) {
            #[inline]
            #[allow(non_snake_case)]
            fn held(self) -> ($first_type, $($type,)*) {
                let ($first, $($var,)*) = self;
                ($first.held(), $($var.held(),)*)
            }
        }
        result_vars!($($var $type $value)*);
    };
    () => {};
}
result_vars!(
    V1 T1 v1
    V2 T2 v2
    V3 T3 v3
    V4 T4 v4
    V5 T5 v5
    V6 T6 v6
    V7 T7 v7
    V8 T8 v8
    V9 T9 v9
    V10 T10 v10
    V11 T11 v11
    V12 T12 v12
    V13 T13 v13
    V14 T14 v14
    V15 T15 v15
    V16 T16 v16
    V17 T17 v17
    V18 T18 v18
    V19 T19 v19
    V20 T20 v20
    V21 T21 v21
    V22 T22 v22
    V23 T23 v23
    V24 T24 v24
    V25 T25 v25
    V26 T26 v26
    V27 T27 v27
    V28 T28 v28
    V29 T29 v29
    V30 T30 v30
    V31 T31 v31
    V32 T32 v32
);

/// Runs a function's body, then the calls it deferred. The function returns
/// what its body did, or zeros when a deferred call stopped a panic of the
/// body's.
pub fn defer_scope<T: Zero + Copy>(body: impl FnOnce(&Defers) -> T) -> T {
    try_defer_returning((), body).unwrap_or_else(T::zero)
}

pub fn recovering_defer_scope<T: Zero + Copy>(body: impl FnOnce(&Defers) -> T) -> T {
    recovering_try_defer_returning((), body).unwrap_or_else(T::zero)
}

/// As defer_scope, for a function whose deferred calls can change its
/// results: it returns what the variables hold after them.
pub fn defer_returning<T: Copy, R: NamedResults<T>>(results: R, body: impl FnOnce(&Defers) -> T) -> T {
    try_defer_returning(results, body);
    results.held()
}

pub fn recovering_defer_returning<T: Copy, R: NamedResults<T>>(results: R, body: impl FnOnce(&Defers) -> T) -> T {
    recovering_try_defer_returning(results, body);
    results.held()
}

/// As defer_returning, for a function with results that only its body can
/// change: None when a deferred call stopped a panic of the body's, which
/// leaves them as they were.
pub fn try_defer_returning<T: Copy, R: ResultVars<T>>(results: R, body: impl FnOnce(&Defers) -> T) -> Option<T> {
    let mut returned = None;
    let d = Defers::inside(crate::sched::local(), #[cfg(not(go_recovers_by_unwinding))] false);
    d.local.defers.set(&d);
    let left = catch(|| {
        let values = body(&d);
        results.hold(values);
        returned = Some(values);
        run_defers(&d)
    });
    if let Err(p) = left {
        unsafe { Defers::finish(&d, Left::Unwound(p)) }
    }
    d.local.defers.set(d.outer);
    returned.map(|values| results.or_left(values))
}

#[cfg(go_recovers_by_unwinding)]
pub fn recovering_try_defer_returning<T: Copy, R: ResultVars<T>>(results: R, body: impl FnOnce(&Defers) -> T) -> Option<T> {
    try_defer_returning(results, body)
}

#[cfg(not(go_recovers_by_unwinding))]
pub fn recovering_try_defer_returning<T: Copy, R: ResultVars<T>>(results: R, body: impl FnOnce(&Defers) -> T) -> Option<T> {
    let mut returned = None;
    let scope = DefersWithLanding { defers: Defers::inside(crate::sched::local(), true), landing: crate::landing::Landing::new() };
    let at = (&raw const scope).cast::<Defers>();
    let d = &scope.defers;
    d.local.defers.set(at);
    let left = leave_or_land(&scope.landing, || {
        let values = body(d);
        results.hold(values);
        returned = Some(values);
        run_defers(d)
    });
    if !matches!(left, Left::Returned) {
        unsafe { Defers::finish(at, left) }
    }
    d.local.defers.set(d.outer);
    returned.map(|values| results.or_left(values))
}

/// How far a range over a function has got: gc's abi.RF_State, which it
/// checks each time the iterator calls the body, and when it returns.
#[derive(Clone, Copy)]
pub struct RangeState(Ptr<usize>);

const RANGE_DONE: usize = 0;
const RANGE_READY: usize = 1;
const RANGE_PANIC: usize = 2;
const RANGE_EXHAUSTED: usize = 3;

impl Default for RangeState {
    fn default() -> Self {
        RangeState(Ptr::new(RANGE_READY))
    }
}

impl RangeState {
    pub fn new() -> RangeState {
        RangeState::default()
    }

    /// The iterator calls the body.
    #[inline]
    pub fn enter(&self) {
        let was = self.0.load();
        self.0.store(RANGE_PANIC);
        if was != RANGE_READY {
            range_called_again(was)
        }
    }

    /// The body goes on to the next iteration.
    #[inline]
    pub fn next(&self) -> bool {
        self.0.store(RANGE_READY);
        true
    }

    /// The body ends the loop.
    #[inline]
    pub fn stop(&self) -> bool {
        self.0.store(RANGE_DONE);
        false
    }

    /// The iterator returned.
    #[inline]
    pub fn end(&self) {
        if self.0.load() == RANGE_PANIC {
            runtime_error("range function recovered a loop body panic and did not resume panicking")
        }
        self.0.store(RANGE_EXHAUSTED);
    }
}

#[cold]
fn range_called_again(state: usize) -> ! {
    runtime_error(match state {
        RANGE_DONE => "range function continued iteration after function for loop body returned false",
        RANGE_PANIC => "range function continued iteration after loop body panic",
        RANGE_EXHAUSTED => "range function continued iteration after whole loop exit",
        _ => unreachable!("go2rust: a range over a function in state {state}"),
    })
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

/// Runs a function's deferred calls as it returns normally.
#[inline]
pub fn run_defers(d: &Defers) {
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
        if t.has_method(name) {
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
    #[cfg(unix)]
    if let Some(signal) = crate::sched::local().signal.get() {
        s.extend_from_slice(signal.line().as_bytes());
    }
    s.push(b'\n');
    s.extend_from_slice(crate::lines::panic_traceback().as_bytes());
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
