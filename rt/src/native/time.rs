//! time's runtime hooks: the clocks.

pub fn runtimeNano() -> i64 {
    super::nanotime()
}

/// The wall clock as seconds and nanoseconds, and the monotonic clock.
pub fn runtimeNow() -> (i64, i32, i64) {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (d.as_secs() as i64, d.subsec_nanos() as i32, super::nanotime())
}

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::func::Func;
use crate::iface::Iface;
use crate::mem::{Ptr, UPtr, Zero};

/// time.Sleep: the goroutine sleeps, and Go's deadlock check knows it.
pub fn Sleep<D: crate::go::GoUnder<Under = i64>>(d: D) {
    let ns = d.under();
    if ns <= 0 {
        return;
    }
    crate::sched::sleeping(1);
    std::thread::sleep(std::time::Duration::from_nanos(ns as u64));
    crate::sched::sleeping(-1);
    let _g = crate::sched::lock();
    crate::sched::notify();
}

pub fn now() -> (i64, i32, i64) {
    runtimeNow()
}

/// A timer: when it fires, it calls f(arg, seq, delay), as Go's runtime
/// does for time.Timer, time.Ticker and time.AfterFunc.
struct TimerState {
    when: i64,
    period: i64,
    f: Func<dyn Fn(Iface, usize, i64) + Send + Sync>,
    arg: Iface,
    /// Unique among all timers, and changed on every stop and reset, so
    /// a sleeping thread knows its firing was cancelled, even when its
    /// timer was freed and another took its address.
    gen: u64,
    active: bool,
    /// The Timer object, which an address alone does not name: a freed
    /// timer's address is reused.
    obj: std::sync::Weak<dyn std::any::Any + Send + Sync>,
    /// An active timer is kept alive, as Go's runtime keeps it: an
    /// AfterFunc fires whether or not its Timer is still referenced.
    hold: Option<crate::mem::Keep>,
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
    let keep = t.keep().as_ref()?;
    let s = m.get_mut(&(t.raw() as usize))?;
    let same = s.obj.upgrade().is_some_and(|o| std::ptr::addr_eq(Arc::as_ptr(&o), Arc::as_ptr(keep)));
    if same {
        Some(s)
    } else {
        None
    }
}

/// Starts the thread that fires a timer at its time, unless it is
/// stopped or reset first. While it waits, Go's deadlock check counts a
/// sleeper: the timer will wake someone.
fn arm(key: usize, gen: u64, when: i64) {
    crate::sched::sleeping(1);
    // The timer's function is Go code: its thread is a goroutine's.
    crate::gc::spawn(64 << 20, move || {
        let mut when = when;
        loop {
            let wait = when - super::nanotime();
            if wait > 0 {
                std::thread::sleep(std::time::Duration::from_nanos(wait as u64));
            }
            let mut released = None;
            let fire = timers(|m| match m.get_mut(&key) {
                Some(t) if t.active && t.gen == gen => {
                    let delay = super::nanotime() - t.when;
                    let call = (t.f.clone(), t.arg.clone(), delay);
                    if t.period > 0 {
                        t.when += t.period;
                    } else {
                        t.active = false;
                        released = t.hold.take();
                    }
                    Some((call, t.period, t.when))
                }
                _ => None,
            });
            drop(released);
            match fire {
                Some(((f, arg, delay), period, next)) => {
                    f.get()(arg, 0, delay);
                    let _g = crate::sched::lock();
                    crate::sched::notify();
                    drop(_g);
                    if period > 0 {
                        when = next;
                        continue;
                    }
                }
                None => {}
            }
            break;
        }
        crate::sched::sleeping(-1);
        let _g = crate::sched::lock();
        crate::sched::notify();
    })
    .detach();
}

/// newTimer makes a time.Timer: a zero Timer value of the time package's
/// type, registered here by its address and object.
pub fn newTimer<T: Zero + 'static>(when: i64, period: i64, f: Func<dyn Fn(Iface, usize, i64) + Send + Sync>, arg: Iface, _cp: UPtr) -> Ptr<T> {
    let t = Ptr::new(T::zero());
    // time.Timer is struct { C <-chan Time; initTimer bool }, the start of
    // the runtime's timer, which sets init: the bool after the channel.
    assert!(std::mem::size_of::<T>() > std::mem::size_of::<crate::chan::Chan<()>>(), "go2rust: newTimer of a type that is not time.Timer");
    unsafe { *(t.raw() as *mut u8).add(std::mem::size_of::<crate::chan::Chan<()>>()) = 1 };
    let key = t.raw() as usize;
    let keep = t.keep().clone().expect("go2rust: newTimer: a new object has a keeper");
    let gen = next_gen();
    let dropped = timers(|m| {
        // Sweep the entries of freed timers whenever the table has doubled.
        let mut dropped = Vec::new();
        if m.len() >= 2 * SWEPT.load(std::sync::atomic::Ordering::Relaxed).max(64) {
            let dead: Vec<usize> = m.iter().filter(|(_, s)| s.obj.strong_count() == 0).map(|(k, _)| *k).collect();
            for k in dead {
                dropped.extend(m.remove(&k));
            }
            SWEPT.store(m.len(), std::sync::atomic::Ordering::Relaxed);
        }
        let state = TimerState { when, period, f, arg, gen, active: true, obj: Arc::downgrade(&keep), hold: Some(keep) };
        dropped.extend(m.insert(key, state));
        dropped
    });
    drop(dropped);
    arm(key, gen, when);
    t
}

/// stopTimer: whether the timer was active.
pub fn stopTimer<T>(t: Ptr<T>) -> bool {
    let mut released = None;
    let was = timers(|m| match entry(m, &t) {
        Some(s) => {
            let was = s.active;
            s.active = false;
            s.gen = next_gen();
            released = s.hold.take();
            was
        }
        None => false,
    });
    drop(released);
    was
}

/// resetTimer: rearms the timer; whether it was active.
pub fn resetTimer<T>(t: Ptr<T>, when: i64, period: i64) -> bool {
    let key = t.raw() as usize;
    let r = timers(|m| match entry(m, &t) {
        Some(s) => {
            let was = s.active;
            s.active = true;
            s.gen = next_gen();
            s.when = when;
            s.period = period;
            s.hold = t.keep().clone();
            Some((was, s.gen))
        }
        None => None,
    });
    match r {
        Some((was, gen)) => {
            arm(key, gen, when);
            was
        }
        None => panic!("go2rust: time: Reset of a timer that newTimer did not make"),
    }
}
