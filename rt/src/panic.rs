//! Panics, runtime errors, defers and recover.

use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::func::Frame;
use crate::iface::{Iface, Kind, Method, Receiver, Type, Val, Wrapper};
use crate::mem::{Ptr, Zero};
use crate::native::runtime::{PanicNilError, TypeAssertionError};
use crate::print::{Dyn, Printable};
use crate::string::GoString;

/// What a Go panic unwinds with.
pub struct GoPanic {
    pub value: Iface,
    /// runtime.Goexit, which runs defers but is not a panic.
    pub goexit: bool,
    /// The goroutine's stack where it panicked, which Go's deferred calls
    /// run on top of (crate::lines).
    pub stack: Option<std::sync::Arc<crate::lines::Stack>>,
    /// The panics this one interrupted, oldest first, each with whether a
    /// deferred call had recovered it: a deferred call panicked while
    /// they were running their defers. Go prints them all.
    pub earlier: Vec<(Iface, bool)>,
    unrecovered: Option<Unrecovered>,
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
    std::panic::panic_any(GoPanic { value: v, goexit: false, stack: Some(std::sync::Arc::new(crate::lines::Stack::here())), earlier: Vec::new(), unrecovered: Some(Unrecovered::new()) })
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
                const ERROR: Method = Method { name: "Error() string", f: Wrapper::new(&($err as fn(Receiver) -> GoString)), typ: <fn(Receiver) -> GoString as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(Receiver) -> GoString>, expr: None };
                const RUNTIME_ERROR: Method = Method { name: "RuntimeError()", f: Wrapper::new(&(rterror_marker as fn(Receiver))), typ: <fn(Receiver) as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(Receiver)>, expr: None };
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
    methods: &[Method { name: "Error() string", f: Wrapper::new(&(native_error_error as fn(Receiver) -> GoString)), typ: <fn(Receiver) -> GoString as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(Receiver) -> GoString>, expr: None }],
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
    runtime_error("invalid memory address or nil pointer dereference")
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
    stack: Option<std::sync::Arc<crate::lines::Stack>>,
    earlier: Vec<(Iface, bool)>,
}

/// The goroutine's panics in progress, innermost last.
fn panics<R>(f: impl FnOnce(&RefCell<Vec<Panicking>>) -> R) -> R {
    f(&crate::sched::local().panics)
}

/// The panic, by its index in the goroutine's panics, whose deferred
/// call the runner is making: set for each call run_defers_panicking
/// makes.
fn pending<R>(f: impl FnOnce(&Cell<Option<usize>>) -> R) -> R {
    f(&crate::sched::local().pending)
}

/// That call's callee, once the deferred call names it (deferred).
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

/// The first thing a deferred call does: name the function it calls, so
/// that only that function's recover() sees the panic (deferred_frame).
/// None: a method of an interface, known only now.
pub fn deferred(callee: Option<&'static str>) {
    arm(callee.map_or(Callee::First, Callee::Name));
}

/// The first thing a deferred call of a func value does: name the function
/// the value's calls reach first (Func::frame).
pub fn deferred_func<F: ?Sized>(f: &crate::func::Func<F>) {
    arm(match f.frame() {
        Some(Frame::Code(t)) => Callee::Code(t),
        Some(Frame::Method(t, name)) => Callee::Method(t, name),
        Some(Frame::Named(id)) => Callee::Name(id),
        // Calling nil panics before any function runs.
        Some(Frame::First) | None => Callee::First,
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
    let receiver = receiver.strip_prefix("(*").and_then(|r| r.strip_suffix(')')).unwrap_or(receiver);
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

/// `defer recover()`: run as the function that deferred it returns
/// normally, Go's recover is that function's direct call, and stops the
/// panic whose deferred call the function is (`frame`); run by a panic
/// unwinding through the function, it stops nothing.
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

/// The deferred calls of one function, run last first.
pub type Defers = Vec<Box<dyn FnOnce()>>;

/// The calls deferred in the body of a range over a function: the body
/// is a closure, and its deferred calls are the function's, so they wait
/// here until the range ends and move to the function's list.
#[derive(Clone, Copy)]
pub struct RangeDefers(crate::mem::Gc<std::sync::Mutex<Vec<Box<dyn FnOnce() + Send>>>>);

impl Default for RangeDefers {
    fn default() -> Self {
        RangeDefers(crate::mem::Gc::new(std::sync::Mutex::new(Vec::new())))
    }
}

impl RangeDefers {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&self, f: Box<dyn FnOnce() + Send>) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push(f)
    }

    fn take(&self) -> Vec<Box<dyn FnOnce() + Send>> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Moves the deferred calls to the function's list when the guard
    /// drops: when the range ends, also by a panic.
    pub fn flush_on_drop<'a>(&self, d: &'a mut Defers) -> FlushDefers<'a> {
        FlushDefers { from: self.clone(), to: DeferTarget::Function(d) }
    }

    /// As flush_on_drop, to the list of the range around this one.
    pub fn flush_on_drop_to(&self, r: &RangeDefers) -> FlushDefers<'static> {
        FlushDefers { from: self.clone(), to: DeferTarget::Range(r.clone()) }
    }
}

