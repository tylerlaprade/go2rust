//! The sync package, by hand: Go's own sync reads runtime internals.
//!
//! Every type has the fields of Go's, which fmt and reflect show, and
//! keeps its state in them, so a zero value is ready to use. Waiting goes through the scheduler's lock,
//! so a program that blocks for good reports Go's deadlock.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicUsize, Ordering::SeqCst};

use super::internal_sync::{self, HashTrieMap};
use super::sync_atomic as atomic;
use crate::func::Func;
use crate::go::GoType;
use crate::iface::{Iface, Receiver};
use crate::mem::{Ptr, UPtr, Zero};
use crate::place::Place;
use crate::string::GoString;
use crate::Uintptr;

fn fatal(msg: &str) -> ! {
    super::fatal(&GoString::from_str(msg))
}

use crate::sema::{self, wait_until_idle};

/// The address a goroutine waits on for a change to `p`'s value.
fn key<T>(p: &Ptr<T>) -> usize {
    p.raw() as usize
}

// ---- The runtime semaphores the translated internal/poll sleeps on.

pub(crate) fn semacquire(sema: &Ptr<u32>) {
    sema::acquire(unsafe { AtomicU32::from_ptr(sema.raw()) }, false)
}

pub(crate) fn semrelease(sema: &Ptr<u32>) {
    sema::release(unsafe { AtomicU32::from_ptr(sema.raw()) }, false)
}

/// Embedded to make `go vet` complain about copies.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct noCopy {}

crate::go_metadata!(struct noCopy ("sync.noCopy", "sync", 0, comparable) {}
    pointer Lock() -> () = "Lock()";
    pointer Unlock() -> () = "Unlock()";
);

impl noCopy {
    pub fn Lock(_: Ptr<noCopy>) {}
    pub fn Unlock(_: Ptr<noCopy>) {}
}

// ---- Locker.

/// sync.Locker.
#[repr(transparent)]
pub struct Locker(pub crate::iface::NonEmpty);
crate::go_interface!(Locker: NonEmpty);

impl GoType for Locker {
    fn go_type() -> &'static crate::iface::Type {
        crate::go::describe_interface::<Self>("sync.Locker", "sync", &["Lock()", "Unlock()"], || {
            vec![<crate::func::Func<dyn Fn() + Send + Sync> as GoType>::go_type, <crate::func::Func<dyn Fn() + Send + Sync> as GoType>::go_type]
        })
    }
}

impl Locker {
    pub fn Lock(i: &crate::iface::NonEmpty) {
        let f = i.method::<fn(Receiver)>(0);
        f(i.receiver())
    }
    pub fn Unlock(i: &crate::iface::NonEmpty) {
        let f = i.method::<fn(Receiver)>(1);
        f(i.receiver())
    }
}

// ---- Mutex: gc's algorithm (internal/sync/mutex.go). A goroutine that
// finds it locked spins for a while if the holder is likely running,
// then waits on the mutex's semaphore. Unlock wakes one waiter, and no
// other while that one, or a spinning goroutine, is about to try again
// (the woken bit). A waiter that has waited more than a millisecond
// puts the mutex in starvation mode, in which Unlock hands it straight
// to the longest waiter, so that goroutines that take it again and
// again cannot keep it from the others.

/// gc's sync.Mutex: internal/sync's, whose state is the bits below, and
/// whose semaphore the waiters sleep on.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Mutex {
    pub _blank0: noCopy,
    pub mu: internal_sync::Mutex,
}

crate::go_metadata!(struct Mutex ("sync.Mutex", "sync", std::mem::size_of::<Self>(), comparable) {
    [blank _blank0: noCopy],
    private mu: internal_sync::Mutex,
}
    runtime
);

const LOCKED: i32 = 1;
const WOKEN: i32 = 2;
const STARVING: i32 = 4;
/// The waiters are counted in the bits from here up.
const WAITER_SHIFT: u32 = 3;
const STARVATION_NS: i64 = 1_000_000;

fn atomic_word<T, A>(word: Ptr<T>, from: unsafe fn(*mut T) -> &'static A) -> &'static A {
    unsafe { from(word.raw()) }
}

fn mutex_state(m: &Ptr<Mutex>) -> &'static AtomicI32 {
    atomic_word(crate::addr!(m.mu.state), AtomicI32::from_ptr)
}

