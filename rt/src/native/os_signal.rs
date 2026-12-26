//! os/signal's runtime hooks: the signal queue gc's runtime keeps
//! (runtime/sigqueue.go). A caught signal's handler marks it pending and
//! wakes signal_recv, which os/signal's delivery goroutine calls in a
//! loop; a signal's disposition is the process's, set with signal(2).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

use crate::platform::Wake;

const NSIG: u32 = 65;

struct Signals([AtomicU64; NSIG.div_ceil(64) as usize]);

impl Signals {
    const fn none() -> Signals {
        Signals([const { AtomicU64::new(0) }; NSIG.div_ceil(64) as usize])
    }

    fn word_and_bit(&self, sig: i32) -> (&AtomicU64, u64) {
        (&self.0[sig as usize / 64], 1 << (sig % 64))
    }

    fn has(&self, sig: i32) -> bool {
        let (word, bit) = self.word_and_bit(sig);
        word.load(Ordering::SeqCst) & bit != 0
    }

    fn add(&self, sig: i32) -> bool {
        let (word, bit) = self.word_and_bit(sig);
        word.fetch_or(bit, Ordering::SeqCst) & bit == 0
    }

    fn remove(&self, sig: i32) -> bool {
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
static IGNORED: Signals = Signals::none();
static WANTED: Signals = Signals::none();
static HANDLED: Signals = Signals::none();
static IGNORED_BEFORE_IT_WAS_WANTED: Signals = Signals::none();
/// Whether signal_recv has returned a signal that os/signal is still
/// delivering: it is idle again when it next asks for one.
static DELIVERING: AtomicBool = AtomicBool::new(false);

fn wake() -> &'static Wake {
    static WAKE: OnceLock<Wake> = OnceLock::new();
    WAKE.get_or_init(|| Wake::new().unwrap_or_else(|e| super::fatal(&crate::string::GoString::from_str(&format!("os/signal: no pipe for the signal queue: {e}")))))
}

/// The handler of a caught signal: async-signal-safe, an atomic and a
/// write(2).
fn caught(sig: i32) {
    let errno = crate::platform::errno_of_this_thread();
    let interrupted = unsafe { *errno };
    if PENDING.add(sig) {
        wake().wake();
    }
    unsafe { *errno = interrupted };
}

pub(crate) fn takes(sig: i32) -> bool {
    if WANTED.has(sig) {
        caught(sig);
        return true;
    }
    IGNORED.has(sig)
}

pub(crate) enum Unasked {
    Ends,
    Crashes,
    Panics,
    GoesOn,
    IsProfiling,
    StopsOrContinues,
    IsTheSystems,
}

pub(crate) fn unasked(sig: i32) -> Unasked {
    match sig {
        libc::SIGHUP | libc::SIGINT | libc::SIGTERM => Unasked::Ends,
        libc::SIGQUIT | libc::SIGABRT | libc::SIGILL | libc::SIGTRAP | libc::SIGSYS | crate::platform::ANOTHER_SIGNAL_THAT_CRASHES => Unasked::Crashes,
        libc::SIGFPE | libc::SIGSEGV | libc::SIGBUS => Unasked::Panics,
        libc::SIGPROF => Unasked::IsProfiling,
        libc::SIGCONT | libc::SIGTSTP | libc::SIGTTIN | libc::SIGTTOU => Unasked::StopsOrContinues,
        libc::SIGKILL | libc::SIGSTOP => Unasked::IsTheSystems,
        _ if crate::platform::SIGNALS_OF_THE_C_LIBRARY.contains(&sig) => Unasked::IsTheSystems,
        1..=crate::platform::LAST_SIGNAL => Unasked::GoesOn,
        _ => Unasked::IsTheSystems,
    }
}

fn os_signal_changes(sig: i32) -> bool {
    match unasked(sig) {
        Unasked::Ends | Unasked::GoesOn | Unasked::StopsOrContinues => !crate::platform::stops_threads(sig),
        Unasked::Crashes => matches!(sig, libc::SIGQUIT | libc::SIGABRT),
        Unasked::Panics | Unasked::IsProfiling | Unasked::IsTheSystems => false,
    }
}

fn is_ignored_by_the_process(sig: i32) -> bool {
    let mut now = std::mem::MaybeUninit::<libc::sigaction>::uninit();
    unsafe { libc::sigaction(sig, std::ptr::null(), now.as_mut_ptr()) == 0 && now.assume_init().sa_sigaction == libc::SIG_IGN }
}

fn may_stay_ignored(sig: i32) -> bool {
    matches!(sig, libc::SIGHUP | libc::SIGINT)
}

pub(crate) fn remember_if_ignored(sig: i32) {
    if is_ignored_by_the_process(sig) {
        IGNORED_BEFORE_IT_WAS_WANTED.add(sig);
    }
}

pub(crate) fn sigpipe_was_ignored() -> bool {
    IGNORED_BEFORE_IT_WAS_WANTED.has(libc::SIGPIPE)
}

pub(crate) fn start() {
    for sig in 1..=crate::platform::LAST_SIGNAL {
        match unasked(sig) {
            Unasked::StopsOrContinues | Unasked::IsTheSystems | Unasked::Panics => {}
            Unasked::Ends | Unasked::Crashes | Unasked::GoesOn | Unasked::IsProfiling => {
                if may_stay_ignored(sig) && is_ignored_by_the_process(sig) {
                    IGNORED_BEFORE_IT_WAS_WANTED.add(sig);
                    IGNORED.add(sig);
                } else if !crate::platform::stops_threads(sig) {
                    HANDLED.add(sig);
                    crate::platform::handle(sig);
                }
            }
        }
    }
}

pub(crate) fn reset_in_a_child() {
    for sig in 1..=crate::platform::LAST_SIGNAL {
        if HANDLED.has(sig) {
            unsafe { libc::signal(sig, libc::SIG_DFL) };
        } else if crate::platform::stops_threads(sig) && !crate::platform::SIGNALS_OF_THE_C_LIBRARY.contains(&sig) && IGNORED.has(sig) {
            unsafe { libc::signal(sig, libc::SIG_IGN) };
        }
    }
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
    if os_signal_changes(sig) && HANDLED.add(sig) {
        if is_ignored_by_the_process(sig) {
            IGNORED_BEFORE_IT_WAS_WANTED.add(sig);
        } else {
            IGNORED_BEFORE_IT_WAS_WANTED.remove(sig);
        }
        crate::platform::handle(sig);
    }
}

pub fn signal_disable(sig: u32) {
    let Some(sig) = valid(sig) else { return };
    WANTED.remove(sig);
    if may_stay_ignored(sig) && IGNORED_BEFORE_IT_WAS_WANTED.has(sig) {
        HANDLED.remove(sig);
        unsafe { libc::signal(sig, libc::SIG_IGN) };
    }
}

/// Ignores sig.
pub fn signal_ignore(sig: u32) {
    let Some(sig) = valid(sig) else { return };
    WANTED.remove(sig);
    IGNORED.add(sig);
    if os_signal_changes(sig) {
        HANDLED.remove(sig);
        unsafe { libc::signal(sig, libc::SIG_IGN) };
    }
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
