//! Goroutine accounting, the lock every blocking operation waits under,
//! and Go's deadlock detection.
//!
//! A goroutine waits for something by its address: a channel's, a
//! mutex's, a semaphore's (wait_on). What changes that thing wakes the
//! goroutines waiting on its address and no others (notify_key), as Go's
//! runtime wakes the goroutines queued on one channel or semaphore. A
//! select waits on all its channels at once.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

/// Goroutines that have started and not finished, main's included.
static LIVE: AtomicI64 = AtomicI64::new(1);
/// Goroutines asleep in Go's timers.
static SLEEPING: AtomicI64 = AtomicI64::new(0);
/// Goroutines waiting that no wake-up has reached yet. Changed only
/// under the lock.
static BLOCKED: AtomicI64 = AtomicI64::new(0);

/// The lock that channels, select and the runtime's semaphores share. One
/// lock makes a select's look at all its channels atomic. It holds the
/// goroutines waiting, by the address each waits on.
pub struct World {
    waiting: Option<HashMap<usize, Vec<Arc<Parker>>>>,
}

pub static WORLD: Mutex<World> = Mutex::new(World { waiting: None });

/// A waiting goroutine's thread: the condition it sleeps on, which is
/// used only with WORLD, and whether a wake-up has reached it.
pub struct Parker {
    wake: Condvar,
    woken: AtomicBool,
}

thread_local! {
    static PARKER: Arc<Parker> = Arc::new(Parker { wake: Condvar::new(), woken: AtomicBool::new(false) });
}

pub fn lock() -> MutexGuard<'static, World> {
    WORLD.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn goroutine_started() {
    LIVE.fetch_add(1, Ordering::SeqCst);
}

pub fn goroutine_finished() {
    LIVE.fetch_sub(1, Ordering::SeqCst);
    let mut g = lock();
    recheck(&mut g);
}

pub fn sleeping(d: i64) {
    SLEEPING.fetch_add(d, Ordering::SeqCst);
    if d < 0 {
        let mut g = lock();
        recheck(&mut g);
    }
}

/// Every goroutine left waiting, with none asleep in a timer: the waiters
/// look again, and the last to wait finds Go's deadlock. A goroutine
/// finishing or waking from a timer can leave the program so, and
/// otherwise only a goroutine starting to wait can, which looks itself.
/// The caller holds the lock.
fn recheck(g: &mut MutexGuard<'static, World>) {
    if BLOCKED.load(Ordering::SeqCst) >= LIVE.load(Ordering::SeqCst) && SLEEPING.load(Ordering::SeqCst) == 0 {
        notify_all(g);
    }
}

/// Waits for a change to the thing at `key`. Every goroutine waiting at
/// once, with none asleep in a timer, is Go's deadlock. A waiter that a
/// wake-up has reached is not waiting until it waits again: it has yet
/// to look at what changed.
pub fn wait_on(g: MutexGuard<'static, World>, key: usize) -> MutexGuard<'static, World> {
    wait_on_any(g, &[key])
}

/// Waits for a change to any of the things at `keys`: a select's
/// channels.
pub fn wait_on_any(mut g: MutexGuard<'static, World>, keys: &[usize]) -> MutexGuard<'static, World> {
    let me = PARKER.with(|p| p.clone());
    me.woken.store(false, Ordering::SeqCst);
    let waiting = g.waiting.get_or_insert_with(HashMap::new);
    for &k in keys {
        waiting.entry(k).or_default().push(me.clone());
    }
    let blocked = BLOCKED.fetch_add(1, Ordering::SeqCst) + 1;
    if blocked >= LIVE.load(Ordering::SeqCst) && SLEEPING.load(Ordering::SeqCst) == 0 {
        crate::print::flush_stdout();
        crate::print::write_fd(2, b"fatal error: all goroutines are asleep - deadlock!\n\ngoroutine 1 [chan receive]:\nmain.main()\n");
        std::process::exit(2);
    }
    let mut g = me.wake.wait_while(g, |_| !me.woken.load(Ordering::SeqCst)).unwrap_or_else(|e| e.into_inner());
    if let Some(waiting) = g.waiting.as_mut() {
        for &k in keys {
            if let Some(ws) = waiting.get_mut(&k) {
                ws.retain(|w| !Arc::ptr_eq(w, &me));
                if ws.is_empty() {
                    waiting.remove(&k);
                }
            }
        }
    }
    g
}

/// Wakes the goroutines waiting on the thing at `key` to look again.
/// The caller holds the lock.
pub fn notify_key(g: &mut MutexGuard<'static, World>, key: usize) {
    let Some(ws) = g.waiting.as_mut().and_then(|w| w.remove(&key)) else { return };
    for w in ws {
        wake(&w);
    }
}

/// Wakes every waiting goroutine to look again. The caller holds the
/// lock.
pub fn notify_all(g: &mut MutexGuard<'static, World>) {
    let Some(waiting) = g.waiting.as_mut() else { return };
    for (_, ws) in waiting.drain() {
        for w in ws {
            wake(&w);
        }
    }
}

fn wake(w: &Parker) {
    if !w.woken.swap(true, Ordering::SeqCst) {
        BLOCKED.fetch_sub(1, Ordering::SeqCst);
        w.wake.notify_one();
    }
}

/// What a goroutine keeps for itself, which other goroutines' code does
/// not see.
pub struct Local {
    /// The panics in progress, innermost last, and their state (panic.rs).
    pub(crate) panics: std::cell::RefCell<Vec<crate::panic::Panicking>>,
    pub(crate) pending: std::cell::Cell<Option<usize>>,
    pub(crate) armed: std::cell::Cell<Option<(usize, crate::panic::Callee)>>,
    /// Whether this is the main goroutine.
    pub(crate) main: std::cell::Cell<bool>,
    /// runtime/pprof's labels.
    pub(crate) labels: std::cell::Cell<crate::mem::UPtr>,
    /// crypto/internal/fips140's service indicator.
    pub(crate) fips_indicator: std::cell::Cell<u8>,
}

impl Local {
    pub(crate) const fn new() -> Local {
        Local {
            panics: std::cell::RefCell::new(Vec::new()),
            pending: std::cell::Cell::new(None),
            armed: std::cell::Cell::new(None),
            main: std::cell::Cell::new(false),
            labels: std::cell::Cell::new(crate::mem::UPtr { p: std::ptr::null_mut() }),
            fips_indicator: std::cell::Cell::new(0),
        }
    }
}

thread_local! {
    static THREAD_LOCAL: Local = const { Local::new() };
}

/// The running goroutine's own state. Each goroutine is a thread of its
/// own.
pub fn local() -> &'static Local {
    // SAFETY: the reference is used by the goroutine's code, which runs
    // on its thread while the thread lives.
    THREAD_LOCAL.with(|l| unsafe { &*(l as *const Local) })
}

/// Goroutines running, main's included.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}