fn mutex_sema(m: &Ptr<Mutex>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(m.mu.sema), AtomicU32::from_ptr)
}

impl Mutex {
    pub fn Lock(m: Ptr<Mutex>) {
        if mutex_state(&m).compare_exchange(0, LOCKED, SeqCst, SeqCst).is_ok() {
            return;
        }
        Mutex::lock_slow(&m)
    }

    fn lock_slow(m: &Ptr<Mutex>) {
        let s = mutex_state(m);
        let mut wait_start = 0i64;
        let mut starving = false;
        let mut awoke = false;
        let mut iter = 0;
        let mut old = s.load(SeqCst);
        loop {
            // Locked, not starving, and the holder likely running: spin,
            // having told Unlock not to wake a waiter meanwhile.
            if old & (LOCKED | STARVING) == LOCKED && crate::sched::can_spin(iter) {
                if !awoke && old & WOKEN == 0 && old >> WAITER_SHIFT != 0 && s.compare_exchange(old, old | WOKEN, SeqCst, SeqCst).is_ok() {
                    awoke = true;
                }
                crate::sched::do_spin();
                iter += 1;
                old = s.load(SeqCst);
                continue;
            }
            let mut new = old;
            // A starving mutex is handed to the waiters: no new goroutine
            // takes it.
            if old & STARVING == 0 {
                new |= LOCKED;
            }
            if old & (LOCKED | STARVING) != 0 {
                new += 1 << WAITER_SHIFT;
            }
            if starving && old & LOCKED != 0 {
                new |= STARVING;
            }
            if awoke {
                if new & WOKEN == 0 {
                    fatal("sync: inconsistent mutex state")
                }
                new &= !WOKEN;
            }
            if s.compare_exchange(old, new, SeqCst, SeqCst).is_err() {
                old = s.load(SeqCst);
                continue;
            }
            if old & (LOCKED | STARVING) == 0 {
                return;
            }
            // A waiter that waited before queues first.
            let lifo = wait_start != 0;
            if wait_start == 0 {
                wait_start = crate::native::nanotime();
            }
            sema::acquire(mutex_sema(m), lifo);
            starving = starving || crate::native::nanotime() - wait_start > STARVATION_NS;
            old = s.load(SeqCst);
            if old & STARVING != 0 {
                // Handed the mutex: take it, and leave starvation mode if
                // this waiter did not starve or is the last.
                if old & (LOCKED | WOKEN) != 0 || old >> WAITER_SHIFT == 0 {
                    fatal("sync: inconsistent mutex state")
                }
                let mut delta = LOCKED - (1 << WAITER_SHIFT);
                if !starving || old >> WAITER_SHIFT == 1 {
                    delta -= STARVING;
                }
                s.fetch_add(delta, SeqCst);
                return;
            }
            awoke = true;
            iter = 0;
        }
    }

    pub fn TryLock(m: Ptr<Mutex>) -> bool {
        let s = mutex_state(&m);
        let old = s.load(SeqCst);
        old & (LOCKED | STARVING) == 0 && s.compare_exchange(old, old | LOCKED, SeqCst, SeqCst).is_ok()
    }

    pub fn Unlock(m: Ptr<Mutex>) {
        let new = mutex_state(&m).fetch_sub(LOCKED, SeqCst) - LOCKED;
        if new != 0 {
            Mutex::unlock_slow(&m, new)
        }
    }

    fn unlock_slow(m: &Ptr<Mutex>, new: i32) {
        if (new + LOCKED) & LOCKED == 0 {
            fatal("sync: unlock of unlocked mutex")
        }
        if new & STARVING != 0 {
            // Handed to the longest waiter, which runs next.
            sema::release(mutex_sema(m), true);
            return;
        }
        let s = mutex_state(m);
        let mut old = new;
        loop {
            // No waiter, or one woken, or the mutex taken again: nobody
            // to wake.
            if old >> WAITER_SHIFT == 0 || old & (LOCKED | WOKEN | STARVING) != 0 {
                return;
            }
            if s.compare_exchange(old, (old - (1 << WAITER_SHIFT)) | WOKEN, SeqCst, SeqCst).is_ok() {
                sema::release(mutex_sema(m), false);
                return;
            }
            old = s.load(SeqCst);
        }
    }
}

