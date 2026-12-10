//! Goroutine accounting, the lock every blocking operation waits under,
//! and Go's deadlock detection.

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};

/// Goroutines that have started and not finished, main's included.
static LIVE: AtomicI64 = AtomicI64::new(1);
/// Goroutines asleep in Go's timers.
static SLEEPING: AtomicI64 = AtomicI64::new(0);

/// The lock that channels, select and the runtime's semaphores share, and
/// the condition every waiter waits on. One lock makes a select's look at
/// all its channels atomic.
pub struct World {
    pub blocked: i64,
}

pub static WORLD: Mutex<World> = Mutex::new(World { blocked: 0 });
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
    WAKE.notify_all();
}

pub fn sleeping(d: i64) {
    SLEEPING.fetch_add(d, Ordering::SeqCst);
}

/// Waits for another goroutine to change something. Every goroutine
/// waiting at once, with none asleep in a timer, is Go's deadlock.
pub fn wait(mut g: MutexGuard<'static, World>) -> MutexGuard<'static, World> {
    g.blocked += 1;
    if g.blocked >= LIVE.load(Ordering::SeqCst) && SLEEPING.load(Ordering::SeqCst) == 0 {
        crate::print::flush_stdout();
        crate::print::write_fd(2, b"fatal error: all goroutines are asleep - deadlock!\n\ngoroutine 1 [chan receive]:\nmain.main()\n");
        std::process::exit(2);
    }
    // The timeout re-checks for a deadlock that no wake-up announces.
    let (g2, _) = WAKE.wait_timeout(g, std::time::Duration::from_millis(100)).unwrap_or_else(|e| e.into_inner());
    g = g2;
    g.blocked -= 1;
    g
}

/// Wakes every waiter to look again.
pub fn notify() {
    WAKE.notify_all();
}

/// Goroutines running, main's included.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}
