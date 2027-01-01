//! runtime/pprof's runtime hooks. The package is translated from its Go
//! source. There are no profiles to read here (no sampling, no Go
//! stacks): reading one panics, naming what is not supported. Labels and
//! the helpers that only move stacks around work.

use crate::types::Uintptr;
use crate::mem::{Ptr, UPtr};
use crate::place::Place;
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

pub fn pprof_goroutineLeakProfileWithLabels<R>(_p: Slice<R>, _labels: Slice<UPtr>) -> (isize, bool) {
    unsupported("the goroutine leak profile")
}

pub fn runtime_goroutineleakcount() -> isize {
    0
}

pub fn runtime_goroutineLeakGC() {
    unsupported("the goroutine leak profile")
}

/// Ticks of the clock the block and mutex profiles count in: nanoseconds.
pub fn pprof_cyclesPerSecond() -> i64 {
    1_000_000_000
}

#[cfg(not(go_1_28))]
pub fn pprof_memProfileInternal<R>(_p: Slice<R>, _inuse_zero: bool) -> (isize, bool) {
    unsupported("the heap profile")
}

#[cfg(go_1_28)]
pub fn pprof_memProfileInternal<R, M>(_p: Slice<R>, _inuse_zero: bool, _metrics: Ptr<M>) -> (isize, bool) {
    unsupported("the heap profile")
}

pub fn pprof_procmemProfileEnabled() -> bool {
    unsupported("the procmem profile")
}

pub fn pprof_setCPUProfileRate(hz: isize) {
    super::runtime::SetCPUProfileRate(hz)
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
pub fn pprof_fpunwindExpand(dst: Slice<Uintptr>, src: Slice<Uintptr>) -> isize {
    crate::slice::copy(&dst, &src)
}

/// A buffer for a profile's stack, of Go's default depth.
pub fn pprof_makeProfStack() -> Slice<Uintptr> {
    Slice::make(1 + 6 + 128, 1 + 6 + 128)
}

pub fn runtime_FrameStartLine(f: Ptr<Frame>) -> isize {
    crate::get!(f.startLine)
}

pub fn runtime_FrameSymbolName(f: Ptr<Frame>) -> GoString {
    crate::get!(f.Function)
}

pub fn runtime_expandFinalInlineFrame(stk: Slice<Uintptr>) -> Slice<Uintptr> {
    stk
}

/// Sets the running goroutine's profiling labels.
pub fn runtime_setProfLabel(labels: UPtr) {
    crate::sched::local().labels.set(labels)
}

pub fn runtime_getProfLabel() -> UPtr {
    crate::sched::local().labels.get()
}

#[cfg(target_os = "macos")]
pub fn mach_vm_region(address: Ptr<u64>, region_size: Ptr<u64>, info: UPtr) -> i32 {
    const VM_REGION_BASIC_INFO_64: i32 = 9;
    const VM_REGION_BASIC_INFO_COUNT_64: u32 = 9;
    extern "C" {
        static mach_task_self_: u32;
        fn mach_vm_region(task: u32, address: *mut u64, size: *mut u64, flavor: i32, info: *mut u8, count: *mut u32, object: *mut u32) -> i32;
    }
    let mut count = VM_REGION_BASIC_INFO_COUNT_64;
    let mut object = 0;
    unsafe { mach_vm_region(mach_task_self_, address.raw(), region_size.raw(), VM_REGION_BASIC_INFO_64, info.p as *mut u8, &mut count, &mut object) }
}

#[cfg(target_os = "macos")]
pub fn proc_regionfilename(pid: isize, address: u64, buf: Ptr<u8>, buflen: i64) -> i32 {
    unsafe { libc::proc_regionfilename(pid as i32, address, buf.raw() as *mut libc::c_void, buflen as u32) }
}
