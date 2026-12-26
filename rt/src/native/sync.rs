//! The sync package, by hand: Go's own sync reads runtime internals.
//!
//! Every type keeps its state in fields of its own, so a zero value is
//! ready to use, as Go's is. Waiting goes through the scheduler's lock,
//! so a program that blocks for good reports Go's deadlock.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::SeqCst};

use crate::func::Func;
use crate::go::{describe, GoType};
use crate::iface::{Iface, Kind, Method, Receiver, Type};
use crate::mem::{Ptr, Zero};
use crate::string::GoString;

fn fatal(msg: &str) -> ! {
    super::fatal(&GoString::from_str(msg))
}

use crate::sema::{self, wait_until, wait_until_idle};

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

/// A descriptor for one of this package's types, with its pointer
/// methods, for interface values (a *Mutex is a Locker). Go compares
/// these structs field by field; so does their PartialEq.
macro_rules! sync_type {
    ($t:ident, $name:expr, [$($m:expr),*]) => {
        impl PartialEq for $t {
            fn eq(&self, o: &Self) -> bool {
                std::ptr::eq(self, o) || sync_bytes(self) == sync_bytes(o)
            }
        }
        impl crate::iface::GoHash for $t {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                h.write(sync_bytes(self))
            }
        }
        impl GoType for $t {
            fn go_type() -> &'static Type {
                describe::<Self>($name, "sync", Kind::Struct, 8, || vec![], crate::go::Parts::None)
            }
            fn ptr_methods() -> Vec<Method> {
                vec![$($m),*]
            }
        }
    };
}

/// The bytes of a value with no pointers in it, for equality.
fn sync_bytes<T>(v: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v as *const T as *const u8, std::mem::size_of::<T>()) }
}

fn recv<T: 'static>(r: Receiver) -> Ptr<T> {
    *r.get::<Ptr<T>>()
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

/// gc's sync.Mutex: its state, the bits below, and the semaphore its
/// waiters sleep on.
#[derive(Clone, Copy)]
pub struct Mutex {
    pub state: i32,
    pub sema: u32,
}

const LOCKED: i32 = 1;
const WOKEN: i32 = 2;
const STARVING: i32 = 4;
/// The waiters are counted in the bits from here up.
const WAITER_SHIFT: u32 = 3;
const STARVATION_NS: i64 = 1_000_000;

impl Zero for Mutex {
    fn zero() -> Self {
        Mutex { state: 0, sema: 0 }
    }
}

fn atomic_word<T, A>(word: Ptr<T>, from: unsafe fn(*mut T) -> &'static A) -> &'static A {
    unsafe { from(word.raw()) }
}

fn mutex_state(m: &Ptr<Mutex>) -> &'static AtomicI32 {
    atomic_word(crate::addr!(m.state), AtomicI32::from_ptr)
}

fn mutex_sema(m: &Ptr<Mutex>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(m.sema), AtomicU32::from_ptr)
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

fn mutex_lock(r: Receiver) {
    Mutex::Lock(recv(r))
}
fn mutex_unlock(r: Receiver) {
    Mutex::Unlock(recv(r))
}
fn mutex_trylock(r: Receiver) -> bool {
    Mutex::TryLock(recv(r))
}
sync_type!(Mutex, "sync.Mutex", [Method::new("Lock()", mutex_lock as fn(Receiver)), Method::new("TryLock() bool", mutex_trylock as fn(Receiver) -> bool), Method::new("Unlock()", mutex_unlock as fn(Receiver))]);

// ---- RWMutex: gc's algorithm (sync/rwmutex.go). Readers count
// themselves in one word, and a writer, holding a Mutex against other
// writers, subtracts a large number from it to turn readers away, then
// waits for the readers already in to leave. Its Unlock lets in the
// readers that came meanwhile, before the next writer.

