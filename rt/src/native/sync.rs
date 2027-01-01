use std::sync::atomic::{AtomicU32, AtomicU8, AtomicUsize, Ordering::SeqCst};
use std::sync::OnceLock;

use crate::func::Func;
use crate::mem::{Ptr, UPtr};
use crate::sema;
use crate::string::GoString;
use crate::Uintptr;

pub fn fatal(msg: GoString) {
    super::fatal(&msg)
}

pub use fatal as throw;

pub fn runtime_Semacquire(s: Ptr<u32>) {
    sema::acquire(unsafe { AtomicU32::from_ptr(s.raw()) }, false)
}

pub fn runtime_SemacquireWaitGroup(s: Ptr<u32>, durable: bool) {
    if durable {
        sema::acquire_idle(unsafe { AtomicU32::from_ptr(s.raw()) })
    } else {
        runtime_Semacquire(s)
    }
}

pub fn runtime_SemacquireRWMutex(s: Ptr<u32>, lifo: bool, _skip: isize) {
    sema::acquire(unsafe { AtomicU32::from_ptr(s.raw()) }, lifo)
}

pub use runtime_SemacquireRWMutex as runtime_SemacquireRWMutexR;

pub fn runtime_Semrelease(s: Ptr<u32>, handoff: bool, _skip: isize) {
    sema::release(unsafe { AtomicU32::from_ptr(s.raw()) }, handoff)
}

#[repr(C)]
struct NotifyList {
    wait: AtomicU32,
    notify: AtomicU32,
    lock: Uintptr,
    head: UPtr,
    tail: UPtr,
}

pub fn runtime_notifyListCheck(size: Uintptr) {
    assert_eq!(size.0, std::mem::size_of::<NotifyList>());
}

fn list<T>(p: &Ptr<T>) -> &NotifyList {
    unsafe { &*p.raw().cast::<NotifyList>() }
}

pub fn runtime_notifyListAdd<T>(p: Ptr<T>) -> u32 {
    list(&p).wait.fetch_add(1, SeqCst)
}

pub fn runtime_notifyListWait<T>(p: Ptr<T>, ticket: u32) {
    sema::wait_until_idle(p.raw() as usize, || (ticket.wrapping_sub(list(&p).notify.load(SeqCst)) as i32) < 0);
}

fn notify<T>(p: Ptr<T>, advance: impl FnOnce(u32, u32) -> u32) {
    let list = list(&p);
    let key = p.raw() as usize;
    let mut g = sema::lock(key);
    let next = list.notify.load(SeqCst);
    let wait = list.wait.load(SeqCst);
    if next == wait {
        return;
    }
    if !g.may_wake(key) {
        super::fatal(&GoString::lit("semaphore wake of synctest goroutine from outside bubble"))
    }
    list.notify.store(advance(next, wait), SeqCst);
    g.wake_all(key);
}

pub fn runtime_notifyListNotifyAll<T>(p: Ptr<T>) {
    notify(p, |_, wait| wait)
}

pub fn runtime_notifyListNotifyOne<T>(p: Ptr<T>) {
    notify(p, |next, _| next.wrapping_add(1))
}

pub fn runtime_randn(n: u32) -> u32 {
    ((super::rand64() as u32 as u64 * u64::from(n)) >> 32) as u32
}

static PINNED: AtomicUsize = AtomicUsize::new(0);

this_thread! {
    static MARK: u8 = const { 0 };
}

fn this_threads_mark() -> usize {
    MARK.with(|mark| &raw const *mark as usize)
}

static CLEANUP: OnceLock<Func<dyn Fn() + Send + Sync>> = OnceLock::new();
static COLLECTIONS: AtomicU8 = AtomicU8::new(0);

pub fn runtime_registerPoolCleanup(cleanup: Func<dyn Fn() + Send + Sync>) {
    assert!(CLEANUP.set(cleanup).is_ok());
}

pub(crate) fn pool_collection() {
    if CLEANUP.get().is_some() {
        let _ = COLLECTIONS.try_update(SeqCst, SeqCst, |n| (n < 2).then_some(n + 1));
    }
}

pub(crate) fn pool_cleanup_due() -> bool {
    COLLECTIONS.load(SeqCst) != 0
}

pub(crate) fn clean_pools() {
    runtime_procPin();
    runtime_procUnpin();
}

pub fn runtime_procPin() -> isize {
    let mark = this_threads_mark();
    while PINNED.compare_exchange_weak(0, mark, SeqCst, SeqCst).is_err() {
        std::thread::yield_now();
    }
    if pool_cleanup_due() {
        for _ in 0..COLLECTIONS.swap(0, SeqCst) {
            CLEANUP.get().unwrap().get()();
        }
    }
    0
}

pub fn runtime_procUnpin() {
    PINNED.store(0, SeqCst);
}

pub(crate) fn pinned() -> bool {
    PINNED.load(SeqCst) != 0
}

pub(crate) fn end_if_this_thread_is_pinned() {
    if PINNED.load(SeqCst) == this_threads_mark() {
        super::fatal(&GoString::lit("unexpected signal during runtime execution"));
    }
}
