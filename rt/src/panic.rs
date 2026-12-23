//! Panics, runtime errors, defers and recover.

use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

use crate::func::Frame;
use crate::iface::{Iface, Kind, Method, Type, Val};
use crate::mem::{Ptr, Zero};
use crate::native::runtime::{PanicNilError, TypeAssertionError};
use crate::string::GoString;

/// What a Go panic unwinds with.
pub struct GoPanic {
    pub value: Iface,
    /// runtime.Goexit, which runs defers but is not a panic.
    pub goexit: bool,
    /// The goroutine's stack where it panicked, which Go's deferred calls
    /// run on top of (crate::lines).
    pub stack: Option<std::backtrace::Backtrace>,
    /// The panics this one interrupted, oldest first, each with whether a
    /// deferred call had recovered it: a deferred call panicked while
    /// they were running their defers. Go prints them all.
    pub earlier: Vec<(Iface, bool)>,
}

/// `panic(v)`.
pub fn go_panic(v: Iface) -> ! {
    // panic(nil) panics with a *runtime.PanicNilError, as Go's has since
    // 1.21.
    let v = if v.is_nil() { Iface::new(Ptr::new(PanicNilError::zero())) } else { v };
    std::panic::panic_any(GoPanic { value: v, goexit: false, stack: Some(std::backtrace::Backtrace::force_capture()), earlier: Vec::new() })
}

/// The runtime's errors, with the Go type each has.
#[derive(Clone, PartialEq)]
pub struct RtError {
    pub msg: GoString,
}

fn rterror_error(v: &Val) -> GoString {
    let e = v.downcast_ref::<RtError>().unwrap();
    GoString::lit_bytes(b"runtime error: ").concat(&e.msg)
}
fn plain_error(v: &Val) -> GoString {
    v.downcast_ref::<RtError>().unwrap().msg.clone()
}
fn rterror_marker(_: &Val) {}