/// gc's sync.RWMutex.
#[derive(Clone, Copy)]
pub struct RWMutex {
    /// Held while a writer is in or waits.
    pub w: Mutex,
    /// Where a writer waits for the readers in to leave.
    pub writer_sem: u32,
    /// Where readers wait for a writer to leave.
    pub reader_sem: u32,
    /// Readers in or waiting; MAX_READERS less while a writer is in or
    /// waits for the readers in.
    pub reader_count: i32,
    /// Readers still in that the waiting writer waits for.
    pub reader_wait: i32,
}

const MAX_READERS: i32 = 1 << 30;

impl Zero for RWMutex {
    fn zero() -> Self {
        RWMutex { w: Mutex::zero(), writer_sem: 0, reader_sem: 0, reader_count: 0, reader_wait: 0 }
    }
}

fn reader_count(m: &Ptr<RWMutex>) -> &'static AtomicI32 {
    atomic_word(crate::addr!(m.reader_count), AtomicI32::from_ptr)
}

fn reader_wait(m: &Ptr<RWMutex>) -> &'static AtomicI32 {
    atomic_word(crate::addr!(m.reader_wait), AtomicI32::from_ptr)
}

fn writer_sem(m: &Ptr<RWMutex>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(m.writer_sem), AtomicU32::from_ptr)
}

fn reader_sem(m: &Ptr<RWMutex>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(m.reader_sem), AtomicU32::from_ptr)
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
        Iface::new(RLockerOf { m }).to::<Locker>()
    }
}

#[derive(Clone, Copy)]
struct RLockerOf {
    m: Ptr<RWMutex>,
}
fn rlocker_lock(r: Receiver) {
    RWMutex::RLock(r.get::<RLockerOf>().m)
}
fn rlocker_unlock(r: Receiver) {
    RWMutex::RUnlock(r.get::<RLockerOf>().m)
}
impl Zero for RLockerOf {
    fn zero() -> Self {
        RLockerOf { m: Zero::zero() }
    }
}
impl GoType for RLockerOf {
    fn go_type() -> &'static Type {
        describe::<Self>("*sync.rlocker", "sync", Kind::Pointer, 8, || vec![Method::new("Lock()", rlocker_lock as fn(Receiver)), Method::new("Unlock()", rlocker_unlock as fn(Receiver))], crate::go::Parts::None)
    }
}

fn rw_lock(r: Receiver) {
    RWMutex::Lock(recv(r))
}
fn rw_unlock(r: Receiver) {
    RWMutex::Unlock(recv(r))
}
fn rw_rlock(r: Receiver) {
    RWMutex::RLock(recv(r))
}
fn rw_runlock(r: Receiver) {
    RWMutex::RUnlock(recv(r))
}
sync_type!(RWMutex, "sync.RWMutex", [Method::new("Lock()", rw_lock as fn(Receiver)), Method::new("RLock()", rw_rlock as fn(Receiver)), Method::new("RUnlock()", rw_runlock as fn(Receiver)), Method::new("Unlock()", rw_unlock as fn(Receiver))]);

// ---- WaitGroup.

#[derive(Clone, Copy)]
pub struct WaitGroup {
    pub count: i64,
    pub bubble: u32,
}

impl Zero for WaitGroup {
    fn zero() -> Self {
        WaitGroup { count: 0, bubble: 0 }
    }
}

fn wg_count(w: &Ptr<WaitGroup>) -> &'static std::sync::atomic::AtomicI64 {
    atomic_word(crate::addr!(w.count), std::sync::atomic::AtomicI64::from_ptr)
}

fn wg_bubble(w: &Ptr<WaitGroup>) -> &'static AtomicU32 {
    atomic_word(crate::addr!(w.bubble), AtomicU32::from_ptr)
}

