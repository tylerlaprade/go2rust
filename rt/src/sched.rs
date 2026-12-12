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
//! monitor thread starts another worker whenever every worker has held
//! one goroutine for 10 ms, gc's time slice, with others ready to run;
//! workers beyond GOMAXPROCS stop when they find nothing to run. The
//! monitor also wakes goroutines asleep in time.Sleep and fires timers.

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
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
    /// What the monitor does at a time on the runtime's clock (nanotime):
    /// wake a goroutine asleep in time.Sleep, by the address it waits on,
    /// with a generation of 0; or fire a timer, by its key and generation
    /// (native/time.rs).
    timers: BinaryHeap<Reverse<(i64, usize, u64)>>,
    /// Workers started and not stopped, those not yet running, and those
    /// waiting for work.
    workers: usize,
    starting: usize,
    idle: usize,
    /// Goroutines taken off the run queue so far: the monitor's measure
    /// of whether it moves.
    taken: u64,
    /// What the workers share with the monitor.
    shared: Vec<Arc<Shared>>,
    /// Whether the monitor is watching the workers, waking every
    /// millisecond, so that a goroutine made ready need not wake it.
    watching: bool,
}

// SAFETY: the goroutines the lock holds are touched only under it, or by
// the worker that took one off the run queue.
unsafe impl Send for World {}

pub static WORLD: Mutex<World> = Mutex::new(World { waiting: None, ready: VecDeque::new(), timers: BinaryHeap::new(), workers: 0, starting: 0, idle: 0, taken: 0, shared: Vec::new(), watching: false });

/// The most workers the monitor starts, as gc limits a program's threads.
const MAX_WORKERS: usize = 10_000;
/// How long every worker must hold one goroutine, with others ready,
/// before the monitor starts another worker.
const SLICE: Duration = Duration::from_millis(10);

/// Where idle workers wait for goroutines to run.
static WORK: Condvar = Condvar::new();
/// The run queue's length, read without the lock by spinning workers.
static READY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Workers spinning for a goroutine to run before they sleep.
static SPINNING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// How long a worker that finds nothing to run spins before it sleeps.
const SPIN: Duration = Duration::from_micros(50);

impl World {
    fn push(&mut self, gp: *mut G) {
        self.ready.push_back(gp);
        READY.store(self.ready.len(), Ordering::Relaxed);
    }

    fn pop(&mut self) -> Option<*mut G> {
        let gp = self.ready.pop_front();
        READY.store(self.ready.len(), Ordering::Relaxed);
        gp
    }
}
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
    shared: Arc<Shared>,
    current: Cell<*mut G>,
    then: Cell<Then>,
}

/// What the monitor sees of a worker.
struct Shared {
    /// Its switches to goroutines: the monitor's measure of whether one
    /// goroutine holds it.
    switches: AtomicU64,
    /// The goroutine it runs next: one its goroutine woke, which usually
    /// waits for it to wait in turn, as in a ping-pong over a channel.
    /// Running it here saves a switch of threads. Changed only under the
    /// lock; the monitor moves it to the run queue if the worker's
    /// goroutine keeps running.
    next: std::sync::atomic::AtomicPtr<G>,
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
                ready_next(g, gp);
            }
        }
    }
}

/// Readies a goroutine woken by the running one, to run next on the same
/// worker; the goroutine that was to run next goes on the run queue.
/// Woken by a thread that is not a goroutine's, it goes on the run queue.
fn ready_next(g: &mut MutexGuard<'static, World>, gp: *mut G) {
    let gp = match worker() {
        Some(w) if !w.current.get().is_null() => w.shared.next.swap(gp, Ordering::SeqCst),
        _ => gp,
    };
    if !gp.is_null() {
        ready(g, gp);
    }
}

/// Puts a goroutine on the run queue, and finds a worker for it: an idle
/// one, a new one up to GOMAXPROCS, or else the monitor watches.
fn ready(g: &mut MutexGuard<'static, World>, gp: *mut G) {
    g.push(gp);
    if SPINNING.load(Ordering::SeqCst) > 0 {
        // A spinning worker will take it.
    } else if g.idle > 0 {
        WORK.notify_one();
    } else if g.workers < maxprocs() {
        start_worker(g);
    } else if !g.watching {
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
        g.push(gp);
    }
    crate::gc::spawn(1 << 20, monitor).detach();
    run_worker(true);
    unreachable!()
}

/// Starts a worker thread. The caller holds the lock.
fn start_worker(g: &mut MutexGuard<'static, World>) {
    g.workers += 1;
    g.starting += 1;
    crate::gc::spawn(1 << 20, || run_worker(false)).detach();
}

