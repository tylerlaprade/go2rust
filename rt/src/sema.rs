//! Waiting for a change at an address, as gc's semaphore table does
//! (runtime/sema.go): sync.Mutex, RWMutex, WaitGroup and Cond, and the
//! runtime semaphores internal/poll sleeps on, wait here.
//!
//! The waiters of an address queue in one of a fixed set of buckets,
//! chosen by the address, under the bucket's own lock, and park: the
//! lock is released once the goroutine is off its stack, so a waker,
//! which takes the bucket's lock, finds it parked (sched::park). Waiters
//! of two things contend on one lock only when the things share a bucket,
//! never on the scheduler's lock. The bucket's lock also guards the state
//! of a primitive that needs more than one atomic word, as RWMutex's.

use std::cell::UnsafeCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::SeqCst};
use std::sync::{Mutex, MutexGuard};

use crate::sched::{self, Guards, Parked};

/// gc's semTabSize: a prime, so that addresses spread over the buckets.
const BUCKETS: usize = 251;

struct Bucket {
    lock: Mutex<()>,
    /// The waiters, first to wait first, with the address each waits on.
    /// Changed only under the lock.
    waiters: UnsafeCell<VecDeque<Waiter>>,
    /// The waiters in acquire, read without the lock by release.
    nwait: AtomicUsize,
}

/// One waiting at an address.
struct Waiter {
    key: usize,
    who: Parked,
    /// For a semaphore's waiter, in its frame: whether release handed it
    /// the count (gc's sudog.ticket). Null for other waits.
    ticket: *const AtomicBool,
}

// SAFETY: the waiters are touched only under the bucket's lock, and a
// ticket only by the goroutine that takes its waiter off the queue.
unsafe impl Sync for Bucket {}

static TABLE: [Bucket; BUCKETS] = [const { Bucket { lock: Mutex::new(()), waiters: UnsafeCell::new(VecDeque::new()), nwait: AtomicUsize::new(0) } }; BUCKETS];

/// The lock of an address's bucket, held: waiting and waking at the
/// address go through it.
pub struct Guard {
    g: MutexGuard<'static, ()>,
    bucket: &'static Bucket,
}

fn bucket(key: usize) -> &'static Bucket {
    // Objects are 4-byte aligned at least: the low bits say nothing.
    &TABLE[(key >> 2) % BUCKETS]
}

/// Locks the bucket of the address `key`.
pub fn lock(key: usize) -> Guard {
    let bucket = bucket(key);
    Guard { g: bucket.lock.lock().unwrap_or_else(|e| e.into_inner()), bucket }
}

impl Guard {
    fn waiters(&mut self) -> &mut VecDeque<Waiter> {
        // SAFETY: the bucket's lock is held.
        unsafe { &mut *self.bucket.waiters.get() }
    }

    /// Waits for a wake-up at `key`, with the lock released meanwhile,
    /// and locks again. Every goroutine waiting at once, with none asleep
    /// in a timer, is Go's deadlock.
    pub fn wait(self, key: usize) -> Guard {
        self.wait_by(key, sched::park)
    }

    fn wait_by(mut self, key: usize, park: fn(Guards)) -> Guard {
        let who = sched::parker();
        self.waiters().push_back(Waiter { key, who, ticket: std::ptr::null() });
        park(Guards::One(self.g));
        lock(key)
    }

    pub fn waited(&mut self, key: usize) -> bool {
        self.waiters().iter().any(|w| w.key == key)
    }

    pub fn may_wake(&mut self, key: usize) -> bool {
        self.waiters().iter().filter(|w| w.key == key).all(|w| sched::may_wake(&w.who))
    }

    /// Takes the longest waiting at `key` off the queue.
    fn dequeue(&mut self, key: usize) -> Option<Waiter> {
        let ws = self.waiters();
        let i = ws.iter().position(|w| w.key == key)?;
        ws.remove(i)
    }

    /// Wakes the goroutine that has waited longest at `key`, if one
    /// waits: whether one did.
    pub fn wake_one(&mut self, key: usize) -> bool {
        let Some(w) = self.dequeue(key) else { return false };
        sched::unpark(w.who);
        true
    }