enum DeferTarget<'a> {
    Function(&'a mut Defers),
    Range(RangeDefers),
}

pub struct FlushDefers<'a> {
    from: RangeDefers,
    to: DeferTarget<'a>,
}

impl Drop for FlushDefers<'_> {
    fn drop(&mut self) {
        let fs = self.from.take();
        match &mut self.to {
            DeferTarget::Function(d) => d.extend(fs.into_iter().map(|f| f as Box<dyn FnOnce()>)),
            DeferTarget::Range(r) => r.0.lock().unwrap_or_else(|e| e.into_inner()).extend(fs),
        }
    }
}

/// Runs a function's deferred calls as it returns normally.
pub fn run_defers(d: &mut Defers) {
    while let Some(f) = d.pop() {
        // A deferred call on a return recovers nothing.
        disarm();
        if let Err(p) = catch_unwind(AssertUnwindSafe(f)) {
            // A deferred call panicked as the function returned: the panic
            // unwinds through the rest of its deferred calls, which may
            // recover it.
            run_defers_panicking(d, p);
            return;
        }
    }
}

pub fn run_defers_at_return(d: &mut Defers) {
    while let Some(f) = d.pop() {
        disarm();
        f();
    }
}

/// Turns any unwinding payload into a Go panic.
fn to_go_panic(p: Box<dyn Any + Send>) -> GoPanic {
    match p.downcast::<GoPanic>() {
        Ok(g) => *g,
        Err(p) => {
            let msg = if let Some(s) = p.downcast_ref::<&str>() {
                s.to_string()
            } else if let Some(s) = p.downcast_ref::<String>() {
                s.clone()
            } else {
                "unknown panic".to_string()
            };
            GoPanic { value: Iface::with_type(&crate::types::STRING, GoString::from_str(&format!("go2rust internal: {}", msg))), goexit: false, stack: None, earlier: Vec::new(), unrecovered: Some(Unrecovered::new()) }
        }
    }
}

fn stands_for_goexit(v: &Iface) -> bool {
    v.is_nil()
}

impl Panicking {
    fn resume_oldest_replaced_goexit(&mut self) -> bool {
        let Some(i) = self.earlier.iter().position(|(v, _)| stands_for_goexit(v)) else { return false };
        self.earlier.truncate(i);
        self.value = Iface::zero();
        self.goexit = true;
        self.recovered = false;
        self.stack = None;
        true
    }
}

/// Runs a function's deferred calls while a panic unwinds through it.
/// Returns whether a deferred call recovered the panic; otherwise the panic
/// goes on unwinding to the caller.
pub fn run_defers_panicking(d: &mut Defers, p: Box<dyn Any + Send>) -> bool {
    let g = to_go_panic(p);
    let mut unrecovered = g.unrecovered;
    let pi = panics(|s| {
        let mut s = s.borrow_mut();
        s.push(Panicking { value: g.value, goexit: g.goexit, recovered: false, stack: g.stack, earlier: g.earlier });
        s.len() - 1
    });
    while let Some(f) = d.pop() {
        disarm();
        pending(|p| p.set(Some(pi)));
        let running = unrecovered.as_ref().map(Unrecovered::runs_go_code);
        let r = catch_unwind(AssertUnwindSafe(f));
        drop(running);
        disarm();
        if let Err(p2) = r {
            // A deferred call panicked: its panic replaces this one.
            let g2 = to_go_panic(p2);
            unrecovered = g2.unrecovered;
            panics(|s| {
                let mut s = s.borrow_mut();
                let top = s.last_mut().unwrap();
                let was = std::mem::replace(&mut top.value, g2.value);
                top.earlier.push((was, top.recovered));
                top.earlier.extend(g2.earlier);
                top.goexit = g2.goexit;
                top.recovered = false;
                top.stack = g2.stack;
            });
        }
        let recovered = panics(|s| s.borrow().last().map(|t| t.recovered).unwrap_or(false));
        if recovered {
            if panics(|s| s.borrow_mut().last_mut().is_some_and(Panicking::resume_oldest_replaced_goexit)) {
                unrecovered = None;
                continue;
            }
            panics(|s| s.borrow_mut().pop());
            drop(unrecovered);
            // The function returns normally now; the rest of its defers run
            // as they would on a return.
            run_defers(d);
            return true;
        }
    }
    let top = panics(|s| s.borrow_mut().pop()).unwrap();
    resume_unwind(Box::new(GoPanic { value: top.value, goexit: top.goexit, stack: top.stack, earlier: top.earlier, unrecovered }))
}

