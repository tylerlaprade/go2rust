//! time's runtime hooks: the clocks.

pub fn runtimeNano() -> i64 {
    bubble::current().map_or_else(super::nanotime, |b| b.now())
}

pub fn runtimeIsBubbled() -> bool {
    bubble::current().is_some()
}

/// The wall clock as seconds and nanoseconds, and the monotonic clock.
pub fn runtimeNow() -> (i64, i32, i64) {
    match bubble::current() {
        Some(b) => (b.now() / 1_000_000_000, (b.now() % 1_000_000_000) as i32, 0),
        None => now(),
    }
}

pub fn now() -> (i64, i32, i64) {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (d.as_secs() as i64, d.subsec_nanos() as i32, super::nanotime())
}

use crate::types::Uintptr;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use crate::bubble::{self, Bubble};
use crate::func::Func;
use crate::iface::Iface;
use crate::mem::{Gc, Ptr, UPtr, Zero};

/// time.Sleep: the goroutine sleeps, and Go's deadlock check knows it.
pub fn Sleep<D: crate::go::GoUnder<Under = i64>>(d: D) {
    let ns = crate::go::GoUnder::under(d);
    if ns <= 0 {
        return;
    }
    match bubble::current() {
        Some(b) => b.sleep(ns),
        None => crate::sched::sleep(std::time::Duration::from_nanos(ns as u64)),
    }
}

/// A timer: when it fires, it calls f(arg, seq, delay), as Go's runtime
/// does for time.Timer, time.Ticker and time.AfterFunc.
struct TimerState {
    channel: Option<Gc<TimerChannel>>,
    when: i64,
    period: i64,
    f: Func<dyn Fn(Iface, Uintptr, i64) + Send + Sync>,
    arg: Iface,
    /// Unique among all timers, and changed on every stop and reset, so
    /// a sleeping thread knows its firing was cancelled, even when its
    /// timer was freed and another took its address.
    gen: u64,
    active: bool,
    bubble: Option<&'static Bubble>,
    /// The Timer object, which an address alone does not name: a freed
    /// timer's address is reused.
    obj: crate::gc::Weak,
    /// An active timer is kept alive, as Go's runtime keeps it: an
    /// AfterFunc fires whether or not its Timer is still referenced.
    hold: Option<UPtr>,
}

/// A timer's key in the table: its address, inverted so that the
/// collector, which scans the table, does not take it for a pointer and
/// keep every timer ever made.
fn key_of<T>(t: &Ptr<T>) -> usize {
    !(t.raw() as usize)
}

static TIMERS: Mutex<Option<HashMap<usize, TimerState>>> = Mutex::new(None);
static GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
/// The table's size after its last sweep of freed timers.
static SWEPT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn next_gen() -> u64 {
    GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

fn timers<R>(f: impl FnOnce(&mut HashMap<usize, TimerState>) -> R) -> R {
    let mut g = TIMERS.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

/// The table's entry for t, if it is t's and not a freed timer's that
/// had the same address.
fn entry<'a, T>(m: &'a mut HashMap<usize, TimerState>, t: &Ptr<T>) -> Option<&'a mut TimerState> {
    let s = m.get_mut(&key_of(t))?;
    let same = s.obj.get() == t.raw() as *mut u8;
    if same {
        Some(s)
    } else {
        None
    }
}

fn arm(bubble: Option<&'static Bubble>, key: usize, gen: u64, when: i64) {
    match bubble {
        None => crate::sched::add_timer(when, key, gen),
        Some(b) if when <= b.now() => fire(key, gen),
        Some(b) => b.add_timer(when, key, gen),
    }
}

fn count(bubble: Option<&'static Bubble>, d: i64) {
    if bubble.is_none() {
        crate::sched::sleeping(d);
    }
}

pub(crate) struct TimerChannel {
    key: usize,
    cp: UPtr,
    send: Mutex<()>,
}

impl TimerChannel {
    fn new(key: usize, cp: UPtr) -> Option<Gc<Self>> {
        if cp.p.is_null() {
            return None;
        }
        let timer = Gc::new(Self { key, cp, send: Mutex::new(()) });
        unsafe { (crate::chan::ops_of_object(cp.p).set_timer)(cp.p, timer) };
        Some(timer)
    }

    fn lock(&self) -> MutexGuard<'_, ()> {
        self.send.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn drain(&self) -> bool {
        unsafe { (crate::chan::ops_of_object(self.cp.p).drain_timer)(self.cp.p) }
    }

    pub(crate) fn before_receive(&self) {
        let _send = self.lock();
        deliver(self.key, |t| t.channel.as_deref().is_some_and(|c| std::ptr::eq(c, self)) && t.bubble.map_or(0, |b| b.id) == bubble::current_id());
    }
}

pub(crate) fn fire(key: usize, gen: u64) {
    let channel = timers(|m| m.get(&key).and_then(|t| t.channel));
    let _send = channel.as_deref().map(TimerChannel::lock);
    deliver(key, |t| t.gen == gen);
}