    /// Wakes every goroutine waiting at `key`.
    pub fn wake_all(&mut self, key: usize) {
        let ws = self.waiters();
        if ws.is_empty() {
            return;
        }
        let mut woken = Vec::new();
        ws.retain(|w| {
            if w.key == key {
                woken.push(w.who.clone_ref());
                false
            } else {
                true
            }
        });
        for p in woken {
            sched::unpark(p);
        }
    }
}

/// Waits until `ready` holds, looking again after each wake-up at `key`.
pub fn wait_until(key: usize, ready: impl FnMut() -> bool) {
    wait_until_by(key, sched::park, ready)
}

pub fn wait_until_idle(key: usize, ready: impl FnMut() -> bool) {
    wait_until_by(key, sched::park_idle, ready)
}

fn wait_until_by(key: usize, park: fn(Guards), mut ready: impl FnMut() -> bool) {
    if ready() {
        return;
    }
    let mut g = lock(key);
    while !ready() {
        g = g.wait_by(key, park);
    }
}

pub fn wait_forever() -> ! {
    wait_until_idle(0, || false);
    unreachable!("go2rust: a goroutine waiting for good woke")
}

/// Wakes every goroutine waiting at `key` to look again.
pub fn wake(key: usize) {
    lock(key).wake_all(key);
}

// ---- Semaphores: gc's semacquire and semrelease, which sync.Mutex and
// internal/poll sleep on.

/// Takes one from the count if it is not zero.
fn can_acquire(sema: &AtomicU32) -> bool {
    let mut v = sema.load(SeqCst);
    while v > 0 {
        match sema.compare_exchange(v, v - 1, SeqCst, SeqCst) {
            Ok(_) => return true,
            Err(now) => v = now,
        }
    }
    false
}

/// gc's semacquire: waits until the count at `sema` is above zero, and
/// takes one. A waiter that waited before, as a woken sync.Mutex waiter
/// does, queues first (`lifo`).
pub fn acquire(sema: &AtomicU32, lifo: bool) {
    acquire_by(sema, lifo, sched::park)
}

/// acquire by a goroutine that only its own synctest bubble can wake.
pub fn acquire_idle(sema: &AtomicU32) {
    acquire_by(sema, false, sched::park_idle)
}

fn acquire_by(sema: &AtomicU32, lifo: bool, park: fn(Guards)) {
    if can_acquire(sema) {
        return;
    }
    let key = sema as *const AtomicU32 as usize;
    let ticket = AtomicBool::new(false);
    loop {
        let mut g = lock(key);
        g.bucket.nwait.fetch_add(1, SeqCst);
        if can_acquire(sema) {
            g.bucket.nwait.fetch_sub(1, SeqCst);
            return;
        }
        let w = Waiter { key, who: sched::parker(), ticket: &ticket };
        if lifo {
            g.waiters().push_front(w);
        } else {
            g.waiters().push_back(w);
        }
        park(Guards::One(g.g));
        if ticket.load(SeqCst) || can_acquire(sema) {
            return;
        }
    }
}

/// gc's semrelease: adds one to the count at `sema` and wakes its longest
/// waiter. With `handoff`, the waiter is given the count, and this
/// goroutine yields to it, as sync.Mutex's starvation mode does.
pub fn release(sema: &AtomicU32, handoff: bool) {
    let key = sema as *const AtomicU32 as usize;
    sema.fetch_add(1, SeqCst);
    let b = bucket(key);
    if b.nwait.load(SeqCst) == 0 {
        return;
    }
    let mut g = lock(key);
    if b.nwait.load(SeqCst) == 0 {
        return;
    }
    let Some(w) = g.dequeue(key) else { return };
    b.nwait.fetch_sub(1, SeqCst);
    drop(g);
    let handed = handoff && can_acquire(sema);
    if handed {
        // SAFETY: the waiter is parked, and its frame holds the ticket
        // until it is woken.
        unsafe { (*w.ticket).store(true, SeqCst) };
    }
    sched::unpark(w.who);
    if handed && !crate::native::sync::pinned() {
        sched::go_behind_the_ready();
    }
}
