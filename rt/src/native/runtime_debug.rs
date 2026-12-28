//! runtime/debug's runtime hooks. The package is translated from its Go
//! source; these are the functions it declares without a body.
//!
//! The GC percentage paces the collector (crate::gc::set_gc_percent);
//! the other settings keep their values, as Go's do, and change nothing.

use crate::types::Uintptr;
use std::sync::atomic::{AtomicI64, AtomicIsize, AtomicUsize, Ordering::SeqCst};

use crate::mem::{Ptr, Zero};
use crate::slice::Slice;
use crate::string::GoString;

static MAX_STACK: AtomicIsize = AtomicIsize::new(1_000_000_000);
static MAX_THREADS: AtomicIsize = AtomicIsize::new(10000);
static MEMORY_LIMIT: AtomicI64 = AtomicI64::new(i64::MAX);
static CRASH_FD: AtomicUsize = AtomicUsize::new(usize::MAX);

/// The statistics ReadGCStats reads: the last collection's time, the
/// number of collections and their total pause, after the pauses and
/// their end times. The collector keeps no history of its pauses, so
/// there are none, and the time and the total are 0.
pub fn readGCStats<D: crate::go::GoUnder<Under = i64> + Zero + Copy + 'static>(pauses: Ptr<Slice<D>>) {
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
    crate::sched::local().panics_on_fault.replace(on)
}

pub fn setMaxThreads(n: isize) -> isize {
    let was = MAX_THREADS.swap(n.min(i32::MAX as isize), SeqCst);
    check_max_threads();
    was
}

pub(crate) fn may_start_a_thread() -> bool {
    (crate::gc::threads() as isize) < MAX_THREADS.load(SeqCst)
}

pub(crate) fn check_max_threads() {
    let limit = MAX_THREADS.load(SeqCst);
    if crate::gc::threads() as isize > limit {
        crate::print::write_fd(2, format!("runtime: program exceeds {limit}-thread limit\n").as_bytes());
        super::fatal(&GoString::lit("thread exhaustion"));
    }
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