impl WaitGroup {
    fn associate(w: &Ptr<WaitGroup>) {
        let id = crate::bubble::current_id();
        let own = wg_bubble(w);
        let mixed = if id != 0 && crate::gc::on_heap(w.raw() as *mut u8) {
            match own.compare_exchange(0, id, SeqCst, SeqCst) {
                Ok(_) => wg_count(w).load(SeqCst) != 0,
                Err(other) if other != id => fatal("sync: WaitGroup.Add called from multiple synctest bubbles"),
                Err(_) => false,
            }
        } else {
            own.load(SeqCst) != 0
        };
        if mixed {
            fatal("sync: WaitGroup.Add called from inside and outside synctest bubble")
        }
    }

    pub fn Add(w: Ptr<WaitGroup>, delta: isize) {
        if crate::bubble::any() {
            WaitGroup::associate(&w);
        }
        let n = wg_count(&w).fetch_add(delta as i64, SeqCst) + delta as i64;
        if n < 0 {
            crate::panic::go_panic(Iface::new(GoString::lit("sync: negative WaitGroup counter")))
        }
        if n == 0 {
            let mut g = sema::lock(key(&w));
            if g.waited(key(&w)) {
                wg_bubble(&w).store(0, SeqCst);
                g.wake_all(key(&w));
            }
        }
    }

    pub fn Done(w: Ptr<WaitGroup>) {
        WaitGroup::Add(w, -1)
    }

    pub fn Wait(w: Ptr<WaitGroup>) {
        let c = wg_count(&w);
        let id = crate::bubble::current_id();
        if id == 0 || wg_bubble(&w).load(SeqCst) != id {
            wait_until(key(&w), || c.load(SeqCst) == 0)
        } else if c.load(SeqCst) == 0 {
            wg_bubble(&w).store(0, SeqCst)
        } else {
            wait_until_idle(key(&w), || c.load(SeqCst) == 0)
        }
    }