// ---- RWMutex: gc's algorithm (sync/rwmutex.go). Readers count
// themselves in one word, and a writer, holding a Mutex against other
// writers, subtracts a large number from it to turn readers away, then
// waits for the readers already in to leave. Its Unlock lets in the
// readers that came meanwhile, before the next writer.

/// gc's sync.RWMutex.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RWMutex {
    /// Held while a writer is in or waits.
    pub w: Mutex,
    /// Where a writer waits for the readers in to leave.
    pub writerSem: u32,
    /// Where readers wait for a writer to leave.
    pub readerSem: u32,
    /// Readers in or waiting; MAX_READERS less while a writer is in or
    /// waits for the readers in.
    pub readerCount: atomic::Int32,
    /// Readers still in that the waiting writer waits for.
    pub readerWait: atomic::Int32,
}

crate::go_metadata!(struct RWMutex ("sync.RWMutex", "sync", std::mem::size_of::<Self>(), comparable) {
    private w: Mutex,
    private writerSem: u32,
    private readerSem: u32,
    private readerCount: atomic::Int32,
    private readerWait: atomic::Int32,
}
    runtime
);

const MAX_READERS: i32 = 1 << 30;

fn reader_count(m: &Ptr<RWMutex>) -> &'static AtomicI32 {
    atomic_word(crate::addr!(m.readerCount.v), AtomicI32::from_ptr)
}

fn reader_wait(m: &Ptr<RWMutex>) -> &'static AtomicI32 {
    atomic_word(crate::addr!(m.readerWait.v), AtomicI32::from_ptr)
}

fn writer_sem(m: &Ptr<RWMutex>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(m.writerSem), AtomicU32::from_ptr)
}

fn reader_sem(m: &Ptr<RWMutex>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(m.readerSem), AtomicU32::from_ptr)
}

/// Whether a goroutine waits in RLock: syscall's hasWaitingReaders, a
/// linkname of sync's.
pub(crate) fn has_waiting_readers(m: &Ptr<RWMutex>) -> bool {
    let r = reader_count(m).load(SeqCst);
    r < 0 && r + MAX_READERS > 0
}

impl RWMutex {
    pub fn RLock(m: Ptr<RWMutex>) {
        if reader_count(&m).fetch_add(1, SeqCst) + 1 < 0 {
            // A writer is in or waits: wait for its Unlock.
            sema::acquire(reader_sem(&m), false);
        }
    }

    pub fn TryRLock(m: Ptr<RWMutex>) -> bool {
        let c = reader_count(&m);
        let mut v = c.load(SeqCst);
        loop {
            if v < 0 {
                return false;
            }
            match c.compare_exchange(v, v + 1, SeqCst, SeqCst) {
                Ok(_) => return true,
                Err(now) => v = now,
            }
        }
    }

    pub fn RUnlock(m: Ptr<RWMutex>) {
        let r = reader_count(&m).fetch_sub(1, SeqCst) - 1;
        if r < 0 {
            if r + 1 == 0 || r + 1 == -MAX_READERS {
                fatal("sync: RUnlock of unlocked RWMutex")
            }
            // A writer waits: the last reader it waits for lets it in.
            if reader_wait(&m).fetch_sub(1, SeqCst) - 1 == 0 {
                sema::release(writer_sem(&m), false);
            }
        }
    }

    pub fn Lock(m: Ptr<RWMutex>) {
        Mutex::Lock(crate::addr!(m.w));
        // Turn new readers away, and wait for those in.
        let r = reader_count(&m).fetch_sub(MAX_READERS, SeqCst);
        if r != 0 && reader_wait(&m).fetch_add(r, SeqCst) + r != 0 {
            sema::acquire(writer_sem(&m), false);
        }
    }

    pub fn TryLock(m: Ptr<RWMutex>) -> bool {
        if !Mutex::TryLock(crate::addr!(m.w)) {
            return false;
        }
        if reader_count(&m).compare_exchange(0, -MAX_READERS, SeqCst, SeqCst).is_err() {
            Mutex::Unlock(crate::addr!(m.w));
            return false;
        }
        true
    }

    pub fn Unlock(m: Ptr<RWMutex>) {
        let r = reader_count(&m).fetch_add(MAX_READERS, SeqCst) + MAX_READERS;
        if r >= MAX_READERS {
            fatal("sync: Unlock of unlocked RWMutex")
        }
        // Let in the readers that came while the writer was in.
        for _ in 0..r {
            sema::release(reader_sem(&m), false);
        }
        Mutex::Unlock(crate::addr!(m.w));
    }

