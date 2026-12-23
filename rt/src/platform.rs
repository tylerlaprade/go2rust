//! Where the systems translated programs run on, macOS and Linux, differ
//! below what std and libc already cover.

use std::ffi::c_int;
use std::ops::Range;
#[cfg(target_os = "macos")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

#[macro_export]
macro_rules! linked_entries {
    ($section:literal, $name:ident: [$t:ty; $n:expr] = $entries:expr) => {
        #[used]
        #[cfg_attr(target_os = "linux", link_section = $section)]
        #[cfg_attr(target_os = "macos", link_section = concat!("__DATA,", $section))]
        static $name: [$t; $n] = $entries;
    };
}

macro_rules! linked_slice {
    ($section:literal, $t:ty) => {{
        extern "C" {
            #[cfg_attr(target_os = "linux", link_name = concat!("__start_", $section))]
            #[cfg_attr(target_os = "macos", link_name = concat!("\x01section$start$__DATA$", $section))]
            static START: u8;
            #[cfg_attr(target_os = "linux", link_name = concat!("__stop_", $section))]
            #[cfg_attr(target_os = "macos", link_name = concat!("\x01section$end$__DATA$", $section))]
            static STOP: u8;
        }
        // SAFETY: the linker puts every crate's entries between the two
        // symbols, one after another.
        unsafe {
            let start = std::ptr::addr_of!(START) as *const $t;
            let stop = std::ptr::addr_of!(STOP) as *const $t;
            std::slice::from_raw_parts::<'static, $t>(start, stop.offset_from(start) as usize)
        }
    }};
}
pub(crate) use linked_slice;

#[cfg(target_os = "linux")]
pub const GOOS: &str = "linux";
#[cfg(target_os = "macos")]
pub const GOOS: &str = "darwin";

#[cfg(target_arch = "x86_64")]
pub const GOARCH: &str = "amd64";
#[cfg(target_arch = "aarch64")]
pub const GOARCH: &str = "arm64";

#[cfg(target_os = "linux")]
pub(crate) const PAGES_UNUSED: c_int = libc::MADV_DONTNEED;
#[cfg(target_os = "macos")]
pub(crate) const PAGES_UNUSED: c_int = libc::MADV_FREE;

#[cfg(target_os = "linux")]
pub(crate) struct Alarm(std::sync::Condvar);

#[cfg(target_os = "linux")]
impl Alarm {
    pub(crate) const fn new() -> Alarm {
        Alarm(std::sync::Condvar::new())
    }

    pub(crate) fn ring<T>(&self, _: &MutexGuard<T>) {
        self.0.notify_one();
    }

    pub(crate) fn wait<'a, T>(&self, _: &'a Mutex<T>, held: MutexGuard<'a, T>, longest: Option<Duration>) -> MutexGuard<'a, T> {
        match longest {
            Some(d) => self.0.wait_timeout(held, d).unwrap_or_else(|e| e.into_inner()).0,
            None => self.0.wait(held).unwrap_or_else(|e| e.into_inner()),
        }
    }
}

#[cfg(target_os = "macos")]
pub(crate) struct Alarm {
    queue: std::sync::OnceLock<c_int>,
    waiting: AtomicBool,
}

#[cfg(target_os = "macos")]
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

#[cfg(target_os = "macos")]
pub(crate) fn thread_locals_off_stack() -> Option<Range<*mut u8>> {
    const GRANULE: usize = 16;
    const LARGEST: usize = 1 << 24;
    thread_local! {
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

#[cfg(target_os = "linux")]
pub(crate) fn thread_locals_off_stack() -> Option<Range<*mut u8>> {
    use libc::{c_void, dl_phdr_info, size_t};

    /// The executable's TLS segment: its size and alignment.
    unsafe extern "C" fn find_tls(info: *mut dl_phdr_info, _: size_t, data: *mut c_void) -> c_int {
        // SAFETY: dl_iterate_phdr passes valid program headers; the first
        // object it reports is the executable.
        unsafe {
            let info = &*info;
            for i in 0..info.dlpi_phnum as usize {
                let ph = &*info.dlpi_phdr.add(i);
                if ph.p_type == libc::PT_TLS {
                    *(data as *mut (usize, usize)) = (ph.p_memsz as usize, ph.p_align.max(1) as usize);
                }
            }
        }
        1
    }

    if unsafe { libc::getpid() != libc::gettid() } {
        return None;
    }
    let mut seg = (0usize, 1usize);
    unsafe { libc::dl_iterate_phdr(Some(find_tls), &mut seg as *mut (usize, usize) as *mut c_void) };
    let (size, align) = seg;
    if size == 0 {
        return None;
    }
    let span = size.div_ceil(align) * align + align;
    let tp: usize;
    #[cfg(target_arch = "x86_64")]
    unsafe {
        std::arch::asm!("mov {}, fs:0", out(reg) tp, options(nostack, readonly, preserves_flags));
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        std::arch::asm!("mrs {}, tpidr_el0", out(reg) tp, options(nostack, nomem, preserves_flags));
    }
    #[cfg(target_arch = "x86_64")]
    return Some((tp - span) as *mut u8..tp as *mut u8);
    #[cfg(target_arch = "aarch64")]
    return Some(tp as *mut u8..(tp + 16 + span) as *mut u8);
}
