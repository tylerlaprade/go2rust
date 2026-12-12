//! Goroutine accounting, the lock every blocking operation waits under,
//! and Go's deadlock detection.

use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};

/// Goroutines that have started and not finished, main's included.
static LIVE: AtomicI64 = AtomicI64::new(1);
/// Goroutines asleep in Go's timers.
static SLEEPING: AtomicI64 = AtomicI64::new(0);
/// Goroutines waiting that no wake-up has reached yet. Changed only
/// under the lock.
static BLOCKED: AtomicI64 = AtomicI64::new(0);
/// Counts wake-ups, so that a waiter knows whether one reached it.
static EPOCH: AtomicU64 = AtomicU64::new(0);

/// The lock that channels, select and the runtime's semaphores share, and
/// the condition every waiter waits on. One lock makes a select's look at
/// all its channels atomic.
pub struct World {}

pub static WORLD: Mutex<World> = Mutex::new(World {});
pub static WAKE: Condvar = Condvar::new();

pub fn lock() -> MutexGuard<'static, World> {
    WORLD.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn goroutine_started() {
    LIVE.fetch_add(1, Ordering::SeqCst);
}

pub fn goroutine_finished() {
    LIVE.fetch_sub(1, Ordering::SeqCst);
    let _g = lock();
    notify();
}

pub fn sleeping(d: i64) {
    SLEEPING.fetch_add(d, Ordering::SeqCst);
}

/// Waits for another goroutine to change something. Every goroutine
/// waiting at once, with none asleep in a timer, is Go's deadlock. A
/// waiter that a wake-up has reached is not waiting until it waits again:
/// it has yet to look at what changed.
pub fn wait(g: MutexGuard<'static, World>) -> MutexGuard<'static, World> {
    let epoch = EPOCH.load(Ordering::SeqCst);
    let blocked = BLOCKED.fetch_add(1, Ordering::SeqCst) + 1;
    if blocked >= LIVE.load(Ordering::SeqCst) && SLEEPING.load(Ordering::SeqCst) == 0 {
        crate::print::flush_stdout();
        crate::print::write_fd(2, b"fatal error: all goroutines are asleep - deadlock!\n\ngoroutine 1 [chan receive]:\nmain.main()\n");
        std::process::exit(2);
    }
    // The timeout re-checks for a deadlock that no wake-up announces.
    let (g, _) = WAKE.wait_timeout(g, std::time::Duration::from_millis(100)).unwrap_or_else(|e| e.into_inner());
    if EPOCH.load(Ordering::SeqCst) == epoch {
        BLOCKED.fetch_sub(1, Ordering::SeqCst);
    }
    g
}

/// Wakes every waiter to look again. The caller holds the lock. With
/// no goroutine waiting, there is nobody to wake: every goroutine that
/// waited has been reached since, and holds or waits for the lock, so it
/// looks at the change once it has it.
pub fn notify() {
    EPOCH.fetch_add(1, Ordering::SeqCst);
    if BLOCKED.swap(0, Ordering::SeqCst) > 0 {
        WAKE.notify_all();
    }
}

/// Goroutines running, main's included.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}