    /// A Locker whose Lock and Unlock are RLock and RUnlock.
    pub fn RLocker(m: Ptr<RWMutex>) -> Locker {
        Iface::new(m.cast::<rlocker>()).to::<Locker>()
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct rlocker {
    pub w: Mutex,
    pub writerSem: u32,
    pub readerSem: u32,
    pub readerCount: atomic::Int32,
    pub readerWait: atomic::Int32,
}

crate::go_metadata!(struct rlocker ("sync.rlocker", "sync", std::mem::size_of::<Self>(), comparable) {
    private w: Mutex,
    private writerSem: u32,
    private readerSem: u32,
    private readerCount: atomic::Int32,
    private readerWait: atomic::Int32,
}
    runtime
);

impl rlocker {
    pub fn Lock(r: Ptr<rlocker>) {
        RWMutex::RLock(r.cast())
    }
    pub fn Unlock(r: Ptr<rlocker>) {
        RWMutex::RUnlock(r.cast())
    }
}
// ---- WaitGroup: gc's algorithm (sync/waitgroup.go). The counter is the
// high half of a word whose low half counts the waiters, so the Add that
// brings the counter to 0 knows how many to wake.

#[derive(Clone, Copy)]
#[repr(C)]
pub struct WaitGroup {
    pub noCopy: noCopy,
    pub state: atomic::Uint64,
    pub sema: u32,
    /// The synctest bubble the group belongs to, or 0: gc's is a special
    /// of the group's memory. It lies in the padding of Go's struct.
    pub bubble: u32,
}

crate::go_metadata!(struct WaitGroup ("sync.WaitGroup", "sync", std::mem::size_of::<Self>(), comparable) [marker bubble: u32] {
    private noCopy: noCopy,
    private state: atomic::Uint64,
    private sema: u32,
}
    runtime
);

/// Set in the state of a group used in a synctest bubble.
const BUBBLE: u64 = 0x8000_0000;

/// The counter and the waiters of a group's state.
fn wg_counts(state: u64) -> (i32, u32) {
    ((state >> 32) as i32, (state & (BUBBLE - 1)) as u32)
}

fn wg_state(w: &Ptr<WaitGroup>) -> &'static AtomicU64 {
    atomic_word(crate::addr!(w.state.v), AtomicU64::from_ptr)
}

fn wg_sema(w: &Ptr<WaitGroup>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(w.sema), AtomicU32::from_ptr)
}

fn wg_bubble(w: &Ptr<WaitGroup>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(w.bubble), AtomicU32::from_ptr)
}

fn wg_panic(msg: &'static str) -> ! {
    crate::panic::go_panic(Iface::new(GoString::lit(msg)))
}

impl WaitGroup {
    /// Whether the group is used in the current synctest bubble, which it
    /// then belongs to.
    fn associate(w: &Ptr<WaitGroup>) -> bool {
        let id = crate::bubble::current_id();
        if id == 0 || !crate::gc::on_heap(w.raw() as *mut u8) {
            return false;
        }
        if wg_bubble(w).compare_exchange(0, id, SeqCst, SeqCst).is_err_and(|other| other != id) {
            fatal("sync: WaitGroup.Add called from multiple synctest bubbles")
        }
        let old = wg_state(w).fetch_or(BUBBLE, SeqCst);
        if old != 0 && old & BUBBLE == 0 {
            fatal("sync: WaitGroup.Add called from inside and outside synctest bubble")
        }
        true
    }

    pub fn Add(w: Ptr<WaitGroup>, delta: isize) {
        let bubbled = crate::bubble::any() && WaitGroup::associate(&w);
        let word = wg_state(&w);
        let add = (delta as u64) << 32;
        let state = word.fetch_add(add, SeqCst).wrapping_add(add);
        if state & BUBBLE != 0 && !bubbled {
            fatal("sync: WaitGroup.Add called from inside and outside synctest bubble")
        }
        let (count, waiters) = wg_counts(state);
        if count < 0 {
            wg_panic("sync: negative WaitGroup counter")
        }
        if waiters != 0 && delta > 0 && count == delta as i32 {
            wg_panic("sync: WaitGroup misuse: Add called concurrently with Wait")
        }
        if count > 0 || waiters == 0 {
            return;
        }
        if word.load(SeqCst) != state {
            wg_panic("sync: WaitGroup misuse: Add called concurrently with Wait")
        }
        word.store(0, SeqCst);
        if bubbled {
            wg_bubble(&w).store(0, SeqCst);
        }
        for _ in 0..waiters {
            sema::release(wg_sema(&w), false);
        }
    }

