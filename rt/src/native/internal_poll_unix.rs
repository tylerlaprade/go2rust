//! internal/poll's runtime hooks: the network poller. Every goroutine is
//! a thread, so a goroutine that waits for a descriptor waits in poll(2)
//! on it, with its deadline as the timeout, and on a pipe of its mode's
//! (super::Wake) that closing the descriptor or changing that deadline
//! writes to. internal/poll lets one reader and one writer wait at a
//! time.
//!
//! As with gc's epoll, a regular file or a directory cannot be
//! registered (EPERM), and internal/poll keeps it in blocking mode.

use crate::types::Uintptr;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Mutex, MutexGuard};

use crate::platform::Wake;
use super::internal_poll::{POLL_ERR_CLOSING, POLL_ERR_TIMEOUT, POLL_NO_ERROR};

pub fn runtime_pollServerInit() {}

struct PollDesc {
    fd: i32,
    rwake: Mutex<Option<Wake>>,
    wwake: Mutex<Option<Wake>>,
    closing: AtomicBool,
    rd: AtomicI64,
    wd: AtomicI64,
}

fn desc(ctx: usize) -> &'static PollDesc {
    // ctx is a PollDesc that runtime_pollOpen leaked; runtime_pollClose
    // frees it, after the last use of the descriptor.
    unsafe { &*(ctx as *const PollDesc) }
}

impl PollDesc {
    fn deadline(&self, mode: isize) -> i64 {
        if mode == b'w' as isize {
            self.wd.load(Ordering::SeqCst)
        } else {
            self.rd.load(Ordering::SeqCst)
        }
    }

    /// Why an operation in this mode cannot go on now, or 0.
    fn check(&self, mode: isize) -> isize {
        if self.closing.load(Ordering::SeqCst) {
            return POLL_ERR_CLOSING;
        }
        let d = self.deadline(mode);
        if d < 0 || (d > 0 && super::nanotime() >= d) {
            return POLL_ERR_TIMEOUT;
        }
        POLL_NO_ERROR
    }

    fn waker(&self, mode: isize) -> MutexGuard<'_, Option<Wake>> {
        let wake = if mode == b'w' as isize { &self.wwake } else { &self.rwake };
        wake.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wake_fd(&self, mode: isize) -> i32 {
        self.waker(mode)
            .get_or_insert_with(|| Wake::new().unwrap_or_else(|e| super::fatal(&crate::string::GoString::from_str(&format!("internal/poll: no pipe to wake a waiter: {e}")))))
            .fd()
    }

    fn wake_waiter(&self, mode: isize) {
        if let Some(wake) = &*self.waker(mode) {
            wake.wake();
        }
    }
}

/// Registers fd. A regular file or a directory is refused with EPERM,
/// as epoll refuses it.
pub fn runtime_pollOpen(Uintptr(fd): Uintptr) -> (Uintptr, isize) {
    let mut st = std::mem::MaybeUninit::<libc::stat>::uninit();
    if unsafe { libc::fstat(fd as i32, st.as_mut_ptr()) } == 0 {
        let kind = unsafe { st.assume_init() }.st_mode & libc::S_IFMT;
        if kind == libc::S_IFREG || kind == libc::S_IFDIR {
            return (Uintptr(0), libc::EPERM as isize);
        }
    }
    let pd = Box::new(PollDesc { fd: fd as i32, rwake: Mutex::new(None), wwake: Mutex::new(None), closing: AtomicBool::new(false), rd: AtomicI64::new(0), wd: AtomicI64::new(0) });
    (Uintptr(Box::into_raw(pd) as usize), 0)
}

pub fn runtime_pollClose(Uintptr(ctx): Uintptr) {
    drop(unsafe { Box::from_raw(ctx as *mut PollDesc) });
}

/// Waits until the descriptor is ready for mode ('r' or 'w'), it is
/// closing, or the mode's deadline passes.
pub fn runtime_pollWait(ctx: Uintptr, mode: isize) -> isize {
    wait(ctx, mode, 0)
}

pub fn runtime_pollWaitWriteTimeout(ctx: Uintptr, timeout: i64) -> isize {
    wait(ctx, b'w' as isize, super::nanotime().saturating_add(timeout))
}

fn wait(Uintptr(ctx): Uintptr, mode: isize, retry: i64) -> isize {
    let pd = desc(ctx);
    let wake = pd.wake_fd(mode);
    loop {
        let why = pd.check(mode);
        if why != POLL_NO_ERROR {
            return why;
        }
        if retry > 0 && super::nanotime() >= retry {
            return POLL_NO_ERROR;
        }
        let d = [pd.deadline(mode), retry].into_iter().filter(|&at| at > 0).min().unwrap_or(0);
        let timeout = if d > 0 { ((d - super::nanotime()).max(0) + 999_999) / 1_000_000 } else { -1 };
        let events = if mode == b'w' as isize { libc::POLLOUT } else { libc::POLLIN };
        let mut fds = [libc::pollfd { fd: pd.fd, events, revents: 0 }, libc::pollfd { fd: wake, events: libc::POLLIN, revents: 0 }];
        let n = unsafe { libc::poll(fds.as_mut_ptr(), 2, timeout.min(i32::MAX as i64) as i32) };
        if n < 0 {
            // EINTR: look again.
            continue;
        }
        if fds[1].revents != 0 {
            // Closing, which stays written, or a new deadline.
            if !pd.closing.load(Ordering::SeqCst) {
                if let Some(wake) = &*pd.waker(mode) {
                    wake.wait();
                }
            }
            continue;
        }
        if fds[0].revents != 0 {
            // Ready, or an error or hangup, which the operation reports.
            return POLL_NO_ERROR;
        }
    }
}

pub fn runtime_pollWaitCanceled(_ctx: Uintptr, _mode: isize) {
    // Windows only.
}

pub fn runtime_pollReset(Uintptr(ctx): Uintptr, mode: isize) -> isize {
    desc(ctx).check(mode)
}

/// Sets the deadline of mode ('r', 'w' or both): d nanoseconds from now,
/// none for 0, past for a negative d.
pub fn runtime_pollSetDeadline(Uintptr(ctx): Uintptr, d: i64, mode: isize) {
    let pd = desc(ctx);
    let at = if d > 0 { super::nanotime().saturating_add(d) } else { d.min(0).max(-1) };
    if mode == b'r' as isize || mode == (b'r' + b'w') as isize {
        pd.rd.store(at, Ordering::SeqCst);
        pd.wake_waiter(b'r' as isize);
    }
    if mode == b'w' as isize || mode == (b'r' + b'w') as isize {
        pd.wd.store(at, Ordering::SeqCst);
        pd.wake_waiter(b'w' as isize);
    }
}

/// The descriptor is closing: its waiters stop waiting.
pub fn runtime_pollUnblock(Uintptr(ctx): Uintptr) {
    let pd = desc(ctx);
    pd.closing.store(true, Ordering::SeqCst);
    pd.wake_waiter(b'r' as isize);
    pd.wake_waiter(b'w' as isize);
}

pub fn runtime_isPollServerDescriptor(_fd: Uintptr) -> bool {
    false
}
