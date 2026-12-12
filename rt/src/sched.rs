//! Goroutines, the workers that run them, the lock every blocking
//! operation waits under, and Go's deadlock detection.
//!
//! A goroutine is a stack of its own (stack.rs) and its own state
//! (Local). Workers, GOMAXPROCS threads, take goroutines from one run
//! queue and switch to them; a goroutine runs until it waits or
//! finishes, then switches back to its worker.
//!
//! A goroutine waits for something by its address: a channel's, a
//! mutex's, a semaphore's (wait_on). What changes that thing wakes the
//! goroutines waiting on its address and no others (notify_key), as Go's
//! runtime wakes the goroutines queued on one channel or semaphore: they
//! go back on the run queue. A select waits on all its channels at once.
//! A thread that is not a goroutine's, such as a timer's, waits the same
//! way on a condition variable of its own.
//!
//! A goroutine that holds its worker without waiting, in a system call
//! or a loop, would keep the goroutines behind it from running. A
//! monitor thread starts another worker whenever the run queue has not
//! moved for a millisecond with no worker idle; workers beyond
//! GOMAXPROCS stop when they find nothing to run. The monitor also wakes
//! goroutines asleep in time.Sleep.

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::stack::{switch_to, Context, Stack};

/// Goroutines that have started and not finished, main's included.
static LIVE: AtomicI64 = AtomicI64::new(1);
/// Goroutines asleep in Go's timers.
static SLEEPING: AtomicI64 = AtomicI64::new(0);
/// Goroutines waiting that no wake-up has reached yet. Changed only
/// under the lock.
static BLOCKED: AtomicI64 = AtomicI64::new(0);

/// The lock that channels, select, the runtime's semaphores and the
/// scheduler share. One lock makes a select's look at all its channels
/// atomic. It holds the goroutines waiting, by the address each waits
/// on, and the goroutines ready to run.
pub struct World {
    waiting: Option<HashMap<usize, Vec<Waiter>>>,
    ready: VecDeque<*mut G>,
    /// Goroutines asleep in time.Sleep, by when they wake, and the
    /// address each waits on.
    sleepers: BinaryHeap<Reverse<(Instant, usize)>>,
    /// Workers started and not stopped, and those waiting for work.
    workers: usize,
    idle: usize,
    /// Goroutines taken off the run queue so far: the monitor's measure
    /// of whether it moves.
    taken: u64,
}

// SAFETY: the goroutines the lock holds are touched only under it, or by
// the worker that took one off the run queue.
unsafe impl Send for World {}

pub static WORLD: Mutex<World> = Mutex::new(World { waiting: None, ready: VecDeque::new(), sleepers: BinaryHeap::new(), workers: 0, idle: 0, taken: 0 });

/// Where idle workers wait for goroutines to run.
static WORK: Condvar = Condvar::new();
/// Where the monitor waits.
static MONITOR: Condvar = Condvar::new();

/// A goroutine: its stack and its own state.
pub struct G {
    ctx: Box<Context>,
    local: Local,
    /// Whether a wake-up has reached it since it last waited. Changed only
    /// under the lock.
    woken: bool,
}

/// One waiting: a goroutine, or a thread that is not a goroutine's.
enum Waiter {
    G(*mut G),
    Thread(Arc<Parker>),
}