    pub fn Done(w: Ptr<WaitGroup>) {
        WaitGroup::Add(w, -1)
    }

    pub fn Wait(w: Ptr<WaitGroup>) {
        let word = wg_state(&w);
        let own = |state: u64| {
            let id = crate::bubble::current_id();
            state & BUBBLE != 0 && id != 0 && wg_bubble(&w).load(SeqCst) == id
        };
        loop {
            let state = word.load(SeqCst);
            let (count, waiters) = wg_counts(state);
            if count == 0 {
                if waiters == 0 && own(state) && word.compare_exchange(state, 0, SeqCst, SeqCst).is_ok() {
                    wg_bubble(&w).store(0, SeqCst);
                }
                return;
            }
            if word.compare_exchange(state, state + 1, SeqCst, SeqCst).is_err() {
                continue;
            }
            if own(state) {
                sema::acquire_idle(wg_sema(&w));
            } else {
                sema::acquire(wg_sema(&w), false);
            }
            if word.load(SeqCst) != 0 {
                wg_panic("sync: WaitGroup is reused before previous Wait has returned")
            }
            return;
        }
    }

    /// Go 1.25's wg.Go(f): runs f in a goroutine counted by the group.
    pub fn Go(w: Ptr<WaitGroup>, f: Func<dyn Fn() + Send + Sync>) {
        WaitGroup::Add(w.clone(), 1);
        crate::sched::spawn_from(crate::lines::StartedBy::WaitGroup, move || {
            crate::panic::defer_scope(|d| {
                d.push_any(move || {
                    let x = crate::panic::recover_in_runtime();
                    if !x.is_nil() {
                        group_panics_(|| crate::panic::go_panic(x))
                    }
                    WaitGroup::Done(w)
                });
                group_calls_(f.get())
            })
        })
    }
}
macro_rules! calls_into_go {
    ($($name:ident),* $(,)?) => {
        $(
            fn $name<R>(call: impl FnOnce() -> R) -> R {
                call()
            }
        )*
    };
}
calls_into_go!(
    once_calls_,
    once_func_calls_,
    once_func_panics_,
    once_func_runs_,
    once_func_panics_again_,
    once_value_calls_,
    once_value_panics_,
    once_value_runs_,
    once_value_panics_again_,
    once_values_calls_,
    once_values_panics_,
    once_values_runs_,
    once_values_panics_again_,
    pool_makes_,
    map_ranges_,
    group_calls_,
    group_panics_,
);

// ---- Once.

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Once {
    pub _blank0: noCopy,
    pub done: atomic::Bool,
    pub m: Mutex,
}

crate::go_metadata!(struct Once ("sync.Once", "sync", std::mem::size_of::<Self>(), comparable) {
    [blank _blank0: noCopy],
    private done: atomic::Bool,
    private m: Mutex,
}
    runtime
);

impl Once {
    pub fn Do(o: Ptr<Once>, f: Func<dyn Fn() + Send + Sync>) {
        let done = atomic_word(crate::addr!(o.done.v), AtomicU32::from_ptr);
        if done.load(SeqCst) != 0 {
            return;
        }
        let m = crate::addr!(o.m);
        Mutex::Lock(m.clone());
        crate::panic::defer_scope(|d| {
            d.push_any(move || Mutex::Unlock(m));
            if done.load(SeqCst) == 0 {
                d.push_any(move || atomic_word(crate::addr!(o.done.v), AtomicU32::from_ptr).store(1, SeqCst));
                once_calls_(f.get())
            }
        })
    }
}
#[derive(Clone, Copy)]
struct OnceCall {
    once: Ptr<Once>,
    valid: Ptr<bool>,
    panicked: Ptr<Iface>,
}

impl OnceCall {
    fn new() -> OnceCall {
        OnceCall { once: Ptr::new(Once::zero()), valid: Ptr::new(false), panicked: Ptr::new(Iface::zero()) }
    }

