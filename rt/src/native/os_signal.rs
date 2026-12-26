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

/// The handler of a caught signal: async-signal-safe, an atomic and a
/// write(2).
extern "C" fn caught(sig: i32) {
    let errno = crate::platform::errno_of_this_thread();
    let interrupted = unsafe { *errno };
    PENDING.fetch_or(1u64 << (sig as u32 % 64), Ordering::SeqCst);
    wake().wake();
    unsafe { *errno = interrupted };
}

pub(crate) fn takes(sig: i32) -> bool {
    let bit = 1u64 << (sig as u32 % 64);
    if WANTED.load(Ordering::SeqCst) & bit != 0 {
        caught(sig);
        return true;
    }
    IGNORED.load(Ordering::SeqCst) & bit != 0
}

fn dispose(sig: u32, to: libc::sighandler_t) {
    if !crate::platform::keeps_its_handler(sig as i32) {
        unsafe { libc::signal(sig as i32, to) };
    }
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
    dispose(sig, caught as extern "C" fn(i32) as usize);
}

/// Gives sig its default disposition again.
pub fn signal_disable(sig: u32) {
    if valid(sig) {
        WANTED.fetch_and(!(1u64 << (sig % 64)), Ordering::SeqCst);
        dispose(sig, libc::SIG_DFL);
    }
}

/// Ignores sig.
pub fn signal_ignore(sig: u32) {
    if valid(sig) {
        WANTED.fetch_and(!(1u64 << (sig % 64)), Ordering::SeqCst);
        IGNORED.fetch_or(1u64 << (sig % 64), Ordering::SeqCst);
        dispose(sig, libc::SIG_IGN);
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
    let mut old = std::mem::MaybeUninit::<libc::sigaction>::uninit();
    unsafe { libc::sigaction(sig as i32, std::ptr::null(), old.as_mut_ptr()) == 0 && old.assume_init().sa_sigaction == libc::SIG_IGN }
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