/// A worker's loop: take a goroutine off the run queue, run it until it
/// switches back, do what it asks. A worker beyond GOMAXPROCS stops when
/// it finds nothing to run; the first stays.
fn run_worker(first: bool) {
    let shared = Arc::new(Shared { switches: AtomicU64::new(0), next: std::sync::atomic::AtomicPtr::new(std::ptr::null_mut()) });
    let w = Box::new(Worker { ctx: Box::into_raw(Context::thread()), shared, current: Cell::new(std::ptr::null_mut()), then: Cell::new(Then::Nothing) });
    WORKER.with(|p| p.set(&*w));
    let mut g = lock();
    g.shared.push(w.shared.clone());
    if !first {
        g.starting -= 1;
    }
    loop {
        let next = w.shared.next.swap(std::ptr::null_mut(), Ordering::SeqCst);
        let Some(gp) = (if next.is_null() { g.pop() } else { Some(next) }) else {
            if !first && g.workers > maxprocs() {
                g.workers -= 1;
                g.shared.retain(|p| !Arc::ptr_eq(p, &w.shared));
                break;
            }
            // Spin a little before sleeping: the goroutine that just
            // switched back has often woken one that comes within
            // microseconds, as in a ping-pong over a channel, and waking
            // a sleeping thread takes longer than the handoff.
            SPINNING.fetch_add(1, Ordering::SeqCst);
            drop(g);
            let until = Instant::now() + SPIN;
            while READY.load(Ordering::Relaxed) == 0 && Instant::now() < until {
                std::hint::spin_loop();
            }
            g = lock();
            SPINNING.fetch_sub(1, Ordering::SeqCst);
            if !g.ready.is_empty() {
                continue;
            }
            g.idle += 1;
            g = WORK.wait(g).unwrap_or_else(|e| e.into_inner());
            g.idle -= 1;
            continue;
        };
        g.taken += 1;
        drop(g);
        w.shared.switches.fetch_add(1, Ordering::Relaxed);
        w.current.set(gp);
        // SAFETY: the goroutine came off the run queue, so it is
        // suspended and no other worker has it.
        unsafe { switch_to(w.ctx, &mut *(*gp).ctx, 0) };
        w.current.set(std::ptr::null_mut());
        match w.then.take() {
            Then::Release(guard) => drop(guard),
            Then::Requeue => {
                let mut g = lock();
                g.push(gp);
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

/// The monitor: starts a worker when every worker has been running one
/// goroutine for 10 ms (gc's time slice, after which it would preempt
/// the goroutine) with others ready to run, and wakes the goroutines
/// whose sleep is over. A collection, which stops every thread, does not
/// count, and neither does a worker still starting.
fn monitor() {
    let tick = Duration::from_millis(1);
    let mut g = lock();
    // Since when, and at what progress, every worker has been held.
    let mut held: Option<(Instant, Progress)> = None;
    // Each worker's switches when the monitor last looked, by its record.
    let mut last: HashMap<usize, u64> = HashMap::new();
    let mut stale: Vec<*mut G> = Vec::new();
    loop {
        let now = Instant::now();
        let clock = crate::native::nanotime();
        let mut fire = Vec::new();
        while let Some(&Reverse((when, key, gen))) = g.timers.peek() {
            if when > clock {
                break;
            }
            g.timers.pop();
            if gen == 0 {
                notify_key(&mut g, key);
            } else {
                fire.push((key, gen));
            }
        }
        if !fire.is_empty() {
            // A timer's function is Go code, which takes the lock.
            drop(g);
            for (key, gen) in fire {
                crate::native::time::fire(key, gen);
            }
            g = lock();
            continue;
        }
        // A goroutine to run next on a worker whose goroutine has kept
        // running since the last look goes on the run queue. (The
        // monitor reuses its buffers: it looks every millisecond.)
        stale.clear();
        for s in &g.shared {
            let n = s.switches.load(Ordering::Relaxed);
            if last.insert(Arc::as_ptr(s) as usize, n) == Some(n) {
                let gp = s.next.swap(std::ptr::null_mut(), Ordering::SeqCst);
                if !gp.is_null() {
                    stale.push(gp);
                }
            }
        }
        if last.len() > g.shared.len() {
            let ids: Vec<usize> = g.shared.iter().map(|s| Arc::as_ptr(s) as usize).collect();
            last.retain(|id, _| ids.contains(id));
        }
        for &gp in &stale {
            ready(&mut g, gp);
        }
        let stalled = !g.ready.is_empty() && g.idle == 0 && g.starting == 0;
        held = match held {
            Some((since, p)) if stalled && p == Progress::of(&g) => {
                if now - since >= SLICE && g.workers < MAX_WORKERS {
                    start_worker(&mut g);
                    None
                } else {
                    Some((since, p))
                }
            }
            _ if stalled => Some((now, Progress::of(&g))),
            _ => None,
        };
        // While a worker runs a goroutine, the monitor looks every
        // millisecond.
        let busy = g.workers > g.idle;
        g.watching = busy;
        let next_sleeper = g.timers.peek().map(|Reverse((when, _, _))| Duration::from_nanos(when.saturating_sub(clock).max(0) as u64));
        let wait = match (busy, next_sleeper) {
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

/// What the monitor measures the workers' progress by: goroutines taken
/// off the run queue, each worker's switches, and collections, which
/// stop every thread.
#[derive(PartialEq)]
struct Progress {
    taken: u64,
    switches: Vec<u64>,
    collections: usize,
}

impl Progress {
    fn of(g: &World) -> Progress {
        Progress { taken: g.taken, switches: g.shared.iter().map(|p| p.switches.load(Ordering::Relaxed)).collect(), collections: crate::gc::collections() }
    }
}

/// Has the monitor fire the timer with `key` and generation `gen`
/// (non-zero) at `when` on the runtime's clock.
pub(crate) fn add_timer(when: i64, key: usize, gen: u64) {
    let mut g = lock();
    g.timers.push(Reverse((when, key, gen)));
    MONITOR.notify_one();
}

/// time.Sleep: the goroutine waits for the monitor to wake it, and Go's
/// deadlock check counts it asleep. A thread that is not a goroutine's
/// sleeps.
pub fn sleep(d: Duration) {
    sleeping(1);
    if current().is_null() {
        std::thread::sleep(d);
    } else {
        let until = crate::native::nanotime().saturating_add(d.as_nanos().min(i64::MAX as u128) as i64);
        // The goroutine's stack holds this while it sleeps: its address
        // is the goroutine's own.
        let token = 0u8;
        let key = &token as *const u8 as usize;
        let mut g = lock();
        g.timers.push(Reverse((until, key, 0)));
        MONITOR.notify_one();
        while crate::native::nanotime() < until {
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