fn deliver(key: usize, matches: impl FnOnce(&TimerState) -> bool) {
    let fire = timers(|m| {
        let t = m.get_mut(&key)?;
        if !t.active || !matches(t) {
            return None;
        }
        let now = t.bubble.map_or_else(super::nanotime, |b| b.now());
        if now < t.when {
            return None;
        }
        let delay = now - t.when;
        if t.period > 0 {
            t.when = now.saturating_add(t.period - delay % t.period);
            t.gen = next_gen();
        } else {
            deactivate(t);
        }
        Some((t.f, t.arg, delay, t.period, t.when, t.gen, t.bubble))
    });
    if let Some((f, arg, delay, period, next, gen, bubble)) = fire {
        // A channel the function sends on wakes its own waiters.
        f.get()(arg, Uintptr(0), delay);
        if period > 0 {
            arm(bubble, key, gen, next);
        } else {
            count(bubble, -1);
        }
    }
}

/// Marks a timer stopped. The caller then takes it off the sleepers Go's
/// deadlock check waits for (sched::sleeping): an active timer will wake
/// someone, and a stopped one no one.
fn deactivate(t: &mut TimerState) {
    t.active = false;
    t.gen = next_gen();
    t.hold = None;
}

/// newTimer makes a time.Timer: a zero Timer value of the time package's
/// type, registered here by its address and object.
pub fn newTimer<T: Zero + 'static>(when: i64, period: i64, f: Func<dyn Fn(Iface, Uintptr, i64) + Send + Sync>, arg: Iface, cp: UPtr) -> Ptr<T> {
    let t = Ptr::new(T::zero());
    // time.Timer is struct { C <-chan Time; initTimer bool }, the start of
    // the runtime's timer, which sets init: the bool after the channel.
    assert!(std::mem::size_of::<T>() > std::mem::size_of::<crate::chan::Chan<()>>(), "go2rust: newTimer of a type that is not time.Timer");
    unsafe { *(t.raw() as *mut u8).add(std::mem::size_of::<crate::chan::Chan<()>>()) = 1 };
    let key = key_of(&t);
    let gen = next_gen();
    let bubble = bubble::current();
    let channel = TimerChannel::new(key, cp);
    let dropped = timers(|m| {
        // Sweep the entries of freed timers whenever the table has doubled.
        let mut dropped = Vec::new();
        if m.len() >= 2 * SWEPT.load(std::sync::atomic::Ordering::Relaxed).max(64) {
            let dead: Vec<usize> = m.iter().filter(|(_, s)| s.obj.get().is_null()).map(|(k, _)| *k).collect();
            for k in dead {
                dropped.extend(m.remove(&k));
            }
            SWEPT.store(m.len(), std::sync::atomic::Ordering::Relaxed);
        }
        let state = TimerState { channel, when, period, f, arg, gen, active: true, bubble, obj: crate::gc::Weak::new(t.raw() as *mut u8), hold: Some(UPtr { p: t.raw() as *mut u8 }) };
        dropped.extend(m.insert(key, state));
        dropped
    });
    // The entries dropped are freed timers', none active: an active
    // timer holds itself alive.
    drop(dropped);
    count(bubble, 1);
    arm(bubble, key, gen, when);
    t
}

fn timer_channel<T>(t: &Ptr<T>, what: &str) -> Option<Gc<TimerChannel>> {
    let (bubble, channel) = timers(|m| entry(m, t).map(|s| (s.bubble, s.channel)))?;
    if bubble.is_some() && bubble::current().is_none() {
        super::fatal(&crate::string::GoString::from_str(&format!("{what} of synctest timer from outside bubble")))
    }
    channel
}

/// stopTimer: whether the timer was active.
pub fn stopTimer<T>(t: Ptr<T>) -> bool {
    let channel = timer_channel(&t, "stop");
    let _send = channel.as_deref().map(TimerChannel::lock);
    let was = timers(|m| match entry(m, &t) {
        Some(s) if s.active => {
            deactivate(s);
            Some(s.bubble)
        }
        _ => None,
    });
    if let Some(bubble) = was {
        count(bubble, -1);
    }
    channel.as_deref().is_some_and(TimerChannel::drain) || was.is_some()
}

/// resetTimer: rearms the timer; whether it was active.
pub fn resetTimer<T>(t: Ptr<T>, when: i64, period: i64) -> bool {
    let channel = timer_channel(&t, "reset");
    let send = channel.as_deref().map(TimerChannel::lock);
    let key = key_of(&t);
    let r = timers(|m| match entry(m, &t) {
        Some(s) => {
            let was = s.active;
            s.active = true;
            s.bubble = s.bubble.and(bubble::current());
            s.gen = next_gen();
            s.when = when;
            s.period = period;
            s.hold = Some(UPtr { p: t.raw() as *mut u8 });
            Some((was, s.gen, s.bubble))
        }
        None => None,
    });
    match r {
        Some((was, gen, bubble)) => {
            if !was {
                count(bubble, 1);
            }
            let unread = channel.as_deref().is_some_and(TimerChannel::drain);
            drop(send);
            arm(bubble, key, gen, when);
            was || unread
        }
        None => panic!("go2rust: time: Reset of a timer that newTimer did not make"),
    }
}
