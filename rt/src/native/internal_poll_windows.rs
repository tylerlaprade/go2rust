use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::{GetLastError, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::IO::{CreateIoCompletionPort, GetQueuedCompletionStatus, OVERLAPPED};
use windows_sys::Win32::System::Threading::INFINITE;
use super::internal_poll::{POLL_ERR_CLOSING, POLL_ERR_TIMEOUT, POLL_NO_ERROR};
use crate::sched;
use crate::func::Func;
use crate::go::GoUnder;
use crate::types::Uintptr;

#[repr(C)]
struct Operation {
    overlapped: OVERLAPPED,
    ctx: usize,
    mode: i32,
}

#[derive(Default)]
struct Direction {
    ready: AtomicBool,
    deadline: AtomicI64,
}

impl Direction {
    fn key(&self) -> usize {
        self as *const Self as usize
    }
}

#[derive(Default)]
struct PollDesc {
    read: Direction,
    write: Direction,
    closing: AtomicBool,
}

const READ: isize = b'r' as isize;
const WRITE: isize = b'w' as isize;
const BOTH: isize = READ + WRITE;

impl PollDesc {
    fn direction(&self, mode: isize) -> &Direction {
        match mode {
            READ => &self.read,
            WRITE => &self.write,
            _ => panic!("go2rust: invalid poll direction {mode}"),
        }
    }

    fn check(&self, dir: &Direction) -> isize {
        if self.closing.load(Ordering::Acquire) {
            return POLL_ERR_CLOSING;
        }
        let d = dir.deadline.load(Ordering::Acquire);
        if d != 0 && d <= super::nanotime() {
            return POLL_ERR_TIMEOUT;
        }
        POLL_NO_ERROR
    }

    fn wait(&self, mode: isize, canceled: bool, retry: i64) -> isize {
        let dir = self.direction(mode);
        sched::sleeping(1);
        let mut g = sched::lock();
        let result = loop {
            if dir.ready.swap(false, Ordering::AcqRel) {
                break POLL_NO_ERROR;
            }
            if !canceled {
                let status = self.check(dir);
                if status != POLL_NO_ERROR {
                    break status;
                }
                if retry > 0 && super::nanotime() >= retry {
                    break POLL_NO_ERROR;
                }
                for at in [dir.deadline.load(Ordering::Acquire), retry] {
                    if at > 0 {
                        sched::wake_at(&mut g, at, dir.key());
                    }
                }
            }
            g = sched::wait_on(g, dir.key());
        };
        drop(g);
        sched::sleeping(-1);
        result
    }
}

fn desc(ctx: usize) -> &'static PollDesc {
    unsafe { &*(ctx as *const PollDesc) }
}

static PORT: OnceLock<usize> = OnceLock::new();

fn completions(port: usize) {
    loop {
        let (mut n, mut key, mut overlapped) = (0, 0, null_mut());
        unsafe {
            GetQueuedCompletionStatus(port as HANDLE, &mut n, &mut key, &mut overlapped, INFINITE);
            if overlapped.is_null() {
                super::fatal(&crate::string::GoString::lit("Windows completion port failed"));
            }
            let op = overlapped.cast::<Operation>();
            if (*op).ctx != key {
                continue;
            }
            let mut g = sched::lock();
            let dir = desc(key).direction((*op).mode as isize);
            dir.ready.store(true, Ordering::Release);
            sched::notify_key(&mut g, dir.key());
        }
    }
}

pub fn runtime_pollServerInit() {
    PORT.get_or_init(|| {
        let port = unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, null_mut(), 0, u32::MAX) };
        assert!(!port.is_null(), "go2rust: {}", std::io::Error::last_os_error());
        let port = port as usize;
        crate::gc::spawn(1 << 20, move || completions(port)).detach();
        port
    });
}

pub fn runtime_pollOpen(Uintptr(fd): Uintptr) -> (Uintptr, isize) {
    let port = *PORT.get().expect("go2rust: uninitialized completion port");
    let pd = Box::<PollDesc>::default();
    let ctx = &*pd as *const PollDesc as usize;
    if unsafe { CreateIoCompletionPort(fd as HANDLE, port as HANDLE, ctx, 0) }.is_null() {
        return (Uintptr(0), unsafe { GetLastError() } as isize);
    }
    (Uintptr(Box::into_raw(pd) as usize), 0)
}

pub fn runtime_pollClose(Uintptr(ctx): Uintptr) {
    drop(unsafe { Box::from_raw(ctx as *mut PollDesc) });
}

pub fn runtime_pollWait(Uintptr(ctx): Uintptr, mode: isize) -> isize {
    desc(ctx).wait(mode, false, 0)
}

pub fn runtime_pollWaitWriteTimeout(Uintptr(ctx): Uintptr, timeout: i64) -> isize {
    desc(ctx).wait(WRITE, false, super::nanotime().saturating_add(timeout))
}

pub fn runtime_pollWaitCanceled(Uintptr(ctx): Uintptr, mode: isize) {
    desc(ctx).wait(mode, true, 0);
}

pub fn runtime_pollReset(Uintptr(ctx): Uintptr, mode: isize) -> isize {
    let pd = desc(ctx);
    pd.check(pd.direction(mode))
}

pub fn runtime_pollSetDeadline(Uintptr(ctx): Uintptr, d: i64, mode: isize) {
    let pd = desc(ctx);
    let at = if d > 0 { super::nanotime().saturating_add(d) } else { d };
    let mut g = sched::lock();
    for m in [READ, WRITE] {
        if mode == m || mode == BOTH {
            let dir = pd.direction(m);
            dir.deadline.store(at, Ordering::Release);
            sched::notify_key(&mut g, dir.key());
        }
    }
}

pub fn runtime_pollUnblock(Uintptr(ctx): Uintptr) {
    let pd = desc(ctx);
    let mut g = sched::lock();
    pd.closing.store(true, Ordering::Release);
    sched::notify_key(&mut g, pd.read.key());
    sched::notify_key(&mut g, pd.write.key());
}

pub fn runtime_isPollServerDescriptor(Uintptr(fd): Uintptr) -> bool {
    PORT.get() == Some(&fd)
}

pub fn runtime_startThread(run: Func<dyn Fn() + Send + Sync>) {
    sched::spawn_on_its_own_thread(move || run.get()());
}

pub fn runtime_threadHandle<Handle: GoUnder<Under = Uintptr>>() -> Handle {
    Handle::wrap(Uintptr(crate::platform::thread_handle() as usize))
}