    fn run(self, f: impl Fn() + Send + Sync + 'static, panics: fn(&dyn Fn())) {
        Once::Do(self.once, Func::from(move || {
            crate::panic::defer_scope(|d| {
                d.push_any(move || {
                    self.panicked.store(crate::panic::recover_in_runtime());
                    panics(&|| self.panic_unless_valid())
                });
                f();
                self.valid.store(true)
            })
        }));
    }

    fn panic_unless_valid(self) {
        if !self.valid.load() {
            crate::panic::go_panic(self.panicked.load())
        }
    }
}

/// sync.OnceFunc.
pub fn OnceFunc(f: Func<dyn Fn() + Send + Sync>) -> Func<dyn Fn() + Send + Sync> {
    let once = OnceCall::new();
    Func::from(move || {
        let f = f.clone();
        once_func_runs_(|| once.run(move || once_func_calls_(f.get()), |again| once_func_panics_(again)));
        once_func_panics_again_(|| once.panic_unless_valid())
    })
}

/// sync.OnceValue.
pub fn OnceValue<T: GoType + Clone + Zero + Send + Sync + 'static>(f: Func<dyn Fn() -> T + Send + Sync>) -> Func<dyn Fn() -> T + Send + Sync> {
    let once = OnceCall::new();
    let value: Ptr<T> = Ptr::new(T::zero());
    Func::from(move || {
        let v = value.clone();
        let f = f.clone();
        once_value_runs_(|| once.run(move || v.store(once_value_calls_(f.get())), |again| once_value_panics_(again)));
        once_value_panics_again_(|| once.panic_unless_valid());
        value.load()
    })
}

/// sync.OnceValues.
pub fn OnceValues<A: GoType + Clone + Zero + Send + Sync + 'static, B: GoType + Clone + Zero + Send + Sync + 'static>(f: Func<dyn Fn() -> (A, B) + Send + Sync>) -> Func<dyn Fn() -> (A, B) + Send + Sync> {
    let once = OnceCall::new();
    let value: Ptr<(A, B)> = Ptr::new((A::zero(), B::zero()));
    Func::from(move || {
        let v = value.clone();
        let f = f.clone();
        once_values_runs_(|| once.run(move || v.store(once_values_calls_(f.get())), |again| once_values_panics_(again)));
        once_values_panics_again_(|| once.panic_unless_valid());
        value.load()
    })
}

// ---- Pool: Get hands back something Put, or calls New.

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Pool {
    pub noCopy: noCopy,
    /// What Put gave the pool: a *Slice<Iface>. gc's is a list for each
    /// processor.
    pub local: UPtr,
    pub localSize: Uintptr,
    pub victim: UPtr,
    pub victimSize: Uintptr,
    pub New: Func<dyn Fn() -> Iface + Send + Sync>,
}

crate::go_metadata!(struct Pool ("sync.Pool", "sync", std::mem::size_of::<Self>(), plain) {
    private noCopy: noCopy,
    private local: UPtr,
    private localSize: Uintptr,
    private victim: UPtr,
    private victimSize: Uintptr,
    exported New: Func<dyn Fn() -> Iface + Send + Sync>,
}
    runtime
);

static POOLS: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl Pool {
    /// The pool's items, made at its first use, with POOLS held.
    fn items(p: &Ptr<Pool>) -> Ptr<crate::slice::Slice<Iface>> {
        let local = crate::get!(p.local).to_ptr::<crate::slice::Slice<Iface>>();
        if !local.is_nil() {
            return local;
        }
        let items = Ptr::new(Zero::zero());
        crate::set!(p.local = UPtr::from_ptr(&items));
        crate::set!(p.localSize = Uintptr(super::runtime::workers_at_once() as usize));
        items
    }

    pub fn Get(p: Ptr<Pool>) -> Iface {
        let got = {
            let _g = POOLS.lock().unwrap_or_else(|e| e.into_inner());
            let list = Pool::items(&p);
            let items = list.load();
            let n = items.len();
            if n == 0 {
                None
            } else {
                let x = items.get(n - 1);
                list.store(items.slice(None, Some(n - 1), None));
                Some(x)
            }
        };
        if let Some(x) = got {
            return x;
        }
        let new = crate::get!(p.New);
        if new.is_nil() {
            return Iface::zero();
        }
        pool_makes_(new.get())
    }

    pub fn Put(p: Ptr<Pool>, x: Iface) {
        if x.is_nil() {
            return;
        }
        let _g = POOLS.lock().unwrap_or_else(|e| e.into_inner());
        let list = Pool::items(&p);
        list.store(list.load().append(&[x]));
    }
}
// ---- Map: map[any]any behind a lock.

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Map {
    pub _blank0: noCopy,
    pub m: HashTrieMap<Iface, Iface>,
}

