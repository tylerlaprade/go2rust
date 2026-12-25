//! runtime/debug's runtime hooks. The package is translated from its Go
//! source; these are the functions it declares without a body.
//!
//! The GC percentage paces the collector (crate::gc::set_gc_percent);
//! the other settings keep their values, as Go's do, and change nothing.

use crate::types::Uintptr;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicIsize, AtomicUsize, Ordering::SeqCst};

use crate::mem::{Ptr, Zero};
use crate::slice::Slice;
use crate::string::GoString;

static MAX_STACK: AtomicIsize = AtomicIsize::new(1_000_000_000);
static PANIC_ON_FAULT: AtomicBool = AtomicBool::new(false);
static MAX_THREADS: AtomicIsize = AtomicIsize::new(10000);
static MEMORY_LIMIT: AtomicI64 = AtomicI64::new(i64::MAX);
static CRASH_FD: AtomicUsize = AtomicUsize::new(usize::MAX);

/// The statistics ReadGCStats reads: the last collection's time, the
/// number of collections and their total pause, after the pauses and
/// their end times. The collector keeps no history of its pauses, so
/// there are none, and the time and the total are 0.
pub fn readGCStats<D: crate::go::GoUnder<Under = i64> + Zero + Clone + 'static>(pauses: Ptr<Slice<D>>) {
    let n = crate::gc::collections() as i64;
    pauses.store(Slice::from(vec![D::wrap(0), D::wrap(n), D::wrap(0)]))
}

pub fn freeOSMemory() {
    crate::sched::collect_in_turns(crate::gc::collect_and_unmap)
}

pub(crate) fn max_stack() -> isize {
    MAX_STACK.load(SeqCst)
}

pub fn setMaxStack(n: isize) -> isize {
    MAX_STACK.swap(n, SeqCst)
}

pub fn setGCPercent(p: i32) -> i32 {
    crate::gc::set_gc_percent(p)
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
pub fn runtime_setCrashFD(Uintptr(fd): Uintptr) -> Uintptr {
    Uintptr(CRASH_FD.swap(fd, SeqCst))
}

/// A dump of the Go heap, which there is not.
pub fn WriteHeapDump(_fd: Uintptr) {
    crate::panic::go_panic(crate::iface::Iface::new(GoString::lit("go2rust: debug.WriteHeapDump is not supported: there is no Go heap to dump")))
}

/// The traceback setting; a translated program's crash output does not
/// follow it.
pub fn SetTraceback(_level: GoString) {}
