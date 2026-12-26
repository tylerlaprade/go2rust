//! os/signal's runtime hooks: the signal queue gc's runtime keeps
//! (runtime/sigqueue.go). A caught signal's handler marks it pending and
//! wakes signal_recv, which os/signal's delivery goroutine calls in a
//! loop; a signal's disposition is the process's, set with signal(2).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

use crate::platform::Wake;

const NSIG: u32 = 65;

pub(crate) struct Signals([AtomicU64; NSIG.div_ceil(64) as usize]);

impl Signals {
    pub(crate) const fn none() -> Signals {
        Signals([const { AtomicU64::new(0) }; NSIG.div_ceil(64) as usize])
    }

    fn word_and_bit(&self, sig: i32) -> (&AtomicU64, u64) {
        (&self.0[sig as usize / 64], 1 << (sig % 64))
    }

    pub(crate) fn has(&self, sig: i32) -> bool {
        let (word, bit) = self.word_and_bit(sig);
        word.load(Ordering::SeqCst) & bit != 0
    }

    pub(crate) fn add(&self, sig: i32) -> bool {
        let (word, bit) = self.word_and_bit(sig);
        word.fetch_or(bit, Ordering::SeqCst) & bit == 0
    }

    pub(crate) fn remove(&self, sig: i32) -> bool {
        let (word, bit) = self.word_and_bit(sig);
        word.fetch_and(!bit, Ordering::SeqCst) & bit != 0
    }

    fn lowest(&self) -> Option<i32> {
        (0..).zip(&self.0).find_map(|(at, word)| match word.load(Ordering::SeqCst) {
            0 => None,
            held => Some(at * 64 + held.trailing_zeros() as i32),
        })
    }
}

/// Caught signals not yet received, bit s for signal s.
static PENDING: Signals = Signals::none();
/// Signals os/signal ignores (signal_ignore).
pub(crate) static IGNORED: Signals = Signals::none();
static WANTED: Signals = Signals::none();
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
    if PENDING.add(sig) {
        wake().wake();
    }
}

pub(crate) fn wants(sig: i32) -> bool {
    WANTED.has(sig)
}

#[cfg(unix)]
pub(crate) fn takes(sig: i32) -> bool {
    if wants(sig) {
        crate::platform::caught(sig);
        return true;
    }
    IGNORED.has(sig)
}

fn valid(sig: u32) -> Option<i32> {
    (sig < NSIG).then_some(sig as i32)
}

/// Catches sig, so that signal_recv receives it.
pub fn signal_enable(sig: u32) {
    let Some(sig) = valid(sig) else { return };
    wake();
    IGNORED.remove(sig);
    WANTED.add(sig);
    crate::platform::set_signal(sig, crate::platform::Disposition::Catch);
}

pub fn signal_disable(sig: u32) {
    let Some(sig) = valid(sig) else { return };
    WANTED.remove(sig);
    crate::platform::set_signal(sig, crate::platform::Disposition::Default);
}

/// Ignores sig.
pub fn signal_ignore(sig: u32) {
    let Some(sig) = valid(sig) else { return };
    WANTED.remove(sig);
    IGNORED.add(sig);
    crate::platform::set_signal(sig, crate::platform::Disposition::Ignore);
}

/// Whether sig is ignored: by os/signal, or as the process started, as
/// nohup leaves SIGHUP.
pub fn signal_ignored(sig: u32) -> bool {
    valid(sig).is_some_and(|sig| IGNORED.has(sig))
}

/// Waits for a caught signal and returns it, the lowest first.
pub fn signal_recv() -> u32 {
    DELIVERING.store(false, Ordering::SeqCst);
    loop {
        match PENDING.lowest() {
            Some(sig) if PENDING.remove(sig) => {
                DELIVERING.store(true, Ordering::SeqCst);
                return sig as u32;
            }
            Some(_) => {}
            None => wake().wait(),
        }
    }
}

/// Waits until os/signal has delivered the signals it received: Stop
/// returns after them.
pub fn signalWaitUntilIdle() {
    while DELIVERING.load(Ordering::SeqCst) || PENDING.lowest().is_some() {
        crate::sched::sleep(std::time::Duration::from_millis(1));
    }
}