crate::go_metadata!(struct Map ("sync.Map", "sync", std::mem::size_of::<Self>(), plain) {
    [blank _blank0: noCopy],
    private m: HashTrieMap<Iface, Iface>,
}
    runtime
);

pub use Map as SyncMap;

static MAPS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn sync_map(p: &Ptr<Map>) -> crate::Map<Iface, Iface> {
    let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
    HashTrieMap::entries(&crate::addr!(p.m))
}

fn sync_map_for(p: &Ptr<Map>, k: &Iface) -> crate::Map<Iface, Iface> {
    if !k.hashes_without_panic() {
        crate::iface::GoHash::go_hash(k, &mut std::collections::hash_map::DefaultHasher::new());
    }
    sync_map(p)
}

fn locked<R>(f: impl FnOnce() -> R) -> R {
    let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
    f()
}

impl Map {
    pub fn Load(p: Ptr<Map>, k: Iface) -> (Iface, bool) {
        let m = sync_map_for(&p, &k);
        let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        m.get2(&k)
    }

    pub fn Store(p: Ptr<Map>, k: Iface, v: Iface) {
        let m = sync_map_for(&p, &k);
        let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        m.set(k, v)
    }

    pub fn LoadOrStore(p: Ptr<Map>, k: Iface, v: Iface) -> (Iface, bool) {
        let m = sync_map_for(&p, &k);
        let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        let (old, ok) = m.get2(&k);
        if ok {
            return (old, true);
        }
        m.set(k, v.clone());
        (v, false)
    }

    pub fn LoadAndDelete(p: Ptr<Map>, k: Iface) -> (Iface, bool) {
        let m = sync_map_for(&p, &k);
        let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        let r = m.get2(&k);
        m.delete(&k);
        r
    }

    pub fn Delete(p: Ptr<Map>, k: Iface) {
        Map::LoadAndDelete(p, k);
    }

    pub fn Swap(p: Ptr<Map>, k: Iface, v: Iface) -> (Iface, bool) {
        let m = sync_map_for(&p, &k);
        let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        let r = m.get2(&k);
        m.set(k, v);
        r
    }

    pub fn CompareAndSwap(p: Ptr<Map>, k: Iface, old: Iface, new: Iface) -> bool {
        let m = sync_map_for(&p, &k);
        loop {
            let (cur, ok) = locked(|| m.get2(&k));
            if !ok || cur != old {
                return false;
            }
            let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
            let (now, ok) = m.get2(&k);
            if ok && now.is_the_same_word(&cur) {
                m.set(k, new);
                return true;
            }
        }
    }

    pub fn CompareAndDelete(p: Ptr<Map>, k: Iface, old: Iface) -> bool {
        let m = sync_map_for(&p, &k);
        loop {
            let (cur, ok) = locked(|| m.get2(&k));
            if !ok || cur != old {
                return false;
            }
            let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
            let (now, ok) = m.get2(&k);
            if ok && now.is_the_same_word(&cur) {
                m.delete(&k);
                return true;
            }
        }
    }

    /// Calls f on each entry, with the map unlocked so f may change it. An
    /// entry is looked up again when its turn comes, and one whose key is
    /// not equal to itself, a NaN, can be neither found nor changed.
    pub fn Range(p: Ptr<Map>, f: Func<dyn Fn(Iface, Iface) -> bool + Send + Sync>) {
        let m = sync_map(&p);
        let entries: Vec<(Iface, Iface)> = locked(|| {
            let mut iter = m.iter();
            std::iter::from_fn(|| match iter.next() {
                (true, k, v) => Some((k, v)),
                (false, ..) => None,
            })
            .collect()
        });
        map_ranges_(|| {
            for (k, listed) in entries {
                let (v, present) = if k == k { locked(|| m.get2(&k)) } else { (listed, true) };
                if present && !f.get()(k, v) {
                    break;
                }
            }
        })
    }

    /// Gives the map a new table. A Range that has begun goes on over the
    /// old one.
    pub fn Clear(p: Ptr<Map>) {
        locked(|| HashTrieMap::replace_entries(&crate::addr!(p.m)))
    }
}

