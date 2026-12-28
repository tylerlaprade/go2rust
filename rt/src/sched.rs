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
//!
//! A coroutine (Coro), which iter.Pull runs a sequence on, is a
//! goroutine that runs only when the goroutine holding it hands over its
//! worker, and that hands the worker back in turn, as gc's coroswitch
//! does.

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicPtr, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::bubble::Bubble;
use crate::lines::{Created, StartedBy};
use crate::stack::{switch_to, Context, Stack};

/// Goroutines that have started and not finished, main's included.
static LIVE: AtomicI64 = AtomicI64::new(1);
static MAIN_EXITED: AtomicBool = AtomicBool::new(false);
static DEADLOCK_REPORTED: AtomicBool = AtomicBool::new(false);
/// What Go's deadlock check weighs, in one word, so that one read sees
/// all of it at one moment: in the high half, what can still wake a
/// goroutine, every live goroutine and every armed timer (a sleeping
/// goroutine's too); in the low half, the goroutines waiting that no
/// wake-up has reached yet. As many waiting as there are wakers is Go's
/// deadlock: every goroutine waits, and no timer will wake one. (Two
/// counters read one after the other could each be read at a different
/// moment, and add up to a deadlock that never was.)
static WEIGHT: AtomicU64 = AtomicU64::new(WAKER);
const WAKER: u64 = 1 << 32;
const WAITER: u64 = 1;

/// Whether a weight is a deadlock.
fn dead(w: u64) -> bool {
    w & (WAKER - 1) >= w >> 32
}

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
    monitored: bool,
    last_id: u64,
    spare: Vec<Arc<Shared>>,
    wanted_of_the_monitor: usize,
}

// SAFETY: the goroutines the lock holds are touched only under it, or by
// the worker that took one off the run queue.
unsafe impl Send for World {}

pub static WORLD: Mutex<World> = Mutex::new(World { waiting: None, ready: VecDeque::new(), timers: BinaryHeap::new(), workers: 0, starting: 0, idle: 0, taken: 0, shared: Vec::new(), monitored: false, last_id: crate::lines::MAIN, spare: Vec::new(), wanted_of_the_monitor: 0 });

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
/// World's workers and idle workers, for can_spin to read without the
/// lock. Changed with them, under the lock.
static WORKERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static IDLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl World {
    fn push(&mut self, gp: *mut G) {
        self.ready.push_back(gp);
        READY.store(self.ready.len(), Ordering::Relaxed);
    }

    fn push_front(&mut self, gp: *mut G) {
        self.ready.push_front(gp);
        READY.store(self.ready.len(), Ordering::Relaxed);
    }

    fn pop(&mut self) -> Option<*mut G> {
        let gp = self.ready.pop_front();
        READY.store(self.ready.len(), Ordering::Relaxed);
        gp
    }
}
/// Whether the monitor is watching the workers, waking every
/// millisecond, so that a goroutine made ready need not wake it.
static WATCHING: AtomicBool = AtomicBool::new(false);
/// Where the monitor waits.
static MONITOR: crate::platform::Alarm = crate::platform::Alarm::new();

/// A goroutine: its stack and its own state.
pub struct G {
    ctx: Box<Context>,
    local: Local,
    /// Whether a wake-up has reached it since it last waited. Changed only
    /// under the lock.
    woken: bool,
    idle: Cell<Option<&'static Bubble>>,
    locked_to: Cell<*const Shared>,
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

this_thread! {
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
    #[cfg(unix)]
    fault_stack: crate::platform::FaultStack,
    next: Cell<*const Worker>,
}

/// What the monitor sees of a worker.
struct Shared {
    /// Its switches to goroutines: the monitor's measure of whether one
    /// goroutine holds it.
    switches: AtomicU64,
    /// The goroutine it runs next: one its goroutine woke, which usually
    /// waits for it to wait in turn, as in a ping-pong over a channel.
    /// Running it here saves a switch of threads. Swapped atomically, by
    /// the worker's goroutine and its worker, and by the monitor, which
    /// moves it to the run queue if the worker's goroutine keeps running.
    next: std::sync::atomic::AtomicPtr<G>,
    wake: Condvar,
    given: AtomicPtr<G>,
    resumed: AtomicBool,
}

/// What a goroutine that switches back to its worker leaves it to do.
#[derive(Default)]
enum Then {
    #[default]
    Nothing,
    /// Release the lock: the goroutine is registered as waiting, and no
    /// wake-up may reach it before it has left its stack.
    Release(MutexGuard<'static, World>),
    /// Release the locks of the channels it waits on, for the same
    /// reason (park).
    Unlock(Guards),
    Idle(Guards, &'static Bubble),
    /// Put it back on the run queue.
    Requeue,
    /// Free it: it has finished.
    Free,
}

this_thread! {
    static WORKER: Cell<*const Worker> = const { Cell::new(std::ptr::null()) };
}

#[derive(Clone, Copy, PartialEq)]
struct Locks {
    by_the_program: u32,
    by_the_runtime: u32,
}

const UNLOCKED: Locks = Locks { by_the_program: 0, by_the_runtime: 0 };

this_thread! {
    static LOCKS: Cell<Locks> = const { Cell::new(UNLOCKED) };
}

#[inline(never)]
fn locks() -> &'static Cell<Locks> {
    LOCKS.with(|l| unsafe { &*(l as *const Cell<Locks>) })
}

pub(crate) fn is_locked_to_its_thread() -> bool {
    locks().get() != UNLOCKED
}

fn set_locks(to: Locks) {
    locks().set(to);
    if let Some(w) = worker() {
        if let Some(g) = unsafe { w.current.get().as_ref() } {
            g.locked_to.set(if to == UNLOCKED { std::ptr::null() } else { Arc::as_ptr(&w.shared) });
        }
    }
}

pub(crate) fn lock_to_thread() {
    let held = locks().get();
    if held.by_the_program == 0 {
        start_monitor(&mut lock());
        crate::gc::start_finalizer_thread();
    }
    let Some(by_the_program) = held.by_the_program.checked_add(1) else {
        crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::lit("LockOSThread nesting overflow")))
    };
    set_locks(Locks { by_the_program, ..held });
}