    /// Go 1.25's wg.Go(f): runs f in a goroutine counted by the group.
    pub fn Go(w: Ptr<WaitGroup>, f: Func<dyn Fn() + Send + Sync>) {
        WaitGroup::Add(w.clone(), 1);
        crate::sched::spawn_from(crate::lines::StartedBy::WaitGroup, move || {
            crate::panic::recovering_defer_scope(|d| {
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
sync_type!(WaitGroup, "sync.WaitGroup", []);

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
pub struct Once {
    pub done: u32,
    pub m: Mutex,
}

impl Zero for Once {
    fn zero() -> Self {
        Once { done: 0, m: Zero::zero() }
    }
}

impl Once {
    pub fn Do(o: Ptr<Once>, f: Func<dyn Fn() + Send + Sync>) {
        let done = atomic_word(crate::addr!(o.done), AtomicU32::from_ptr);
        if done.load(SeqCst) != 0 {
            return;
        }
        let m = crate::addr!(o.m);
        Mutex::Lock(m.clone());
        crate::panic::defer_scope(|d| {
            d.push_any(move || Mutex::Unlock(m));
            if done.load(SeqCst) == 0 {
                d.push_any(move || atomic_word(crate::addr!(o.done), AtomicU32::from_ptr).store(1, SeqCst));
                once_calls_(f.get())
            }
        })
    }
}
sync_type!(Once, "sync.Once", []);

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
            crate::panic::recovering_defer_scope(|d| {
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
pub struct Pool {
    pub New: Func<dyn Fn() -> Iface + Send + Sync>,
    pub items: crate::slice::Slice<Iface>,
}

impl Zero for Pool {
    fn zero() -> Self {
        Pool { New: Zero::zero(), items: Zero::zero() }
    }
}

static POOLS: std::sync::Mutex<()> = std::sync::Mutex::new(());

impl Pool {
    pub fn Get(p: Ptr<Pool>) -> Iface {
        let got = {
            let _g = POOLS.lock().unwrap_or_else(|e| e.into_inner());
            let items = crate::get!(p.items);
            let n = items.len();
            if n == 0 {
                None
            } else {
                let x = items.get(n - 1);
                crate::set!(p.items = items.slice(None, Some(n - 1), None));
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
        crate::set!(p.items = crate::get!(p.items).append(&[x]));
    }
}
sync_type!(Pool, "sync.Pool", []);

// ---- Map: map[any]any behind a lock.

#[derive(Clone, Copy)]
pub struct Map {
    pub m: crate::Map<Iface, Iface>,
}

pub use Map as SyncMap;

impl Zero for Map {
    fn zero() -> Self {
        Map { m: Zero::zero() }
    }
}

static MAPS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn sync_map(p: &Ptr<Map>) -> crate::Map<Iface, Iface> {
    let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = crate::get!(p.m);
    if m.is_nil() {
        m = crate::Map::make(0);
        crate::set!(p.m = m);
    }
    m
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

    /// Calls f on each entry, with the map unlocked so f may change it.
    pub fn Range(p: Ptr<Map>, f: Func<dyn Fn(Iface, Iface) -> bool + Send + Sync>) {
        let m = sync_map(&p);
        let entries: Vec<(Iface, Iface)> = {
            let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
            m.keys().into_iter().map(|k| (k.clone(), m.get(&k))).collect()
        };
        map_ranges_(|| {
            for (k, v) in entries {
                if !f.get()(k, v) {
                    break;
                }
            }
        })
    }

    pub fn Clear(p: Ptr<Map>) {
        let m = sync_map(&p);
        let _g = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        m.clear()
    }
}
impl GoType for Map {
    fn go_type() -> &'static Type {
        describe::<Self>("sync.Map", "sync", Kind::Struct, 8, || vec![], crate::go::Parts::None)
    }
}

// ---- Cond.

#[derive(Clone, Copy)]
pub struct Cond {
    pub L: Locker,
    /// Signals sent and waiters woken, as tickets.
    pub next: u64,
    pub woken: u64,
}

impl Zero for Cond {
    fn zero() -> Self {
        Cond { L: Locker::zero(), next: 0, woken: 0 }
    }
}

pub fn NewCond(l: Locker) -> Ptr<Cond> {
    Ptr::new(Cond { L: l, next: 0, woken: 0 })
}

impl Cond {
    fn lock_to_wake(c: &Ptr<Cond>) -> sema::Guard {
        let mut g = sema::lock(key(c));
        if !g.may_wake(key(c)) {
            fatal("semaphore wake of synctest goroutine from outside bubble")
        }
        g
    }

    pub fn Wait(c: Ptr<Cond>) {
        let next = atomic_word(crate::addr!(c.next), AtomicU64::from_ptr);
        let woken = atomic_word(crate::addr!(c.woken), AtomicU64::from_ptr);
        let ticket = {
            let _g = sema::lock(key(&c));
            next.fetch_add(1, SeqCst)
        };
        let l = crate::get!(c.L);
        Locker::Unlock(&l);
        wait_until_idle(key(&c), || woken.load(SeqCst) > ticket);
        Locker::Lock(&l);
    }

    pub fn Signal(c: Ptr<Cond>) {
        let next = atomic_word(crate::addr!(c.next), AtomicU64::from_ptr);
        let woken = atomic_word(crate::addr!(c.woken), AtomicU64::from_ptr);
        let mut g = Cond::lock_to_wake(&c);
        if woken.load(SeqCst) < next.load(SeqCst) {
            woken.fetch_add(1, SeqCst);
        }
        g.wake_all(key(&c));
    }

    pub fn Broadcast(c: Ptr<Cond>) {
        let next = atomic_word(crate::addr!(c.next), AtomicU64::from_ptr);
        let woken = atomic_word(crate::addr!(c.woken), AtomicU64::from_ptr);
        let mut g = Cond::lock_to_wake(&c);
        woken.store(next.load(SeqCst), SeqCst);
        g.wake_all(key(&c));
    }
}
sync_type!(Cond, "sync.Cond", []);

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
