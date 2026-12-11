//! runtime/pprof's runtime hooks. The package is translated from its Go
//! source. There are no profiles to read here (no sampling, no Go
//! stacks): reading one panics, naming what is not supported. Labels and
//! the helpers that only move stacks around work.

use std::cell::RefCell;

use crate::mem::{Ptr, UPtr, Zero};
use crate::slice::Slice;
use crate::string::GoString;

use super::runtime::Frame;

fn unsupported(what: &str) -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(GoString::from_str(&format!("go2rust: {what} is not supported: the runtime keeps no profiles"))))
}

pub fn readProfile() -> (Slice<u64>, Slice<UPtr>, bool) {
    unsupported("the CPU profile")
}

pub fn pprof_goroutineProfileWithLabels<R>(_p: Slice<R>, _labels: Slice<UPtr>) -> (isize, bool) {
    unsupported("the goroutine profile")
}

/// Ticks of the clock the block and mutex profiles count in: nanoseconds.
pub fn pprof_cyclesPerSecond() -> i64 {
    1_000_000_000
}

pub fn pprof_memProfileInternal<R>(_p: Slice<R>, _inuse_zero: bool) -> (isize, bool) {
    unsupported("the heap profile")
}

pub fn pprof_blockProfileInternal<R>(_p: Slice<R>) -> (isize, bool) {
    unsupported("the block profile")
}

pub fn pprof_mutexProfileInternal<R>(_p: Slice<R>) -> (isize, bool) {
    unsupported("the mutex profile")
}

pub fn pprof_threadCreateInternal<R>(_p: Slice<R>) -> (isize, bool) {
    unsupported("the thread creation profile")
}

/// Frame-pointer stacks, which have no inlined frames to expand here.
pub fn pprof_fpunwindExpand(dst: Slice<usize>, src: Slice<usize>) -> isize {
    crate::slice::copy(&dst, &src)
}

/// A buffer for a profile's stack, of Go's default depth.
pub fn pprof_makeProfStack() -> Slice<usize> {
    Slice::make(1 + 6 + 128, 1 + 6 + 128)
}

pub fn runtime_FrameStartLine(f: Ptr<Frame>) -> isize {
    f.with(|f| f.startLine)
}

pub fn runtime_FrameSymbolName(f: Ptr<Frame>) -> GoString {
    f.with(|f| f.Function.clone())
}

pub fn runtime_expandFinalInlineFrame(stk: Slice<usize>) -> Slice<usize> {
    stk
}

thread_local! {
    /// The goroutine's profiling labels (each goroutine is a thread).
    static LABELS: RefCell<UPtr> = RefCell::new(UPtr::zero());
}

pub fn runtime_setProfLabel(labels: UPtr) {
    LABELS.with(|l| *l.borrow_mut() = labels)
}

pub fn runtime_getProfLabel() -> UPtr {
    LABELS.with(|l| l.borrow().clone())
}
