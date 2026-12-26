//! os/signal's runtime hooks: the signal queue gc's runtime keeps
//! (runtime/sigqueue.go). A caught signal's handler marks it pending and
//! wakes signal_recv, which os/signal's delivery goroutine calls in a
//! loop; a signal's disposition is the process's, set with signal(2).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

use crate::platform::Wake;

/// The signals a mask holds: 1 to 64.
const NSIG: u32 = 65;

/// Caught signals not yet received, bit s for signal s.
static PENDING: AtomicU64 = AtomicU64::new(0);
/// Signals os/signal ignores (signal_ignore).
static IGNORED: AtomicU64 = AtomicU64::new(0);
static WANTED: AtomicU64 = AtomicU64::new(0);
/// Whether signal_recv has returned a signal that os/signal is still
/// delivering: it is idle again when it next asks for one.
static DELIVERING: AtomicBool = AtomicBool::new(false);

fn wake() -> &'static Wake {
    static WAKE: OnceLock<Wake> = OnceLock::new();
    WAKE.get_or_init(|| Wake::new().unwrap_or_else(|e| super::fatal(&crate::string::GoString::from_str(&format!("os/signal: no pipe for the signal queue: {e}")))))
}

/// What the handler of a caught signal does: async-signal-safe, an atomic
/// and a write(2).
pub(crate) fn caught(sig: i32) {
    PENDING.fetch_or(1u64 << (sig as u32 % 64), Ordering::SeqCst);
    wake().wake();
}

pub(crate) fn wants(sig: i32) -> bool {
    WANTED.load(Ordering::SeqCst) & (1u64 << (sig as u32 % 64)) != 0
}

#[cfg(unix)]
pub(crate) fn takes(sig: i32) -> bool {
    if wants(sig) {
        crate::platform::caught(sig);
        return true;
    }
    IGNORED.load(Ordering::SeqCst) & (1u64 << (sig as u32 % 64)) != 0
}

fn valid(sig: u32) -> bool {
    sig > 0 && sig < NSIG
}

/// Catches sig, so that signal_recv receives it.
pub fn signal_enable(sig: u32) {
    if !valid(sig) {
        return;
    }
    wake();
    IGNORED.fetch_and(!(1u64 << (sig % 64)), Ordering::SeqCst);
    WANTED.fetch_or(1u64 << (sig % 64), Ordering::SeqCst);
    crate::platform::set_signal(sig, crate::platform::Disposition::Catch);
}

/// Gives sig its default disposition again.
pub fn signal_disable(sig: u32) {
    if valid(sig) {
        WANTED.fetch_and(!(1u64 << (sig % 64)), Ordering::SeqCst);
        crate::platform::set_signal(sig, crate::platform::Disposition::Default);
    }
}

/// Ignores sig.
pub fn signal_ignore(sig: u32) {
    if valid(sig) {
        WANTED.fetch_and(!(1u64 << (sig % 64)), Ordering::SeqCst);
        IGNORED.fetch_or(1u64 << (sig % 64), Ordering::SeqCst);
        crate::platform::set_signal(sig, crate::platform::Disposition::Ignore);
    }
}

/// Whether sig is ignored: by os/signal, or as the process started, as
/// nohup leaves SIGHUP.
pub fn signal_ignored(sig: u32) -> bool {
    if !valid(sig) {
        return false;
    }
    if IGNORED.load(Ordering::SeqCst) & (1u64 << (sig % 64)) != 0 {
        return true;
    }
    crate::platform::inherited_ignore(sig)
}

/// Waits for a caught signal and returns it, the lowest first.
pub fn signal_recv() -> u32 {
    DELIVERING.store(false, Ordering::SeqCst);
    loop {
        let p = PENDING.load(Ordering::SeqCst);
        if p != 0 {
            let s = p.trailing_zeros();
            if PENDING.fetch_and(!(1u64 << s), Ordering::SeqCst) & (1u64 << s) != 0 {
                DELIVERING.store(true, Ordering::SeqCst);
                return s;
            }
            continue;
        }
        wake().wait();
    }
}

/// Waits until os/signal has delivered the signals it received: Stop
/// returns after them.
pub fn signalWaitUntilIdle() {
    while DELIVERING.load(Ordering::SeqCst) || PENDING.load(Ordering::SeqCst) != 0 {
        crate::sched::sleep(std::time::Duration::from_millis(1));
    }
}
