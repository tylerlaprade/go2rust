//! The runtime package's functions that Go programs and the standard
//! library call.

use std::sync::atomic::{AtomicI64, Ordering::SeqCst};

use crate::iface::{GoHash, Iface};
use crate::mem::{Ptr, Zero};
use crate::string::GoString;

static MAXPROCS: AtomicI64 = AtomicI64::new(0);

fn ncpu() -> i64 {
    std::thread::available_parallelism().map(|n| n.get() as i64).unwrap_or(1)
}

pub fn NumCPU() -> i64 {
    ncpu()
}

/// GOMAXPROCS reports and sets the setting, which changes nothing here:
/// every goroutine is a thread.
pub fn GOMAXPROCS(n: i64) -> i64 {
    let mut prev = MAXPROCS.load(SeqCst);
    if prev == 0 {
        prev = std::env::var("GOMAXPROCS").ok().and_then(|v| v.parse().ok()).filter(|&v: &i64| v > 0).unwrap_or_else(ncpu);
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
    pub PC: u64,
    pub Func: Ptr<Func>,
    pub Function: GoString,
    pub File: GoString,
    pub Line: i64,
    pub startLine: i64,
    pub Entry: u64,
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
    pub pcs: crate::slice::Slice<u64>,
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
