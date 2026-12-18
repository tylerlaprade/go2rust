//! os/signal's runtime hooks: the signal queue gc's runtime keeps
//! (runtime/sigqueue.go). A caught signal's handler marks it pending and
//! wakes signal_recv, which os/signal's delivery goroutine calls in a
//! loop; a signal's disposition is the process's, set with signal(2).

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
    fn sigaction(signum: i32, act: *const u8, old: *mut u8) -> i32;
    fn eventfd(initval: u32, flags: i32) -> i32;
    fn read(fd: i32, buf: *mut c_void, n: usize) -> isize;
    fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
}

const SIG_DFL: usize = 0;
const SIG_IGN: usize = 1;
const EFD_CLOEXEC: i32 = 0o2000000;
/// The signals a mask holds: 1 to 64.
const NSIG: u32 = 65;

/// Caught signals not yet received, bit s for signal s.
static PENDING: AtomicU64 = AtomicU64::new(0);
/// Signals os/signal ignores (signal_ignore).
static IGNORED: AtomicU64 = AtomicU64::new(0);
/// Whether signal_recv has returned a signal that os/signal is still
/// delivering: it is idle again when it next asks for one.
static DELIVERING: AtomicBool = AtomicBool::new(false);

/// The eventfd the handler writes to, made before any signal is caught.
fn wake() -> i32 {
    static FD: OnceLock<i32> = OnceLock::new();
    *FD.get_or_init(|| {
        let fd = unsafe { eventfd(0, EFD_CLOEXEC) };
        if fd < 0 {
            super::fatal(&crate::string::GoString::from_str("os/signal: no eventfd for the signal queue"));
        }
        fd
    })
}

/// The handler of a caught signal: async-signal-safe, an atomic and a
/// write(2).
extern "C" fn caught(sig: i32) {
    PENDING.fetch_or(1u64 << (sig as u32 % 64), Ordering::SeqCst);
    let one: u64 = 1;
    unsafe { write(wake(), std::ptr::from_ref(&one).cast(), 8) };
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
    unsafe { signal(sig as i32, caught as extern "C" fn(i32) as usize) };
}

/// Gives sig its default disposition again.
pub fn signal_disable(sig: u32) {
    if valid(sig) {
        unsafe { signal(sig as i32, SIG_DFL) };
    }
}

/// Ignores sig.
pub fn signal_ignore(sig: u32) {
    if valid(sig) {
        IGNORED.fetch_or(1u64 << (sig % 64), Ordering::SeqCst);
        unsafe { signal(sig as i32, SIG_IGN) };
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
    // struct sigaction: the handler is its first word.
    let mut old = [0u8; 256];
    unsafe { sigaction(sig as i32, std::ptr::null(), old.as_mut_ptr()) == 0 && usize::from_ne_bytes(old[..8].try_into().unwrap()) == SIG_IGN }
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
        let mut n = 0u64;
        unsafe { read(wake(), std::ptr::from_mut(&mut n).cast(), 8) };
    }
}

/// Waits until os/signal has delivered the signals it received: Stop
/// returns after them.
pub fn signalWaitUntilIdle() {
    while DELIVERING.load(Ordering::SeqCst) || PENDING.load(Ordering::SeqCst) != 0 {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}
