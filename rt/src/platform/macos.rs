use std::ffi::c_int;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

pub const GOOS: &str = "darwin";
pub const NIL_POINTER_SIGNAL: &str = if cfg!(target_arch = "aarch64") {
    "SIGSEGV: segmentation violation code=0x2"
} else {
    "SIGSEGV: segmentation violation code=0x1"
};
pub(crate) const PAGES_UNUSED: c_int = libc::MADV_FREE;

pub(crate) unsafe fn stack_pointer_a_signal_found_no_room_at(_: &libc::siginfo_t, _: *const libc::c_void) -> Option<*const u8> {
    None
}

pub(crate) struct Alarm {
    queue: std::sync::OnceLock<c_int>,
    waiting: AtomicBool,
}

impl Alarm {
    const RUNG: libc::kevent = libc::kevent { ident: 0, filter: libc::EVFILT_USER, flags: 0, fflags: 0, data: 0, udata: std::ptr::null_mut() };

    pub(crate) const fn new() -> Alarm {
        Alarm { queue: std::sync::OnceLock::new(), waiting: AtomicBool::new(false) }
    }

    pub(crate) fn ring<T>(&self, _: &MutexGuard<T>) {
        if self.waiting.swap(false, Ordering::Relaxed) {
            self.kevent(Some(libc::kevent { fflags: libc::NOTE_TRIGGER, ..Self::RUNG }), None, None);
        }
    }

    pub(crate) fn wait<'a, T>(&self, lock: &'a Mutex<T>, held: MutexGuard<'a, T>, longest: Option<Duration>) -> MutexGuard<'a, T> {
        self.waiting.store(true, Ordering::Relaxed);
        drop(held);
        let longest = longest.map(|d| libc::timespec { tv_sec: d.as_secs() as libc::time_t, tv_nsec: d.subsec_nanos().into() });
        let mut rung = Self::RUNG;
        self.kevent(None, Some(&mut rung), longest);
        let held = lock.lock().unwrap_or_else(|e| e.into_inner());
        self.waiting.store(false, Ordering::Relaxed);
        held
    }

    fn queue(&self) -> c_int {
        *self.queue.get_or_init(|| unsafe {
            let low = libc::kqueue();
            let above_the_programs_files = libc::getdtablesize().min(256) / 2;
            let queue = libc::fcntl(low, libc::F_DUPFD_CLOEXEC, above_the_programs_files);
            let added = libc::kevent(queue, &libc::kevent { flags: libc::EV_ADD | libc::EV_CLEAR, ..Self::RUNG }, 1, std::ptr::null_mut(), 0, std::ptr::null());
            if added != 0 {
                Self::fail();
            }
            libc::close(low);
            queue
        })
    }

    fn kevent(&self, change: Option<libc::kevent>, event: Option<&mut libc::kevent>, longest: Option<libc::timespec>) {
        let events = event.is_some() as c_int;
        let n = unsafe {
            libc::kevent(
                self.queue(),
                change.as_ref().map_or(std::ptr::null(), |c| c),
                change.is_some() as c_int,
                event.map_or(std::ptr::null_mut(), |e| e),
                events,
                longest.as_ref().map_or(std::ptr::null(), |t| t),
            )
        };
        if n < 0 && std::io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
            Self::fail();
        }
    }

    fn fail() -> ! {
        let why = std::io::Error::last_os_error();
        crate::print::write_fd(2, format!("fatal error: go2rust: cannot wait for a timer: {why}\n").as_bytes());
        std::process::abort()
    }
}

pub(crate) fn thread_locals_off_stack() -> Option<Range<*mut u8>> {
    const GRANULE: usize = 16;
    const LARGEST: usize = 1 << 24;
    this_thread! {
        static INSIDE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }
    let inside = INSIDE.with(|b| b.as_ptr() as usize) / GRANULE * GRANULE;
    for start in (inside - LARGEST..=inside).rev().step_by(GRANULE) {
        let size = unsafe { libc::malloc_size(start as *const libc::c_void) };
        if size != 0 {
            return Some(start as *mut u8..(start + size) as *mut u8);
        }
    }
    crate::print::write_fd(2, b"fatal error: go2rust: cannot find a thread's thread-local storage\n");
    std::process::abort()
}

pub(crate) fn after_thread_locals_drop(f: extern "C" fn()) {
    extern "C" {
        fn _tlv_atexit(f: extern "C" fn(*mut libc::c_void), arg: *mut libc::c_void);
    }
    extern "C" fn call(f: *mut libc::c_void) {
        unsafe { std::mem::transmute::<*mut libc::c_void, extern "C" fn()>(f)() }
    }
    unsafe { _tlv_atexit(call, f as *mut libc::c_void) }
}