// ---- Cond.

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Cond {
    pub noCopy: noCopy,
    pub L: Locker,
    pub notify: notifyList,
    pub checker: copyChecker,
}

crate::go_metadata!(struct Cond ("sync.Cond", "sync", std::mem::size_of::<Self>(), comparable) {
    private noCopy: noCopy,
    exported L: Locker,
    private notify: notifyList,
    private checker: copyChecker,
}
    runtime
);

/// The waiters, as tickets: `wait` is the next waiter's, and those before
/// `notify` have been woken. gc's other fields are its list of them.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct notifyList {
    pub wait: u32,
    pub notify: u32,
    pub lock: Uintptr,
    pub head: UPtr,
    pub tail: UPtr,
}

crate::go_metadata!(struct notifyList ("sync.notifyList", "sync", std::mem::size_of::<Self>(), comparable) {
    private wait: u32,
    private notify: u32,
    private lock: Uintptr,
    private head: UPtr,
    private tail: UPtr,
});

/// The address of the Cond at its first use, which a copy's differs from.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct copyChecker(pub usize);

crate::go_metadata! {
    newtype copyChecker("sync.copyChecker", "sync", 8, comparable, Uintptr)
    usize, compare, order, number, integer => crate::go::Parts::None;
}

pub fn NewCond(l: Locker) -> Ptr<Cond> {
    let c = Ptr::new(Cond::zero());
    crate::set!(c.L = l);
    c
}

fn cond_words(c: &Ptr<Cond>) -> (&'static AtomicU32, &'static AtomicU32) {
    (atomic_word(crate::addr!(c.notify.wait), AtomicU32::from_ptr), atomic_word(crate::addr!(c.notify.notify), AtomicU32::from_ptr))
}

impl Cond {
    fn check(c: &Ptr<Cond>) {
        let own = atomic_word(crate::addr!(c.checker).cast::<usize>(), AtomicUsize::from_ptr);
        let at = key(&crate::addr!(c.checker));
        if own.load(SeqCst) != at && own.compare_exchange(0, at, SeqCst, SeqCst).is_err_and(|now| now != at) {
            crate::panic::go_panic(Iface::new(GoString::lit("sync.Cond is copied")))
        }
    }

    fn lock_to_wake(c: &Ptr<Cond>) -> sema::Guard {
        let mut g = sema::lock(key(c));
        if !g.may_wake(key(c)) {
            fatal("semaphore wake of synctest goroutine from outside bubble")
        }
        g
    }

    pub fn Wait(c: Ptr<Cond>) {
        Cond::check(&c);
        let (wait, notify) = cond_words(&c);
        let ticket = wait.fetch_add(1, SeqCst);
        Locker::Unlock(&crate::get!(c.L));
        // The tickets wrap around.
        wait_until_idle(key(&c), || (ticket.wrapping_sub(notify.load(SeqCst)) as i32) < 0);
        Locker::Lock(&crate::get!(c.L));
    }

    pub fn Signal(c: Ptr<Cond>) {
        Cond::check(&c);
        let (wait, notify) = cond_words(&c);
        if wait.load(SeqCst) == notify.load(SeqCst) {
            return;
        }
        let mut g = Cond::lock_to_wake(&c);
        if wait.load(SeqCst) != notify.load(SeqCst) {
            notify.fetch_add(1, SeqCst);
            g.wake_all(key(&c));
        }
    }

    pub fn Broadcast(c: Ptr<Cond>) {
        Cond::check(&c);
        let (wait, notify) = cond_words(&c);
        if wait.load(SeqCst) == notify.load(SeqCst) {
            return;
        }
        let mut g = Cond::lock_to_wake(&c);
        notify.store(wait.load(SeqCst), SeqCst);
        g.wake_all(key(&c));
    }
}

// ---- Hooks other packages link to.

pub fn runtime_Semacquire(sema: Ptr<u32>) {
    semacquire(&sema)
}

pub fn runtime_Semrelease(sema: Ptr<u32>, _handoff: bool, _skip: isize) {
    semrelease(&sema)
}

static PINNED: AtomicBool = AtomicBool::new(false);

pub fn runtime_procPin() -> isize {
    while PINNED.compare_exchange_weak(false, true, SeqCst, SeqCst).is_err() {
        std::thread::yield_now();
    }
    0
}

pub fn runtime_procUnpin() {
    PINNED.store(false, SeqCst);
}