pub(crate) fn unlock_from_thread() {
    let held = locks().get();
    if held.by_the_program > 0 {
        set_locks(Locks { by_the_program: held.by_the_program - 1, ..held });
    }
}

pub(crate) fn locked_by_the_runtime<R>(f: impl FnOnce() -> R) -> R {
    set_locks(Locks { by_the_runtime: 1, ..locks().get() });
    let r = f();
    end_the_runtime_s_lock();
    r
}

pub(crate) fn end_the_runtime_s_lock() {
    set_locks(Locks { by_the_runtime: 0, ..locks().get() });
}

#[cfg(windows)]
pub(crate) fn lock_for_a_callback() {
    let held = locks().get();
    set_locks(Locks { by_the_runtime: held.by_the_runtime + 1, ..held });
}

#[cfg(windows)]
pub(crate) fn unlock_after_a_callback() {
    let held = locks().get();
    set_locks(Locks { by_the_runtime: held.by_the_runtime - 1, ..held });
}

fn worker() -> Option<&'static Worker> {
    let w = WORKER.with(|w| w.get());
    // SAFETY: a worker's record lives as long as its thread runs
    // goroutines.
    unsafe { w.as_ref() }
}

pub(crate) fn runs_a_goroutine() -> bool {
    !current().is_null() || OFF_WORKER.with(|o| !o.get().1.is_null())
}

/// The goroutine this thread is running, if it runs one.
fn current() -> *mut G {
    worker().map_or(std::ptr::null_mut(), |w| w.current.get())
}

#[cfg(unix)]
pub(crate) fn running_stack() -> Option<Stack> {
    unsafe { current().as_ref() }.and_then(|g| g.ctx.goroutine_stack())
}

#[cfg(target_os = "linux")]
pub(crate) fn stops_at(sp: usize) {
    if let Some(w) = unsafe { WORKER.get().as_ref() } {
        let sp = sp as *mut u8;
        let stack = running_stack().filter(|s| s.holds(sp));
        w.fault_stack.stops_at(stack.map_or(sp.wrapping_sub(crate::platform::BELOW_THE_STACK_POINTER), |s| s.open_where_it_stops(sp)));
    }
}

struct Workers(std::cell::UnsafeCell<*const Worker>);

unsafe impl Sync for Workers {}

static RUNNING: Workers = Workers(std::cell::UnsafeCell::new(std::ptr::null()));

fn worker_starts(w: &Worker) {
    crate::gc::lock();
    #[cfg(unix)]
    w.fault_stack.takes_signals();
    unsafe { w.next.set(RUNNING.0.get().replace(w)) };
    crate::gc::unlock();
}

fn worker_ends(w: &Worker) {
    crate::gc::lock();
    let mut at = RUNNING.0.get();
    unsafe {
        while !std::ptr::eq(*at, w) {
            at = (**at).next.as_ptr();
        }
        *at = w.next.get();
    }
    #[cfg(unix)]
    w.fault_stack.leaves_signals();
    crate::gc::unlock();
}

#[cfg(unix)]
fn readable_stack_pointer(sp: *mut u8, push: &mut dyn FnMut(*mut u8, *mut u8)) -> *mut u8 {
    let mut at = unsafe { *RUNNING.0.get() };
    while let Some(w) = unsafe { at.as_ref() } {
        let running = unsafe { w.current.get().as_ref().map_or(w.ctx.as_ref(), |g| Some(&*g.ctx)) }.expect("go2rust: a worker with no stack");
        let handling_a_signal = w.fault_stack.holds(sp);
        if handling_a_signal {
            push(sp, w.fault_stack.end());
            if let Some(stopped_at) = w.fault_stack.stopped_at() {
                return stopped_at;
            }
        }
        if handling_a_signal || running.goroutine_stack().is_some_and(|s| s.guard_holds(sp)) {
            return running.lowest_touched();
        }
        at = w.next.get();
    }
    sp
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
    crate::native::runtime::workers_at_once() as usize
}

pub fn goroutine_started() {
    LIVE.fetch_add(1, Ordering::SeqCst);
    WEIGHT.fetch_add(WAKER, Ordering::SeqCst);
}

pub fn goroutine_finished() {
    LIVE.fetch_sub(1, Ordering::SeqCst);
    WEIGHT.fetch_sub(WAKER, Ordering::SeqCst);
    let mut g = lock();
    recheck(&mut g);
}

/// `d` more timers armed, or fewer.
pub fn sleeping(d: i64) {
    WEIGHT.fetch_add((d as u64).wrapping_mul(WAKER), Ordering::SeqCst);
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
    if dead(WEIGHT.load(Ordering::SeqCst)) {
        if g.waiting.as_ref().is_none_or(|w| w.is_empty()) {
            // Every goroutine left waits on a channel, where no waiting
            // looks again.
            deadlock();
        }
        notify_all(g);
    }
}

pub(crate) fn main_exited() {
    MAIN_EXITED.store(true, Ordering::SeqCst);
    goroutine_finished();
}