impl Waiter {
    fn is(&self, other: &Waiter) -> bool {
        match (self, other) {
            (Waiter::G(a), Waiter::G(b)) => a == b,
            (Waiter::Thread(a), Waiter::Thread(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// A waiting thread that is not a goroutine's: the condition it sleeps
/// on, which is used only with WORLD, and whether a wake-up has reached
/// it.
pub struct Parker {
    wake: Condvar,
    woken: AtomicBool,
}

thread_local! {
    static PARKER: Arc<Parker> = Arc::new(Parker { wake: Condvar::new(), woken: AtomicBool::new(false) });
}

/// A worker: its thread's own context, the goroutine it is running, and
/// what the goroutine asks of it when it switches back.
struct Worker {
    /// The thread's own context, leaked for the worker's life.
    ctx: *mut Context,
    current: Cell<*mut G>,
    then: Cell<Then>,
}

/// What a goroutine that switches back to its worker leaves it to do.
#[derive(Default)]
enum Then {
    #[default]
    Nothing,
    /// Release the lock: the goroutine is registered as waiting, and no
    /// wake-up may reach it before it has left its stack.
    Release(MutexGuard<'static, World>),
    /// Put it back on the run queue.
    Requeue,
    /// Free it: it has finished.
    Free,
}

thread_local! {
    static WORKER: Cell<*const Worker> = const { Cell::new(std::ptr::null()) };
}

fn worker() -> Option<&'static Worker> {
    let w = WORKER.with(|w| w.get());
    // SAFETY: a worker's record lives as long as its thread runs
    // goroutines.
    unsafe { w.as_ref() }
}

/// The goroutine this thread is running, if it runs one.
fn current() -> *mut G {
    worker().map_or(std::ptr::null_mut(), |w| w.current.get())
}

/// Switches from the running goroutine back to its worker, leaving it
/// `then` to do, and returns when a worker switches to the goroutine
/// again.
fn switch_to_worker(then: Then) {
    let w = worker().expect("go2rust: a goroutine with no worker");
    let g = w.current.get();
    w.then.set(then);
    // SAFETY: the goroutine is running on this thread; its worker's own
    // context is suspended.
    unsafe { switch_to(&mut *(*g).ctx, w.ctx, 0) };
}

pub fn lock() -> MutexGuard<'static, World> {
    WORLD.lock().unwrap_or_else(|e| e.into_inner())
}

/// The number of workers Go code runs on at once.
fn maxprocs() -> usize {
    crate::native::runtime::GOMAXPROCS(0).max(1) as usize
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
    let gp = current();
    let me = if gp.is_null() {
        let p = PARKER.with(|p| p.clone());
        p.woken.store(false, Ordering::SeqCst);
        Waiter::Thread(p)
    } else {
        // SAFETY: the running goroutine, under the lock.
        unsafe { (*gp).woken = false };
        Waiter::G(gp)
    };
    let waiting = g.waiting.get_or_insert_with(HashMap::new);
    for &k in keys {
        waiting.entry(k).or_default().push(match &me {
            Waiter::G(gp) => Waiter::G(*gp),
            Waiter::Thread(p) => Waiter::Thread(p.clone()),
        });
    }
    let blocked = BLOCKED.fetch_add(1, Ordering::SeqCst) + 1;
    if blocked >= LIVE.load(Ordering::SeqCst) && SLEEPING.load(Ordering::SeqCst) == 0 {
        crate::print::flush_stdout();
        crate::print::write_fd(2, b"fatal error: all goroutines are asleep - deadlock!\n\ngoroutine 1 [chan receive]:\nmain.main()\n");
        std::process::exit(2);
    }
    let mut g = match &me {
        Waiter::Thread(p) => p.wake.wait_while(g, |_| !p.woken.load(Ordering::SeqCst)).unwrap_or_else(|e| e.into_inner()),
        Waiter::G(_) => {
            switch_to_worker(Then::Release(g));
            lock()
        }
    };
    if let Some(waiting) = g.waiting.as_mut() {
        for &k in keys {
            if let Some(ws) = waiting.get_mut(&k) {
                ws.retain(|w| !w.is(&me));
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
        wake(g, w);
    }
}

/// Wakes every waiting goroutine to look again. The caller holds the
/// lock.
pub fn notify_all(g: &mut MutexGuard<'static, World>) {
    let Some(waiting) = g.waiting.take() else { return };
    for (_, ws) in waiting {
        for w in ws {
            wake(g, w);
        }
    }
}

fn wake(g: &mut MutexGuard<'static, World>, w: Waiter) {
    match w {
        Waiter::Thread(p) => {
            if !p.woken.swap(true, Ordering::SeqCst) {
                BLOCKED.fetch_sub(1, Ordering::SeqCst);
                p.wake.notify_one();
            }
        }
        Waiter::G(gp) => {
            // SAFETY: a waiting goroutine, under the lock.
            let woken = unsafe { &mut (*gp).woken };
            if !*woken {
                *woken = true;
                BLOCKED.fetch_sub(1, Ordering::SeqCst);
                ready(g, gp);
            }
        }
    }
}

/// Puts a goroutine on the run queue, and finds a worker for it: an idle
/// one, a new one up to GOMAXPROCS, or else the monitor watches.
fn ready(g: &mut MutexGuard<'static, World>, gp: *mut G) {
    g.ready.push_back(gp);
    if g.idle > 0 {
        WORK.notify_one();
    } else if g.workers < maxprocs() {
        start_worker(g);
    } else {
        MONITOR.notify_one();
    }
}

/// `go f()`: starts a goroutine running `f`.
pub fn spawn(f: impl FnOnce() + Send + 'static) {
    goroutine_started();
    let gp = new_g(Stack::new(), move || {
        crate::panic::run_goroutine(f);
        goroutine_finished();
    });
    let mut g = lock();
    ready(&mut g, gp);
}

/// A goroutine that runs `f` on `stack` and then frees itself.
fn new_g(stack: Stack, f: impl FnOnce() + Send + 'static) -> *mut G {
    let ctx = Context::new(stack, move |_| {
        f();
        switch_to_worker(Then::Free);
    });
    Box::into_raw(Box::new(G { ctx, local: Local::new(), woken: false }))
}

/// Runs the program: `f` as the main goroutine, on main's stack, with
/// this thread as the first worker. Does not return: `f` ends the
/// program.
pub fn run_main(f: impl FnOnce() + Send + 'static) -> ! {
    let gp = new_g(Stack::main(), f);
    {
        let mut g = lock();
        g.workers += 1;
        g.ready.push_back(gp);
    }
    crate::gc::spawn(1 << 20, monitor).detach();
    run_worker(true);
    unreachable!()
}

/// Starts a worker thread. The caller holds the lock.
fn start_worker(g: &mut MutexGuard<'static, World>) {
    g.workers += 1;
    crate::gc::spawn(1 << 20, || run_worker(false)).detach();
}

/// A worker's loop: take a goroutine off the run queue, run it until it
/// switches back, do what it asks. A worker beyond GOMAXPROCS stops when
/// it finds nothing to run; the first stays.
fn run_worker(first: bool) {
    let w = Box::new(Worker { ctx: Box::into_raw(Context::thread()), current: Cell::new(std::ptr::null_mut()), then: Cell::new(Then::Nothing) });
    WORKER.with(|p| p.set(&*w));
    let mut g = lock();
    loop {
        let Some(gp) = g.ready.pop_front() else {
            if !first && g.workers > maxprocs() {
                g.workers -= 1;
                break;
            }
            g.idle += 1;
            g = WORK.wait(g).unwrap_or_else(|e| e.into_inner());
            g.idle -= 1;
            continue;
        };
        g.taken += 1;
        drop(g);
        w.current.set(gp);
        // SAFETY: the goroutine came off the run queue, so it is
        // suspended and no other worker has it.
        unsafe { switch_to(w.ctx, &mut *(*gp).ctx, 0) };
        w.current.set(std::ptr::null_mut());
        match w.then.take() {
            Then::Release(guard) => drop(guard),
            Then::Requeue => {
                let mut g = lock();
                g.ready.push_back(gp);
            }
            // SAFETY: the goroutine has left its stack for good.
            Then::Free => drop(unsafe { Box::from_raw(gp) }),
            Then::Nothing => unreachable!("go2rust: a goroutine switched back with nothing to do"),
        }
        g = lock();
    }
    drop(g);
    WORKER.with(|p| p.set(std::ptr::null()));
    // SAFETY: the thread runs on its own context, which nothing else
    // refers to now.
    drop(unsafe { Box::from_raw(w.ctx) });
}

/// The monitor: starts a worker when the run queue has not moved for a
/// millisecond and no worker is idle, and wakes the goroutines whose
/// sleep is over.
fn monitor() {
    let tick = Duration::from_millis(1);
    let mut g = lock();
    let mut seen = g.taken;
    loop {
        let now = Instant::now();
        while let Some(&Reverse((when, key))) = g.sleepers.peek() {
            if when > now {
                break;
            }
            g.sleepers.pop();
            notify_key(&mut g, key);
        }
        let stalled = !g.ready.is_empty() && g.idle == 0;
        if stalled && g.taken == seen {
            start_worker(&mut g);
        }
        seen = g.taken;
        let next_sleeper = g.sleepers.peek().map(|Reverse((when, _))| when.saturating_duration_since(now));
        let wait = match (stalled, next_sleeper) {
            (true, Some(d)) => Some(d.min(tick)),
            (true, None) => Some(tick),
            (false, d) => d,
        };
        g = match wait {
            Some(d) => MONITOR.wait_timeout(g, d).unwrap_or_else(|e| e.into_inner()).0,
            None => MONITOR.wait(g).unwrap_or_else(|e| e.into_inner()),
        };
    }
}

/// time.Sleep: the goroutine waits for the monitor to wake it, and Go's
/// deadlock check counts it asleep. A thread that is not a goroutine's
/// sleeps.
pub fn sleep(d: Duration) {
    sleeping(1);
    if current().is_null() {
        std::thread::sleep(d);
    } else {
        let until = Instant::now() + d;
        // The goroutine's stack holds this while it sleeps: its address
        // is the goroutine's own.
        let token = 0u8;
        let key = &token as *const u8 as usize;
        let mut g = lock();
        g.sleepers.push(Reverse((until, key)));
        MONITOR.notify_one();
        while Instant::now() < until {
            g = wait_on(g, key);
        }
    }
    sleeping(-1);
}

/// runtime.Gosched: lets the goroutines ready to run go first.
pub fn yield_now() {
    if current().is_null() {
        std::thread::yield_now();
    } else {
        switch_to_worker(Then::Requeue);
    }
}

/// What a goroutine keeps for itself, which other goroutines' code does
/// not see.
pub struct Local {
    /// The panics in progress, innermost last, and their state (panic.rs).
    pub(crate) panics: std::cell::RefCell<Vec<crate::panic::Panicking>>,
    pub(crate) pending: Cell<Option<usize>>,
    pub(crate) armed: Cell<Option<(usize, crate::panic::Callee)>>,
    /// Whether this is the main goroutine.
    pub(crate) main: Cell<bool>,
    /// runtime/pprof's labels.
    pub(crate) labels: Cell<crate::mem::UPtr>,
    /// crypto/internal/fips140's service indicator.
    pub(crate) fips_indicator: Cell<u8>,
}

impl Local {
    pub(crate) const fn new() -> Local {
        Local {
            panics: std::cell::RefCell::new(Vec::new()),
            pending: Cell::new(None),
            armed: Cell::new(None),
            main: Cell::new(false),
            labels: Cell::new(crate::mem::UPtr { p: std::ptr::null_mut() }),
            fips_indicator: Cell::new(0),
        }
    }
}

thread_local! {
    /// The state of a thread that runs Go code outside any goroutine: a
    /// timer's, iter.Pull's.
    static THREAD_LOCAL: Local = const { Local::new() };
}

/// The running goroutine's own state.
pub fn local() -> &'static Local {
    let gp = current();
    if !gp.is_null() {
        // SAFETY: the running goroutine lives while its code runs, and
        // only its code uses its state.
        return unsafe { &(*gp).local };
    }
    // SAFETY: the reference is used by the thread's code, which runs on
    // the thread while it lives.
    THREAD_LOCAL.with(|l| unsafe { &*(l as *const Local) })
}

/// Goroutines running, main's included.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}