pub(crate) fn panicking_stack() -> Option<std::sync::Arc<crate::lines::Stack>> {
    panics(|s| s.borrow().last().and_then(|t| t.stack.clone()))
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


/// Runs `f`, catching a panic.
#[inline]
pub fn catch<R>(f: impl FnOnce() -> R) -> Result<R, Box<dyn Any + Send>> {
    catch_unwind(AssertUnwindSafe(f))
}

/// runtime.Goexit.
pub fn goexit() -> ! {
    std::panic::panic_any(GoPanic { value: Iface::zero(), goexit: true, stack: None, earlier: Vec::new(), unrecovered: None })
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

pub(crate) fn as_repanicked(p: Box<dyn Any + Send>) -> Box<dyn Any + Send> {
    let mut g = to_go_panic(p);
    g.earlier.push((g.value.clone(), true));
    Box::new(g)
}

fn panic_lines(g: &GoPanic) -> Vec<u8> {
    let chain: Vec<(&Iface, bool)> = g.earlier.iter().map(|(v, recovered)| (v, *recovered)).chain([(&g.value, false)]).collect();
    let same_words = |a: &Iface, b: &Iface| match (a.t, b.t) {
        (Some(x), Some(y)) => std::ptr::eq(x, y) && a.word_gc_holds() == b.word_gc_holds(),
        (x, y) => x.is_none() && y.is_none(),
    };
    let repanics = |i: usize| i > 0 && i < chain.len() && same_words(chain[i - 1].0, chain[i].0);
    let newest_first: Vec<(usize, Option<Vec<u8>>)> = (0..chain.len()).rev().filter(|&i| !repanics(i)).map(|i| (i, (!stands_for_goexit(chain[i].0)).then(|| indented(&panic_text(chain[i].0))))).collect();
    let mut s = Vec::new();
    for (i, text) in newest_first.iter().rev() {
        if *i > 0 && !stands_for_goexit(chain[i - 1].0) {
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
pub fn die(g: GoPanic) -> ! {
    use std::io::Write;
    let running = g.unrecovered.as_ref().map(Unrecovered::runs_go_code);
    let mut s = match catch(|| panic_lines(&g)) {
        Ok(lines) => lines,
        Err(p) => {
            let inner = to_go_panic(p).value;
            let what = match inner.t {
                Some(t) if std::ptr::eq(t.runtime(), &crate::types::STRING) => inner.assert::<GoString>().as_bytes().to_vec(),
                Some(t) => format!("type {}", t.name).into_bytes(),
                None => b"type nil".to_vec(),
            };
            crate::native::fatal(&GoString::from_bytes(&[b"panic while printing panic value: ", indented(&what).as_slice()].concat()))
        }
    };
    start_crash();
    drop(running);
    drop(g.unrecovered);
    if let Some(t) = g.value.t {
        if t.method("RuntimeError()").is_some() && t.method("Error() string").is_some() {
            // runtime errors print as they are; others the same.
        }
        if t.method("Error() string").is_some() && !std::ptr::eq(t.runtime(), &ERROR_STRING) && !std::ptr::eq(t.runtime(), &BOUNDS_ERROR) && t.pkg_path != "runtime" {
            // Go adds the dynamic type only for printanycustomtype values.
        }
    }
    s.push(b'\n');
    match &g.stack {
        Some(bt) => s.extend_from_slice(crate::lines::panic_traceback(&crate::lines::frames(bt)).as_bytes()),
        None => s.extend_from_slice(b"goroutine 1 [running]:\nmain.main()\n"),
    }
    crate::print::flush_stdout();
    let _ = std::io::stderr().write_all(&s);
    finish_crash()
}

/// Installs the hook that keeps Rust from printing its own panic message.
pub fn install_hook() {
    std::panic::set_hook(Box::new(|info| {
        if info.payload().downcast_ref::<GoPanic>().is_some() {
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
        Err(p) => {
            let g = to_go_panic(p);
            if g.goexit {
                return Ended::Goexit;
            }
            die(g)
        }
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
