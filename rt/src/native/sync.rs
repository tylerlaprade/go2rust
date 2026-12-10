//! sync's runtime hooks, and the runtime semaphores the sync package
//! sleeps on.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};

use crate::func::Func;
use crate::mem::Ptr;
use crate::string::GoString;

/// semacquire waits until *sema > 0 and decrements it, as the runtime's
/// semacquire does. Waiting counts toward Go's deadlock detection.
pub(crate) fn semacquire(sema: &Ptr<u32>) {
    let a = unsafe { AtomicU32::from_ptr(sema.raw()) };
    if try_acquire(a) {
        return;
    }
    let mut g = crate::sched::lock();
    loop {
        if try_acquire(a) {
            return;
        }
        g = crate::sched::wait(g);
    }
}

fn try_acquire(a: &AtomicU32) -> bool {
    let mut v = a.load(SeqCst);
    while v > 0 {
        match a.compare_exchange(v, v - 1, SeqCst, SeqCst) {
            Ok(_) => return true,
            Err(x) => v = x,
        }
    }
    false
}

/// semrelease increments *sema and wakes its waiters.
pub(crate) fn semrelease(sema: &Ptr<u32>) {
    let a = unsafe { AtomicU32::from_ptr(sema.raw()) };
    let _g = crate::sched::lock();
    a.fetch_add(1, SeqCst);
    crate::sched::notify();
}

pub fn runtime_Semacquire(sema: Ptr<u32>) {
    semacquire(&sema)
}
pub fn runtime_SemacquireWaitGroup(sema: Ptr<u32>, _synctest: bool) {
    semacquire(&sema)
}
pub fn runtime_SemacquireRWMutexR(sema: Ptr<u32>, _lifo: bool, _skip: i64) {
    semacquire(&sema)
}
pub fn runtime_SemacquireRWMutex(sema: Ptr<u32>, _lifo: bool, _skip: i64) {
    semacquire(&sema)
}
pub fn runtime_Semrelease(sema: Ptr<u32>, _handoff: bool, _skip: i64) {
    semrelease(&sema)
}

pub fn fatal(s: GoString) {
    super::fatal(&s)
}
pub fn throw(s: GoString) {
    super::fatal(&s)
}

/// Pinning keeps a goroutine on its processor while it uses that
/// processor's slot of a sync.Pool. Every goroutine here reports
/// processor 0, so pinning takes a lock that makes the slot exclusive.
static PINNED: AtomicBool = AtomicBool::new(false);

pub fn runtime_procPin() -> i64 {
    while PINNED.compare_exchange_weak(false, true, SeqCst, SeqCst).is_err() {
        std::thread::yield_now();
    }
    0
}
pub fn runtime_procUnpin() {
    PINNED.store(false, SeqCst);
}

pub fn runtime_LoadAcquintptr(p: Ptr<u64>) -> u64 {
    unsafe { AtomicU64::from_ptr(p.raw()) }.load(SeqCst)
}
pub fn runtime_StoreReluintptr(p: Ptr<u64>, v: u64) -> u64 {
    unsafe { AtomicU64::from_ptr(p.raw()) }.store(v, SeqCst);
    v
}

pub fn runtime_randn(n: u32) -> u32 {
    ((super::rand64() >> 32) * n as u64 >> 32) as u32
}

/// The runtime empties pools at garbage collection; nothing collects here.
pub fn runtime_registerPoolCleanup(_cleanup: Func<dyn Fn() + Send + Sync>) {}

pub fn runtime_notifyListCheck(_size: u64) {}
