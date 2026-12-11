//! runtime/debug's runtime hooks. The package is translated from its Go
//! source; these are the functions it declares without a body.
//!
//! There is no Go collector here: memory is freed as it is dropped. The
//! settings keep their values, as Go's do, and change nothing.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicIsize, AtomicUsize, Ordering::SeqCst};

use crate::mem::{Ptr, Zero};
use crate::slice::Slice;
use crate::string::GoString;

static MAX_STACK: AtomicIsize = AtomicIsize::new(1_000_000_000);
static GC_PERCENT: AtomicI32 = AtomicI32::new(100);
static PANIC_ON_FAULT: AtomicBool = AtomicBool::new(false);
static MAX_THREADS: AtomicIsize = AtomicIsize::new(10000);
static MEMORY_LIMIT: AtomicI64 = AtomicI64::new(i64::MAX);
static CRASH_FD: AtomicUsize = AtomicUsize::new(usize::MAX);

/// The statistics ReadGCStats reads: no collection has run, so the last
/// collection's time, their number and their total pause are 0, and
/// there are no pauses.
pub fn readGCStats<D: Zero + Clone + 'static>(pauses: Ptr<Slice<D>>) {
    pauses.store(Slice::from(vec![D::zero(), D::zero(), D::zero()]))
}

/// Memory is returned as it is freed.
pub fn freeOSMemory() {}

pub fn setMaxStack(n: isize) -> isize {
    MAX_STACK.swap(n, SeqCst)
}

pub fn setGCPercent(p: i32) -> i32 {
    GC_PERCENT.swap(if p < 0 { -1 } else { p }, SeqCst)
}

pub fn setPanicOnFault(on: bool) -> bool {
    PANIC_ON_FAULT.swap(on, SeqCst)
}

pub fn setMaxThreads(n: isize) -> isize {
    MAX_THREADS.swap(n, SeqCst)
}

/// SetMemoryLimit with a negative limit reads the limit.
pub fn setMemoryLimit(limit: i64) -> i64 {
    if limit < 0 {
        return MEMORY_LIMIT.load(SeqCst);
    }
    MEMORY_LIMIT.swap(limit, SeqCst)
}

/// The build's module information, which a Rust build of the program
/// does not have: ReadBuildInfo reports none, as for a binary built
/// without module support.
pub fn modinfo() -> GoString {
    GoString::lit("")
}

/// SetCrashOutput's file descriptor; the previous one is returned.
pub fn runtime_setCrashFD(fd: usize) -> usize {
    CRASH_FD.swap(fd, SeqCst)
}

/// A dump of the Go heap, which there is not.
pub fn WriteHeapDump(_fd: usize) {
    crate::panic::go_panic(crate::iface::Iface::new(GoString::lit("go2rust: debug.WriteHeapDump is not supported: there is no Go heap to dump")))
}

/// The traceback setting; a translated program's crash output does not
/// follow it.
pub fn SetTraceback(_level: GoString) {}