macro_rules! rt_error_type {
    ($name:ident, $go:expr, $err:expr, $runtime:expr) => {
        pub static $name: Type = Type {
            name: $go,
            named: $go,
            pkg_path: "runtime",
            kind: Kind::String,
            given_size: 16,
            methods: {
                const ERROR: Method = Method { name: "Error() string", f: &($err as fn(&Val) -> GoString), typ: <fn(&Val) -> GoString as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(&Val) -> GoString>, expr: None };
                const RUNTIME_ERROR: Method = Method { name: "RuntimeError()", f: &(rterror_marker as fn(&Val)), typ: <fn(&Val) as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(&Val)>, expr: None };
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

fn native_error_error(v: &Val) -> GoString {
    v.downcast_ref::<RtError>().unwrap().msg.clone()
}

pub static NATIVE_ERROR: Type = Type {
    name: "*errors.errorString",
    named: "",
    pkg_path: "",
    kind: Kind::Pointer,
    given_size: 8,
    methods: &[Method { name: "Error() string", f: &(native_error_error as fn(&Val) -> GoString), typ: <fn(&Val) -> GoString as crate::go::MethodFn>::func_type, bind: crate::go::bind_erased::<fn(&Val) -> GoString>, expr: None }],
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
    stack: Option<std::backtrace::Backtrace>,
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
            GoPanic { value: Iface::with_type(&crate::types::STRING, GoString::from_str(&format!("go2rust internal: {}", msg))), goexit: false, stack: None, earlier: Vec::new() }
        }
    }
}

/// Runs a function's deferred calls while a panic unwinds through it.
/// Returns whether a deferred call recovered the panic; otherwise the panic
/// goes on unwinding to the caller.
pub fn run_defers_panicking(d: &mut Defers, p: Box<dyn Any + Send>) -> bool {
    let g = to_go_panic(p);
    let pi = panics(|s| {
        let mut s = s.borrow_mut();
        s.push(Panicking { value: g.value, goexit: g.goexit, recovered: false, stack: g.stack, earlier: g.earlier });
        s.len() - 1
    });
    while let Some(f) = d.pop() {
        disarm();
        pending(|p| p.set(Some(pi)));
        let r = catch_unwind(AssertUnwindSafe(f));
        disarm();
        if let Err(p2) = r {
            // A deferred call panicked: its panic replaces this one.
            let g2 = to_go_panic(p2);
            panics(|s| {
                let mut s = s.borrow_mut();
                let top = s.last_mut().unwrap();
                if !top.goexit && !g2.goexit {
                    let was = std::mem::replace(&mut top.value, Iface::zero());
                    top.earlier.push((was, top.recovered));
                    top.earlier.extend(g2.earlier);
                }
                top.value = g2.value;
                top.goexit = g2.goexit;
                top.recovered = false;
                top.stack = g2.stack;
            });
        }
        let recovered = panics(|s| s.borrow().last().map(|t| t.recovered).unwrap_or(false));
        if recovered {
            panics(|s| s.borrow_mut().pop());
            // The function returns normally now; the rest of its defers run
            // as they would on a return.
            run_defers(d);
            return true;
        }
    }
    let top = panics(|s| s.borrow_mut().pop()).unwrap();
    resume_unwind(Box::new(GoPanic { value: top.value, goexit: top.goexit, stack: top.stack, earlier: top.earlier }))
}

/// The stack where the panic whose deferred calls are running began, in
/// std's Debug form, for the frames of a deferred call (crate::lines).
pub(crate) fn panicking_stack() -> Option<String> {
    panics(|s| s.borrow().last().and_then(|t| t.stack.as_ref().map(|b| format!("{b:?}"))))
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
    std::panic::panic_any(GoPanic { value: Iface::zero(), goexit: true, stack: None, earlier: Vec::new() })
}

/// The text Go prints after "panic: " for a panic value.
pub fn panic_text(v: &Iface) -> String {
    let Some(t) = v.t else { return "nil".to_string() };
    if t.method("Error() string").is_some() {
        let f = v.method::<fn(&Val) -> GoString>("Error() string");
        return f(v.val()).to_rust_lossy();
    }
    if t.method("String() string").is_some() {
        let f = v.method::<fn(&Val) -> GoString>("String() string");
        return f(v.val()).to_rust_lossy();
    }
    let base = crate::print::print_value(v);
    // A defined type's value is printed with its type: main.MyInt(3).
    if !t.pkg_path.is_empty() && t.kind != Kind::Struct && t.kind != Kind::Pointer {
        let inner = match base {
            Some(b) if t.kind == Kind::String => format!("\"{}\"", b),
            Some(b) => b,
            None => "?".to_string(),
        };
        return format!("{}({})", t.name, inner);
    }
    match base {
        Some(b) => b,
        None => format!("({}) {:p}", t.name, v.data_ptr()),
    }
}

/// Prints an unrecovered panic the way Go's runtime does and exits with
/// status 2.
pub fn die(g: GoPanic) -> ! {
    use std::io::Write;
    let mut s = String::new();
    for (v, recovered) in &g.earlier {
        s.push_str("panic: ");
        s.push_str(&panic_text(v));
        if *recovered {
            s.push_str(" [recovered]");
        }
        s.push_str("\n\t");
    }
    s.push_str("panic: ");
    s.push_str(&panic_text(&g.value));
    if let Some(t) = g.value.t {
        if t.method("RuntimeError()").is_some() && t.method("Error() string").is_some() {
            // runtime errors print as they are; others the same.
        }
        if t.method("Error() string").is_some() && !std::ptr::eq(t.runtime(), &ERROR_STRING) && !std::ptr::eq(t.runtime(), &BOUNDS_ERROR) && t.pkg_path != "runtime" {
            // Go adds the dynamic type only for printanycustomtype values.
        }
    }
    s.push_str("\n\n");
    match &g.stack {
        Some(bt) => s.push_str(&crate::lines::traceback(&crate::lines::frames(bt))),
        None => s.push_str("goroutine 1 [running]:\nmain.main()\n"),
    }
    crate::print::flush_stdout();
    let _ = std::io::stderr().write_all(s.as_bytes());
    std::process::exit(2)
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

/// Runs a goroutine's body: an unrecovered panic ends the program.
pub fn run_goroutine(f: impl FnOnce()) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(()) => {}
        Err(p) => {
            let g = to_go_panic(p);
            if g.goexit {
                return;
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
