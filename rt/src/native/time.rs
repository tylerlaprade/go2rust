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
use std::sync::Mutex;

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
    /// Changes on every stop and reset, so a sleeping thread knows its
    /// firing was cancelled.
    gen: u64,
    active: bool,
}

static TIMERS: Mutex<Option<HashMap<usize, TimerState>>> = Mutex::new(None);

fn timers<R>(f: impl FnOnce(&mut HashMap<usize, TimerState>) -> R) -> R {
    let mut g = TIMERS.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

/// Starts the thread that fires a timer at its time, unless it is
/// stopped or reset first. While it waits, Go's deadlock check counts a
/// sleeper: the timer will wake someone.
fn arm(key: usize, gen: u64, when: i64) {
    crate::sched::sleeping(1);
    std::thread::spawn(move || {
        let mut when = when;
        loop {
            let wait = when - super::nanotime();
            if wait > 0 {
                std::thread::sleep(std::time::Duration::from_nanos(wait as u64));
            }
            let fire = timers(|m| match m.get_mut(&key) {
                Some(t) if t.active && t.gen == gen => {
                    let delay = super::nanotime() - t.when;
                    let call = (t.f.clone(), t.arg.clone(), delay);
                    if t.period > 0 {
                        t.when += t.period;
                    } else {
                        t.active = false;
                    }
                    Some((call, t.period, t.when))
                }
                _ => None,
            });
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
    });
}

/// newTimer makes a time.Timer: a zero Timer value of the time package's
/// type, registered here by its address.
pub fn newTimer<T: Zero + 'static>(when: i64, period: i64, f: Func<dyn Fn(Iface, usize, i64) + Send + Sync>, arg: Iface, _cp: UPtr) -> Ptr<T> {
    let t = Ptr::new(T::zero());
    let key = t.raw() as usize;
    timers(|m| m.insert(key, TimerState { when, period, f, arg, gen: 0, active: true }));
    arm(key, 0, when);
    t
}

/// stopTimer: whether the timer was active.
pub fn stopTimer<T>(t: Ptr<T>) -> bool {
    let key = t.raw() as usize;
    timers(|m| match m.get_mut(&key) {
        Some(s) => {
            let was = s.active;
            s.active = false;
            s.gen += 1;
            was
        }
        None => false,
    })
}

/// resetTimer: rearms the timer; whether it was active.
pub fn resetTimer<T>(t: Ptr<T>, when: i64, period: i64) -> bool {
    let key = t.raw() as usize;
    let r = timers(|m| match m.get_mut(&key) {
        Some(s) => {
            let was = s.active;
            s.active = true;
            s.gen += 1;
            s.when = when;
            s.period = period;
            Some((was, s.gen))
        }
        None => None,
    });
    match r {
        Some((was, gen)) => {
            arm(key, gen, when);
            was
        }
        None => false,
    }
}
