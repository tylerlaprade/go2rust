//! The runtime package's functions that Go programs and the standard
//! library call.

use std::sync::atomic::{AtomicIsize, Ordering::SeqCst};

use crate::iface::{GoHash, Iface};
use crate::mem::{Ptr, Zero};
use crate::string::GoString;

static MAXPROCS: AtomicIsize = AtomicIsize::new(0);

fn ncpu() -> isize {
    std::thread::available_parallelism().map(|n| n.get() as isize).unwrap_or(1)
}

pub fn NumCPU() -> isize {
    ncpu()
}

/// GOMAXPROCS reports and sets the setting, which changes nothing here:
/// every goroutine is a thread.
pub fn GOMAXPROCS(n: isize) -> isize {
    let mut prev = MAXPROCS.load(SeqCst);
    if prev == 0 {
        prev = std::env::var("GOMAXPROCS").ok().and_then(|v| v.parse().ok()).filter(|&v: &isize| v > 0).unwrap_or_else(ncpu);
    }
    MAXPROCS.store(if n > 0 { n } else { prev }, SeqCst);
    prev
}

pub fn GOROOT() -> GoString {
    GoString::from_vec(std::env::var_os("GOROOT").map(|v| v.into_encoded_bytes()).unwrap_or_default())
}

pub fn KeepAlive(_x: Iface) {}

/// Go runs finalizers only when the collector frees an object, and need
/// not run them before the program exits; nothing is collected here.
pub fn SetFinalizer(_obj: Iface, _finalizer: Iface) {}

pub fn Gosched() {
    std::thread::yield_now()
}

pub fn Goexit() {
    crate::panic::goexit()
}

/// runtime.Frame: what runtime.Frames reports of one call.
#[derive(Clone, PartialEq)]
#[repr(C)]
pub struct Frame {
    pub PC: usize,
    pub Func: Ptr<Func>,
    pub Function: GoString,
    pub File: GoString,
    pub Line: isize,
    pub startLine: isize,
    pub Entry: usize,
    pub funcInfo: funcInfo,
}
impl Zero for Frame {
    fn zero() -> Self {
        Frame { PC: 0, Func: Zero::zero(), Function: Zero::zero(), File: Zero::zero(), Line: 0, startLine: 0, Entry: 0, funcInfo: Zero::zero() }
    }
}
impl GoHash for Frame {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        GoHash::go_hash(&self.PC, h);
    }
}

#[derive(Clone)]
#[repr(C)]
pub struct Frames {
    pub pcs: crate::slice::Slice<usize>,
}
impl Zero for Frames {
    fn zero() -> Self {
        Frames { pcs: Zero::zero() }
    }
}

#[derive(Clone, PartialEq)]
#[repr(C)]
pub struct Func {
    pub opaque: (),
}
impl Zero for Func {
    fn zero() -> Self {
        Func { opaque: () }
    }
}

#[derive(Clone, PartialEq)]
#[repr(C)]
pub struct funcInfo {
    pub opaque: (),
}
impl Zero for funcInfo {
    fn zero() -> Self {
        funcInfo { opaque: () }
    }
}
impl GoHash for funcInfo {
    fn go_hash(&self, _h: &mut dyn std::hash::Hasher) {}
}

pub const GOOS: GoString = GoString::lit("linux");
#[cfg(target_arch = "x86_64")]
pub const GOARCH: GoString = GoString::lit("amd64");
#[cfg(target_arch = "aarch64")]
pub const GOARCH: GoString = GoString::lit("arm64");
pub const Compiler: GoString = GoString::lit("gc");

pub fn Version() -> GoString {
    GoString::lit("go1.24")
}

pub fn NumGoroutine() -> isize {
    crate::sched::live() as isize
}

/// A collection collects nothing: memory is freed as it is dropped.
pub fn GC() {}

// Call stacks: Go records a program counter per frame; the Rust here has
// no table from addresses back to Go functions and lines, so asking for
// one is a loud failure rather than a made-up answer.
fn no_stacks(what: &str) -> ! {
    crate::panic::go_panic(Iface::new(GoString::from_str(&format!("go2rust: runtime.{what} is not supported: no Go call stack information"))))
}

pub fn Callers(_skip: isize, _pc: crate::slice::Slice<usize>) -> isize {
    no_stacks("Callers")
}

pub fn Caller(_skip: isize) -> (usize, GoString, isize, bool) {
    no_stacks("Caller")
}

pub fn CallersFrames(_pcs: crate::slice::Slice<usize>) -> Ptr<Frames> {
    no_stacks("CallersFrames")
}

impl Frames {
    pub fn Next(_f: Ptr<Frames>) -> (Frame, bool) {
        no_stacks("Frames.Next")
    }
}

pub fn Stack(_buf: crate::slice::Slice<u8>, _all: bool) -> isize {
    no_stacks("Stack")
}

/// runtime.Error: the errors the runtime panics with.
#[repr(transparent)]
pub struct Error(pub Iface);
crate::go_interface!(Error);

impl crate::go::GoType for Error {
    fn go_type() -> &'static crate::iface::Type {
        crate::go::describe_interface::<Self>("runtime.Error", "runtime", &["Error() string", "RuntimeError()"])
    }
}

impl Error {
    pub fn Error(i: &Iface) -> GoString {
        let f: fn(&crate::iface::Val) -> GoString = unsafe { std::mem::transmute(i.method("Error() string")) };
        f(i.val())
    }
    pub fn RuntimeError(i: &Iface) {
        let f: fn(&crate::iface::Val) = unsafe { std::mem::transmute(i.method("RuntimeError()")) };
        f(i.val())
    }
}

/// Each goroutine already runs on a thread of its own, so it stays on
/// its thread without being locked to it.
pub fn LockOSThread() {}

pub fn UnlockOSThread() {}

/// A goroutine entering or leaving a system call: each goroutine has a
/// thread of its own, so a blocking call blocks only it.
pub fn entersyscall() {}

pub fn exitsyscall() {}
