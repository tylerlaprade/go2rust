//! internal/poll's runtime hooks: the network poller. Every goroutine is
//! a thread, so a goroutine that waits for a descriptor waits in poll(2)
//! on it, with its deadline as the timeout, and on an eventfd of its
//! mode's that closing the descriptor or changing that deadline writes
//! to. internal/poll lets one reader and one writer wait at a time.
//!
//! As with gc's epoll, a regular file or a directory cannot be
//! registered (EPERM), and internal/poll keeps it in blocking mode.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use crate::mem::Ptr;

pub fn runtime_Semacquire(sema: Ptr<u32>) {
    super::sync::semacquire(&sema)
}
pub fn runtime_Semrelease(sema: Ptr<u32>) {
    super::sync::semrelease(&sema)
}

pub fn runtime_pollServerInit() {}

pub fn runtimeNano() -> i64 {
    super::nanotime()
}

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

#[repr(C)]
struct Stat {
    // struct stat on linux/amd64: st_mode is at offset 24.
    _dev: u64,
    _ino: u64,
    _nlink: u64,
    mode: u32,
    _rest: [u8; 116],
}

extern "C" {
    fn poll(fds: *mut PollFd, n: u64, timeout: i32) -> i32;
    fn eventfd(initval: u32, flags: i32) -> i32;
    fn fstat(fd: i32, buf: *mut Stat) -> i32;
    fn read(fd: i32, buf: *mut c_void, n: usize) -> isize;
    fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
    fn close(fd: i32) -> i32;
}

const POLLIN: i16 = 0x1;
const POLLOUT: i16 = 0x4;
const EFD_CLOEXEC: i32 = 0o2000000;
const EFD_NONBLOCK: i32 = 0o4000;
const S_IFMT: u32 = 0o170000;
const S_IFREG: u32 = 0o100000;
const S_IFDIR: u32 = 0o040000;
const EPERM: isize = 1;

// internal/poll's pollErr results.
const POLL_NO_ERROR: isize = 0;
const POLL_ERR_CLOSING: isize = 1;
const POLL_ERR_TIMEOUT: isize = 2;

/// A registered descriptor: its closing state, its read and write
/// deadlines on nanotime's clock (0 for none, -1 for past), and the
/// eventfds that wake its reader and its writer to look at them again.
struct PollDesc {
    fd: i32,
    rwake: i32,
    wwake: i32,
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

    fn wake(&self, mode: isize) -> i32 {
        if mode == b'w' as isize {
            self.wwake
        } else {
            self.rwake
        }
    }

    fn wake_waiter(&self, mode: isize) {
        let one: u64 = 1;
        unsafe { write(self.wake(mode), std::ptr::from_ref(&one).cast(), 8) };
    }
}

/// Registers fd. A regular file or a directory is refused with EPERM,
/// as epoll refuses it.
pub fn runtime_pollOpen(fd: usize) -> (usize, isize) {
    let mut st: Stat = unsafe { std::mem::zeroed() };
    if unsafe { fstat(fd as i32, &mut st) } == 0 {
        let kind = st.mode & S_IFMT;
        if kind == S_IFREG || kind == S_IFDIR {
            return (0, EPERM);
        }
    }
    let (rwake, wwake) = unsafe { (eventfd(0, EFD_CLOEXEC | EFD_NONBLOCK), eventfd(0, EFD_CLOEXEC | EFD_NONBLOCK)) };
    if rwake < 0 || wwake < 0 {
        let e = std::io::Error::last_os_error().raw_os_error().unwrap_or(EPERM as i32);
        unsafe {
            close(rwake);
            close(wwake);
        }
        return (0, e as isize);
    }
    let pd = Box::new(PollDesc { fd: fd as i32, rwake, wwake, closing: AtomicBool::new(false), rd: AtomicI64::new(0), wd: AtomicI64::new(0) });
    (Box::into_raw(pd) as usize, 0)
}

pub fn runtime_pollClose(ctx: usize) {
    let pd = unsafe { Box::from_raw(ctx as *mut PollDesc) };
    unsafe {
        close(pd.rwake);
        close(pd.wwake);
    }
}

/// Waits until the descriptor is ready for mode ('r' or 'w'), it is
/// closing, or the mode's deadline passes.
pub fn runtime_pollWait(ctx: usize, mode: isize) -> isize {
    let pd = desc(ctx);
    loop {
        let why = pd.check(mode);
        if why != POLL_NO_ERROR {
            return why;
        }
        let d = pd.deadline(mode);
        let timeout = if d > 0 { ((d - super::nanotime()).max(0) + 999_999) / 1_000_000 } else { -1 };
        let events = if mode == b'w' as isize { POLLOUT } else { POLLIN };
        let wake = pd.wake(mode);
        let mut fds = [PollFd { fd: pd.fd, events, revents: 0 }, PollFd { fd: wake, events: POLLIN, revents: 0 }];
        let n = unsafe { poll(fds.as_mut_ptr(), 2, timeout.min(i32::MAX as i64) as i32) };
        if n < 0 {
            // EINTR: look again.
            continue;
        }
        if fds[1].revents != 0 {
            // Closing, which stays written, or a new deadline.
            if !pd.closing.load(Ordering::SeqCst) {
                let mut buf = 0u64;
                unsafe { read(wake, std::ptr::from_mut(&mut buf).cast(), 8) };
            }
            continue;
        }
        if fds[0].revents != 0 {
            // Ready, or an error or hangup, which the operation reports.
            return POLL_NO_ERROR;
        }
    }
}

pub fn runtime_pollWaitCanceled(_ctx: usize, _mode: isize) {
    // Windows only.
}

pub fn runtime_pollReset(ctx: usize, mode: isize) -> isize {
    desc(ctx).check(mode)
}

/// Sets the deadline of mode ('r', 'w' or both): d nanoseconds from now,
/// none for 0, past for a negative d.
pub fn runtime_pollSetDeadline(ctx: usize, d: i64, mode: isize) {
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
pub fn runtime_pollUnblock(ctx: usize) {
    let pd = desc(ctx);
    pd.closing.store(true, Ordering::SeqCst);
    pd.wake_waiter(b'r' as isize);
    pd.wake_waiter(b'w' as isize);
}

pub fn runtime_isPollServerDescriptor(_fd: usize) -> bool {
    false
}