/// Go's deadlock: every goroutine waits, and no timer will wake one.
fn deadlock() -> ! {
    if DEADLOCK_REPORTED.swap(true, Ordering::SeqCst) {
        loop {
            std::thread::park();
        }
    }
    let text: &[u8] = match (live(), MAIN_EXITED.load(Ordering::SeqCst)) {
        (0, _) => b"fatal error: no goroutines (main called runtime.Goexit) - deadlock!\n",
        (_, true) => b"fatal error: all goroutines are asleep - deadlock!\n",
        (_, false) => b"fatal error: all goroutines are asleep - deadlock!\n\ngoroutine 1 [chan receive]:\nmain.main()\n",
    };
    crate::print::flush_stdout();
    crate::print::write_fd(2, text);
    std::process::exit(2);
}

/// One more goroutine waits: if that is every goroutine, with none asleep
/// in a timer, it is Go's deadlock.
fn now_blocked() {
    if dead(WEIGHT.fetch_add(WAITER, Ordering::SeqCst) + WAITER) {
        deadlock();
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
    now_blocked();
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

/// Wakes the goroutine that has waited longest on the thing at `key`, of
/// those no wake-up has reached, to look again. The caller holds the
/// lock.
pub fn notify_one(g: &mut MutexGuard<'static, World>, key: usize) {
    let Some(ws) = g.waiting.as_mut().and_then(|w| w.get_mut(&key)) else { return };
    let w = loop {
        if ws.is_empty() {
            return;
        }
        let w = ws.remove(0);
        let pending = match &w {
            // SAFETY: a waiting goroutine, under the lock.
            Waiter::G(gp) => unsafe { !(**gp).woken },
            Waiter::Thread(p) => !p.woken.load(Ordering::SeqCst),
        };
        if pending {
            break w;
        }
    };
    if g.waiting.as_ref().and_then(|w| w.get(&key)).is_some_and(|ws| ws.is_empty()) {
        g.waiting.as_mut().unwrap().remove(&key);
    }
    wake(g, w);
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

// ---- Parking on a channel.
//
// A goroutine that waits on a channel puts itself in the channel's queue
// under the channel's lock, and parks: it switches to its worker, which
// releases the lock once the goroutine is off its stack, so the goroutine
// that takes it off the queue, under the lock, finds it parked. That one
// wakes it with unpark, as gc's gopark and goready do.

/// The locks of the channels a goroutine parks on, held until it is off
/// its stack, and released when dropped.
#[allow(dead_code)]
pub enum Guards {
    None,
    One(MutexGuard<'static, ()>),
    Many(Vec<MutexGuard<'static, ()>>),
}

/// A goroutine parked on a channel, or a thread that is not a
/// goroutine's.
pub enum Parked {
    G(*mut G),
    Thread(Arc<ThreadPark>),
}

/// A thread parked on a channel: whether it has been woken, and where it
/// waits for that.
pub struct ThreadPark {
    woken: Mutex<bool>,
    wake: Condvar,
}

this_thread! {
    static THREAD_PARK: Arc<ThreadPark> = Arc::new(ThreadPark { woken: Mutex::new(false), wake: Condvar::new() });
}

/// What parks when this goroutine or thread does, to be woken by unpark.
/// Taken before it queues itself, under the channel's lock.
pub(crate) fn parker() -> Parked {
    let gp = current();
    if gp.is_null() {
        let p = THREAD_PARK.with(|p| p.clone());
        *p.woken.lock().unwrap_or_else(|e| e.into_inner()) = false;
        Parked::Thread(p)
    } else {
        Parked::G(gp)
    }
}

impl Parked {
    pub(crate) fn clone_ref(&self) -> Parked {
        match self {
            Parked::G(gp) => Parked::G(*gp),
            Parked::Thread(p) => Parked::Thread(p.clone()),
        }
    }
}

// SAFETY: a parked goroutine is touched only by the goroutine that takes
// it off its channel's queue.
unsafe impl Send for Parked {}

/// Parks the running goroutine, queued on channels whose locks `guards`
/// hold, until unpark: the locks are released once it is off its stack.
pub(crate) fn park(guards: Guards) {
    now_blocked();
    if current().is_null() {
        let p = THREAD_PARK.with(|p| p.clone());
        drop(guards);
        let mut woken = p.woken.lock().unwrap_or_else(|e| e.into_inner());
        while !*woken {
            woken = p.wake.wait(woken).unwrap_or_else(|e| e.into_inner());
        }
    } else {
        switch_to_worker(Then::Unlock(guards));
    }
}

pub(crate) fn park_idle(guards: Guards) {
    let gp = current();
    let Some(b) = local().bubble.get().filter(|_| !gp.is_null()) else { return park(guards) };
    unsafe { (*gp).idle.set(Some(b)) };
    b.blocking();
    sleeping(1);
    now_blocked();
    switch_to_worker(Then::Idle(guards, b));
}

pub(crate) fn may_wake(p: &Parked) -> bool {
    match p {
        Parked::G(gp) => unsafe { (**gp).idle.get() }.is_none_or(|b| b.id == crate::bubble::current_id()),
        Parked::Thread(_) => true,
    }
}

/// Wakes a goroutine parked on a channel, which the caller took off the
/// channel's queue: woken by the running goroutine, it runs next on the
/// same worker, as gc's ready runs it next.
pub(crate) fn unpark(p: Parked) {
    WEIGHT.fetch_sub(WAITER, Ordering::SeqCst);
    match p {
        Parked::Thread(t) => {
            *t.woken.lock().unwrap_or_else(|e| e.into_inner()) = true;
            t.wake.notify_one();
        }
        Parked::G(gp) => {
            if let Some(b) = unsafe { (*gp).idle.take() } {
                b.woken();
            }
            let gp = run_next(gp);
            if !gp.is_null() {
                ready(&mut lock(), gp);
            }
            if !WATCHING.load(Ordering::Relaxed) {
                ring_monitor(&mut lock());
            }
        }
    }
}

fn wake(g: &mut MutexGuard<'static, World>, w: Waiter) {
    match w {
        Waiter::Thread(p) => {
            if !p.woken.swap(true, Ordering::SeqCst) {
                WEIGHT.fetch_sub(WAITER, Ordering::SeqCst);
                p.wake.notify_one();
            }
        }
        Waiter::G(gp) => {
            // SAFETY: a waiting goroutine, under the lock.
            let woken = unsafe { &mut (*gp).woken };
            if !*woken {
                *woken = true;
                WEIGHT.fetch_sub(WAITER, Ordering::SeqCst);
                ready_next(g, gp);
            }
        }
    }
}

/// Readies a goroutine woken by the running one, to run next on the same
/// worker; the goroutine that was to run next goes on the run queue.
/// Woken by a thread that is not a goroutine's, it goes on the run queue.
fn ready_next(g: &mut MutexGuard<'static, World>, gp: *mut G) {
    let gp = run_next(gp);
    if !gp.is_null() {
        ready(g, gp);
    }
    if !WATCHING.load(Ordering::Relaxed) {
        ring_monitor(g);
    }
}

fn run_next(gp: *mut G) -> *mut G {
    match worker() {
        Some(w) if !w.current.get().is_null() => w.shared.next.swap(gp, Ordering::SeqCst),
        _ => gp,
    }
}

/// Puts a goroutine on the run queue, and finds a worker for it: an idle
/// one, a new one up to GOMAXPROCS, or else the monitor watches.
fn ready(g: &mut MutexGuard<'static, World>, gp: *mut G) {
    g.push(gp);
    find_a_worker(g);
}

fn find_a_worker(g: &mut MutexGuard<'static, World>) {
    if SPINNING.load(Ordering::SeqCst) > 0 {
        // A spinning worker will take it.
    } else if g.idle > 0 {
        WORK.notify_one();
    } else if g.workers < maxprocs() {
        start_worker(g);
    } else if !WATCHING.load(Ordering::Relaxed) {
        ring_monitor(g);
    }
}

pub(crate) fn more_workers_may_run() {
    let mut g = lock();
    if !g.ready.is_empty() {
        find_a_worker(&mut g);
    }
}

fn ring_monitor(g: &mut MutexGuard<'static, World>) {
    start_monitor(g);
    WATCHING.store(true, Ordering::Relaxed);
    MONITOR.ring(g);
}

fn start_monitor(g: &mut MutexGuard<'static, World>) {
    if !std::mem::replace(&mut g.monitored, true) {
        crate::gc::spawn(1 << 20, monitor).detach();
    }
}

/// gc's sync_runtime_canSpin: whether a goroutine that waits for a
/// sync.Mutex should spin, its holder likely running on another worker:
/// a few times, on more than one CPU, with another worker running a
/// goroutine, and with no goroutine to run next here.
pub fn can_spin(iter: usize) -> bool {
    if iter >= 4 || crate::native::runtime::NumCPU() <= 1 {
        return false;
    }
    if running_workers() <= 1 {
        return false;
    }
    worker().is_none_or(|w| w.shared.next.load(Ordering::Relaxed).is_null())
}

fn running_workers() -> usize {
    WORKERS.load(Ordering::Relaxed).saturating_sub(IDLE.load(Ordering::Relaxed) + SPINNING.load(Ordering::Relaxed))
}

pub(crate) fn yield_a_turn_to_each_running_goroutine() {
    if running_workers() > maxprocs() {
        std::thread::sleep(SLICE);
    }
    yield_now();
}

pub(crate) fn collect_in_turns(collect: fn()) {
    let before = crate::gc::collecting();
    collect();
    if running_workers() > 1 {
        sleep(crate::gc::collecting() - before);
    } else {
        yield_now();
    }
}

/// gc's procyield(30), a spin's wait between looks.
pub fn do_spin() {
    for _ in 0..30 {
        std::hint::spin_loop();
    }
}

#[track_caller]
pub fn spawn(f: impl FnOnce() + Send + 'static) {
    let by = StartedBy::Statement(std::panic::Location::caller());
    goroutine_started();
    let bubble = crate::bubble::current();
    if let Some(b) = bubble {
        b.started();
    }
    let gp = new_g(None, move || {
        crate::panic::run_goroutine(f);
        if let Some(b) = crate::bubble::current() {
            b.finished();
        }
        goroutine_finished();
    });
    unsafe { (*gp).local.bubble.set(bubble) };
    let starter = local();
    let created = Created { by, in_goroutine: starter.id.get() };
    let mut g = lock();
    g.last_id += 1;
    unsafe {
        (*gp).local.created.set(Some(created));
        (*gp).local.labels.set(starter.labels.get());
        (*gp).local.id.set(g.last_id);
    }
    start_monitor(&mut g);
    ready(&mut g, gp);
}

/// A goroutine that runs `f` on `stack`, or a goroutine's stack from the
/// pool when it first runs, and then frees itself.
fn new_g(stack: Option<Stack>, f: impl FnOnce() + Send + 'static) -> *mut G {
    let run = move |_| {
        f();
        switch_to_worker(Then::Free);
    };
    let ctx = match stack {
        Some(stack) => Context::new(stack, run),
        None => Context::later(run),
    };
    Box::into_raw(Box::new(G { ctx, local: Local::new(), woken: false, idle: Cell::new(None), locked_to: Cell::new(std::ptr::null()) }))
}

/// Runs the program: `f` as the main goroutine, on main's stack, with
/// this thread as the first worker. Does not return: `f` ends the
/// program.
pub fn run_main(f: impl FnOnce() + Send + 'static) -> ! {
    let gp = new_g(Some(Stack::main()), f);
    {
        let mut g = lock();
        g.workers += 1;
        WORKERS.fetch_add(1, Ordering::Relaxed);
        g.push(gp);
    }
    run_worker(true);
    unreachable!()
}

/// Starts a worker thread. The caller holds the lock.
fn start_worker(g: &mut MutexGuard<'static, World>) {
    g.workers += 1;
    WORKERS.fetch_add(1, Ordering::Relaxed);
    g.starting += 1;
    if let Some(s) = g.spare.pop() {
        s.resumed.store(true, Ordering::Relaxed);
        s.wake.notify_one();
    } else if locks().get().by_the_program > 0 {
        g.wanted_of_the_monitor += 1;
        ring_monitor(g);
    } else {
        start_worker_thread();
    }
}

fn start_worker_thread() {
    crate::gc::spawn(1 << 20, || run_worker(false)).detach();
}

fn give_up_place(w: &Worker, g: &mut MutexGuard<'static, World>) {
    g.workers -= 1;
    WORKERS.fetch_sub(1, Ordering::Relaxed);
    let next = w.shared.next.swap(std::ptr::null_mut(), Ordering::SeqCst);
    if !next.is_null() {
        g.push_front(next);
    }
    if !g.ready.is_empty() {
        find_a_worker(g);
    }
}

fn wait_for_the_locked_goroutine(w: &Worker, gp: *mut G) -> *mut G {
    let mut g = lock();
    if g.ready.front() == Some(&gp) && w.shared.next.load(Ordering::SeqCst).is_null() {
        g.taken += 1;
        return g.pop().expect("go2rust: an empty run queue with a first goroutine");
    }
    give_up_place(w, &mut g);
    loop {
        let given = w.shared.given.swap(std::ptr::null_mut(), Ordering::Relaxed);
        if !given.is_null() {
            return given;
        }
        g = w.shared.wake.wait(g).unwrap_or_else(|e| e.into_inner());
    }
}

fn give_place_to(to: &Shared, gp: *mut G, w: &Worker) -> MutexGuard<'static, World> {
    let mut g = lock();
    to.given.store(gp, Ordering::Relaxed);
    to.wake.notify_one();
    g.spare.push(w.shared.clone());
    while !w.shared.resumed.swap(false, Ordering::Relaxed) {
        g = w.shared.wake.wait(g).unwrap_or_else(|e| e.into_inner());
    }
    g.starting -= 1;
    g
}

/// A worker's loop: take a goroutine off the run queue, run it until it
/// switches back, do what it asks. A worker beyond GOMAXPROCS stops when
/// it finds nothing to run; the first stays.
fn run_worker(first: bool) {
    #[cfg(windows)]
    crate::platform::watch_for_faults();
    let shared = Arc::new(Shared { switches: AtomicU64::new(0), next: std::sync::atomic::AtomicPtr::new(std::ptr::null_mut()), wake: Condvar::new(), given: AtomicPtr::new(std::ptr::null_mut()), resumed: AtomicBool::new(false) });
    let w = Box::new(Worker {
        ctx: Box::into_raw(Context::thread()),
        shared,
        current: Cell::new(std::ptr::null_mut()),
        then: Cell::new(Then::Nothing),
        #[cfg(unix)]
        fault_stack: crate::platform::FaultStack::of_this_thread(),
        next: Cell::new(std::ptr::null()),
    });
    WORKER.with(|p| p.set(&*w));
    #[cfg(unix)]
    crate::gc::correct_stack_pointers(readable_stack_pointer);
    worker_starts(&w);
    let mut g = lock();
    g.shared.push(w.shared.clone());
    if !first {
        g.starting -= 1;
    }
    // The scheduler's lock, when the worker holds it: a goroutine to run
    // next needs none.
    let mut held = Some(g);
    let mut was_looking_for_work = true;
    let mut ran = std::ptr::null_mut();
    let locks = locks();
    loop {
        let is_locked = locks.get() != UNLOCKED;
        let mut gp = if is_locked { wait_for_the_locked_goroutine(&w, ran) } else { w.shared.next.swap(std::ptr::null_mut(), Ordering::SeqCst) };
        if !gp.is_null() {
            drop(held.take());
        } else {
            let mut g = held.take().unwrap_or_else(lock);
            if let Some(p) = g.pop() {
                g.taken += 1;
                gp = p;
                if std::mem::take(&mut was_looking_for_work) && !g.ready.is_empty() {
                    find_a_worker(&mut g);
                }
                drop(g);
            } else {
                held = Some(g);
            }
        }
        if gp.is_null() {
            let mut g = held.take().expect("go2rust: an idle worker without the lock");
            if !first && g.workers > maxprocs() {
                g.workers -= 1;
                WORKERS.fetch_sub(1, Ordering::Relaxed);
                g.shared.retain(|p| !Arc::ptr_eq(p, &w.shared));
                break;
            }
            // Spin a little before sleeping: the goroutine that just
            // switched back has often woken one that comes within
            // microseconds, as in a ping-pong over a channel, and waking
            // a sleeping thread takes longer than the handoff.
            was_looking_for_work = true;
            SPINNING.fetch_add(1, Ordering::SeqCst);
            drop(g);
            let until = Instant::now() + SPIN;
            while READY.load(Ordering::Relaxed) == 0 && Instant::now() < until {
                std::hint::spin_loop();
            }
            g = lock();
            SPINNING.fetch_sub(1, Ordering::SeqCst);
            if !g.ready.is_empty() {
                held = Some(g);
                continue;
            }
            g.idle += 1;
            IDLE.fetch_add(1, Ordering::Relaxed);
            g = WORK.wait(g).unwrap_or_else(|e| e.into_inner());
            g.idle -= 1;
            IDLE.fetch_sub(1, Ordering::Relaxed);
            held = Some(g);
            continue;
        }
        let locked_to = unsafe { (*gp).locked_to.get() };
        if !is_locked && !locked_to.is_null() {
            held = Some(give_place_to(unsafe { &*locked_to }, gp, &w));
            continue;
        }
        w.shared.switches.fetch_add(1, Ordering::Relaxed);
        w.current.set(gp);
        // SAFETY: the goroutine came off the run queue, so it is
        // suspended and no other worker has it.
        unsafe { switch_to(w.ctx, &mut *(*gp).ctx, 0) };
        // The goroutine that switched back: this one, or the other side
        // of a coroutine it handed the worker to.
        let gp = w.current.replace(std::ptr::null_mut());
        ran = gp;
        match w.then.take() {
            Then::Release(guard) => drop(guard),
            Then::Unlock(guards) => drop(guards),
            Then::Idle(guards, b) => {
                drop(guards);
                b.left();
                sleeping(-1);
            }
            Then::Requeue => {
                let mut g = lock();
                g.push(gp);
            }
            // SAFETY: the goroutine has left its stack for good.
            Then::Free => {
                drop(unsafe { Box::from_raw(gp) });
                if locks.get() != UNLOCKED {
                    let mut g = lock();
                    give_up_place(&w, &mut g);
                    while first {
                        g = w.shared.wake.wait(g).unwrap_or_else(|e| e.into_inner());
                    }
                    g.shared.retain(|p| !Arc::ptr_eq(p, &w.shared));
                    break;
                }
            }
            Then::Nothing => unreachable!("go2rust: a goroutine switched back with nothing to do"),
        }
    }
    worker_ends(&w);
    WORKER.with(|p| p.set(std::ptr::null()));
    // SAFETY: the thread runs on its own context, which nothing else
    // refers to now.
    drop(unsafe { Box::from_raw(w.ctx) });
}

/// The monitor: starts a worker when every worker has been running one
/// goroutine for 10 ms (gc's time slice, after which it would preempt
/// the goroutine) with others ready to run, and wakes the goroutines
/// whose sleep is over. Time in collections, which stop every thread,
/// does not count, and neither does a worker still starting.
fn monitor() {
    let tick = Duration::from_millis(1);
    let mut g = lock();
    // Since when, with collections having taken how long, and at what
    // progress, every worker has been held.
    let mut held: Option<(Instant, Duration, Progress)> = None;
    // Each worker's switches when the monitor last looked, by its record.
    let mut last: HashMap<usize, u64> = HashMap::new();
    let mut stale: Vec<*mut G> = Vec::new();
    loop {
        for _ in 0..std::mem::take(&mut g.wanted_of_the_monitor) {
            start_worker_thread();
        }
        let now = Instant::now();
        if crate::native::sync::pool_cleanup_due() {
            drop(g);
            crate::native::sync::clean_pools();
            g = lock();
        }
        let clock = crate::native::nanotime();
        if crate::native::runtime::processors_may_have_changed(clock) {
            drop(g);
            crate::native::runtime::look_at_the_processors();
            g = lock();
            continue;
        }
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
            Some((since, collected, p)) if stalled && p == Progress::of(&g) => {
                let ran = (now - since).saturating_sub(crate::gc::collecting() - collected);
                if ran >= SLICE && crate::native::runtime_debug::may_start_a_thread() {
                    start_worker(&mut g);
                    None
                } else {
                    Some((since, collected, p))
                }
            }
            _ if stalled => Some((now, crate::gc::collecting(), Progress::of(&g))),
            _ => None,
        };
        // While a worker runs a goroutine, the monitor looks every
        // millisecond.
        let busy = g.workers > g.idle;
        WATCHING.store(busy, Ordering::Relaxed);
        let next_sleeper = g.timers.peek().map(|Reverse((when, _, _))| Duration::from_nanos(when.saturating_sub(clock).max(0) as u64));
        let wait = match (busy, next_sleeper) {
            (true, Some(d)) => Some(d.min(tick)),
            (true, None) => Some(tick),
            (false, d) => d,
        };
        g = MONITOR.wait(&WORLD, g, wait);
    }
}

/// What the monitor measures the workers' progress by: goroutines taken
/// off the run queue and each worker's switches.
#[derive(PartialEq)]
struct Progress {
    taken: u64,
    switches: Vec<u64>,
}

impl Progress {
    fn of(g: &World) -> Progress {
        Progress { taken: g.taken, switches: g.shared.iter().map(|p| p.switches.load(Ordering::Relaxed)).collect() }
    }
}

/// Has the monitor fire the timer with `key` and generation `gen`
/// (non-zero) at `when` on the runtime's clock.
pub(crate) fn add_timer(when: i64, key: usize, gen: u64) {
    let mut g = lock();
    g.timers.push(Reverse((when, key, gen)));
    ring_monitor(&mut g);
}

pub(crate) fn wake_at(g: &mut MutexGuard<'static, World>, until: i64, key: usize) {
    g.timers.push(Reverse((until, key, 0)));
    ring_monitor(g);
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
        wake_at(&mut g, until, key);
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
    pub(crate) defers: Cell<*const crate::panic::Defers>,
    pub(crate) ends_at: Cell<*const crate::landing::Landing>,
    pub(crate) signal: Cell<Option<crate::panic::Signal>>,
    pub(crate) panics_on_fault: Cell<bool>,
    pub(crate) looks_up_positions: Cell<bool>,
    pub(crate) pending: Cell<Option<usize>>,
    pub(crate) armed: Cell<Option<(usize, crate::panic::Callee)>>,
    pub(crate) id: Cell<u64>,
    pub(crate) created: Cell<Option<crate::lines::Created>>,
    /// runtime/pprof's labels.
    pub(crate) labels: Cell<crate::mem::UPtr>,
    /// crypto/internal/fips140's service indicator.
    pub(crate) fips_indicator: Cell<u8>,
    pub(crate) fips_bypass: Cell<bool>,
    pub(crate) bubble: Cell<Option<&'static Bubble>>,
}

impl Local {
    pub(crate) const fn new() -> Local {
        Local {
            panics: std::cell::RefCell::new(Vec::new()),
            defers: Cell::new(std::ptr::null()),
            ends_at: Cell::new(std::ptr::null()),
            signal: Cell::new(None),
            panics_on_fault: Cell::new(false),
            looks_up_positions: Cell::new(false),
            pending: Cell::new(None),
            armed: Cell::new(None),
            id: Cell::new(0),
            created: Cell::new(None),
            labels: Cell::new(crate::mem::UPtr { p: std::ptr::null_mut() }),
            fips_indicator: Cell::new(0),
            fips_bypass: Cell::new(false),
            bubble: Cell::new(None),
        }
    }
}

this_thread! {
    /// The state of a thread that runs Go code outside any goroutine: a
    /// timer's, iter.Pull's.
    static THREAD_LOCAL: Local = const { Local::new() };
}

/// The running goroutine's own state.
#[inline(never)]
pub fn local() -> &'static Local {
    let w = WORKER.get_from_a_function_never_inlined();
    if let Some(g) = unsafe { w.as_ref().and_then(|w| w.current.get().as_ref()) } {
        return &g.local;
    }
    local_off_worker()
}

#[cold]
fn local_off_worker() -> &'static Local {
    // A coroutine that a thread outside the workers switched to.
    let gp = OFF_WORKER.with(|o| o.get().1);
    if !gp.is_null() {
        // SAFETY: the running goroutine lives while its code runs, and
        // only its code uses its state.
        return unsafe { &(*gp).local };
    }
    // SAFETY: the reference is used by the thread's code, which runs on
    // the thread while it lives.
    THREAD_LOCAL.with(|l| unsafe { &*(l as *const Local) })
}

/// Goroutines that have not returned, main's and coroutines' included.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}

// ---- Coroutines.

/// A coroutine, gc's runtime.coro: of the two sides that share it, the
/// one not running is blocked on it, and coroswitch hands the running
/// side's worker to the other. The coroutine's own goroutine runs a
/// function, and when that returns, hands back for good. The two sides
/// count as one goroutine in Go's deadlock check: one of them always
/// waits for the other.
pub struct Coro {
    /// The side blocked on the coroutine: the context it runs on, and
    /// its goroutine, which is null for a thread's own context (Go code
    /// outside any goroutine, such as a finalizer's).
    ctx: AtomicPtr<Context>,
    gp: AtomicPtr<G>,
    /// The coroutine's own goroutine, until whichever side its function's
    /// return hands back to frees it.
    own: AtomicPtr<G>,
    exited: AtomicBool,
    created_locked: Option<(usize, Locks)>,
}

fn thread_and_locks() -> Option<(usize, Locks)> {
    let l = locks();
    (l.get() != UNLOCKED).then(|| (l as *const Cell<Locks> as usize, l.get()))
}

fn check_locks_match(c: &Coro) {
    let got = thread_and_locks();
    if got == c.created_locked {
        return;
    }
    let (thread, got) = got.unwrap_or((locks() as *const Cell<Locks> as usize, UNLOCKED));
    let (wanted_thread, want) = c.created_locked.unwrap_or((0, UNLOCKED));
    crate::panic::start_crash();
    crate::print::flush_stdout();
    let text = format!(
        "coro: got thread {thread:#x}, want {wanted_thread:#x}\ncoro: got lock internal {}, want {}\ncoro: got lock external {}, want {}\nfatal error: coro: OS thread locking must match locking at coroutine creation\n",
        got.by_the_runtime, want.by_the_runtime, got.by_the_program, want.by_the_program,
    );
    crate::print::write_fd(2, text.as_bytes());
    std::process::exit(2);
}

this_thread! {
    /// On a thread outside the workers, the coroutine context it runs,
    /// and the coroutine's goroutine: null when it runs its own context.
    static OFF_WORKER: Cell<(*mut Context, *mut G)> = const { Cell::new((std::ptr::null_mut(), std::ptr::null_mut())) };
    /// That thread's own context, made when it first switches to a
    /// coroutine.
    static OWN: std::cell::RefCell<Option<Box<Context>>> = const { std::cell::RefCell::new(None) };
}

/// gc's newcoro: a coroutine that will run `f` with itself once some
/// goroutine first switches to it. It is collected with the last
/// reference to it.
fn coroutine_starts_(sequence: impl FnOnce()) {
    sequence()
}

pub fn new_coro(f: impl FnOnce(&'static Coro) + Send + 'static) -> &'static Coro {
    let created = Created { by: StartedBy::Pull, in_goroutine: local().id.get() };
    new_coro_created(Some(created), f)
}

#[cfg(windows)]
static OTHER_THREADS_MAY_CALL_BACK: std::sync::OnceLock<()> = std::sync::OnceLock::new();

#[cfg(windows)]
pub(crate) fn let_other_threads_call_back() {
    let _ = OTHER_THREADS_MAY_CALL_BACK.set(());
}

#[cfg(windows)]
pub(crate) fn run_on_a_thread_of_the_system(f: impl FnOnce() + Send + 'static) {
    static CALLS_BACK_AT_ANY_TIME: std::sync::Once = std::sync::Once::new();
    CALLS_BACK_AT_ANY_TIME.call_once(|| {
        WEIGHT.fetch_add(WAKER, Ordering::SeqCst);
    });
    OTHER_THREADS_MAY_CALL_BACK.wait();
    lock_for_a_callback();
    coroswitch(new_coro_created(None, |_| f()));
    unlock_after_a_callback();
}

fn new_coro_created(created: Option<Created>, f: impl FnOnce(&'static Coro) + Send + 'static) -> &'static Coro {
    let c: &'static Coro = Box::leak(Box::new(Coro { ctx: AtomicPtr::new(std::ptr::null_mut()), gp: AtomicPtr::new(std::ptr::null_mut()), own: AtomicPtr::new(std::ptr::null_mut()), exited: AtomicBool::new(false), created_locked: thread_and_locks() }));
    let bubble = crate::bubble::current();
    if let Some(b) = bubble {
        b.coroutines(1);
    }
    let ctx = Context::later(move |_| {
        // As gc's corostart: Goexit too ends the coroutine.
        crate::panic::run_goroutine(|| coroutine_starts_(|| f(c)));
        if let Some(b) = crate::bubble::current() {
            b.coroutines(-1);
        }
        check_locks_match(c);
        c.exited.store(true, Ordering::Release);
        LIVE.fetch_sub(1, Ordering::SeqCst);
        let own = c.own.load(Ordering::Acquire);
        // SAFETY: the coroutine's own goroutine is running here; whichever
        // side it hands back to frees it, once this switch leaves its
        // stack for good.
        unsafe { hand_over(c, &mut *(*own).ctx) };
        unreachable!("go2rust: an exited coroutine resumed")
    });
    let gp = Box::into_raw(Box::new(G { ctx, local: Local::new(), woken: false, idle: Cell::new(None), locked_to: Cell::new(std::ptr::null()) }));
    let starter = local();
    let mut g = lock();
    g.last_id += 1;
    unsafe {
        (*gp).local.bubble.set(bubble);
        (*gp).local.labels.set(starter.labels.get());
        (*gp).local.created.set(created);
        (*gp).local.id.set(g.last_id);
    }
    drop(g);
    LIVE.fetch_add(1, Ordering::SeqCst);
    c.own.store(gp, Ordering::Release);
    c.gp.store(gp, Ordering::Release);
    // SAFETY: the goroutine was just made.
    c.ctx.store(unsafe { &mut *(*gp).ctx }, Ordering::Release);
    c
}

/// gc's coroswitch: switches to the side blocked on `c` and blocks this
/// one on it, until the other side switches back or its function
/// returns.
pub fn coroswitch(c: &Coro) {
    check_locks_match(c);
    if c.exited.load(Ordering::Acquire) {
        crate::panic::start_crash();
        crate::print::flush_stdout();
        crate::print::write_fd(2, b"fatal error: coroswitch on exited coro\n");
        std::process::exit(2);
    }
    let from = match worker().filter(|w| !w.current.get().is_null()) {
        // SAFETY: the goroutine running on this worker.
        Some(w) => unsafe { &mut *(*w.current.get()).ctx as *mut Context },
        None => match OFF_WORKER.with(|o| o.get().0) {
            p if !p.is_null() => p,
            _ => OWN.with(|o| &mut **o.borrow_mut().get_or_insert_with(Context::thread) as *mut Context),
        },
    };
    // SAFETY: `from` is the context this thread runs.
    unsafe { hand_over(c, from) };
    // Back: the other side switched here, by coroswitch or by its
    // function's return, after which nothing runs on its stack.
    if c.exited.load(Ordering::Acquire) {
        let own = c.own.swap(std::ptr::null_mut(), Ordering::AcqRel);
        if !own.is_null() {
            // SAFETY: the coroutine's goroutine has left its stack for good.
            drop(unsafe { Box::from_raw(own) });
        }
    }
}

/// Switches from `from`, the context this thread runs, to the side
/// blocked on `c`, blocking `from`'s side on it. A coroutine whose
/// blocked side is a thread's own context runs on that thread, outside
/// the workers, until it hands back.
///
/// # Safety
///
/// `from` is the context this thread runs.
unsafe fn hand_over(c: &Coro, from: *mut Context) {
    let w = worker().filter(|w| !w.current.get().is_null());
    let from_gp = match w {
        Some(w) => w.current.get(),
        None => OFF_WORKER.with(|o| o.get().1),
    };
    let to = c.ctx.swap(from, Ordering::AcqRel);
    let to_gp = c.gp.swap(from_gp, Ordering::AcqRel);
    match w {
        // The worker runs the other side now. A switch between the two is
        // not a switch the monitor counts: the worker stays held, as gc's
        // time slice stays with the pair.
        Some(w) => {
            assert!(!to_gp.is_null(), "go2rust: a coroutine switched to another thread's own stack");
            unsafe { (*to_gp).locked_to.set((*from_gp).locked_to.replace(std::ptr::null())) };
            w.current.set(to_gp);
        }
        None => OFF_WORKER.with(|o| o.set(if to_gp.is_null() { (std::ptr::null_mut(), std::ptr::null_mut()) } else { (to, to_gp) })),
    }
    switch_to(from, to, 0);
}
