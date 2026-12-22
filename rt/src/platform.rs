//! Where the systems translated programs run on, macOS and Linux, differ
//! below what std and libc already cover.

use std::ffi::c_int;
use std::ops::Range;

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
pub(crate) fn wake_this_thread_on_time() {}
#[cfg(target_os = "macos")]
pub(crate) fn wake_this_thread_on_time() {
    const LATENCY_QOS_TIER_0: libc::integer_t = 0xFF << 16 | 1;
    let mut policy = libc::thread_latency_qos_policy { thread_latency_qos_tier: LATENCY_QOS_TIER_0 };
    unsafe {
        libc::thread_policy_set(
            libc::pthread_mach_thread_np(libc::pthread_self()),
            libc::THREAD_LATENCY_QOS_POLICY as libc::thread_policy_flavor_t,
            std::ptr::addr_of_mut!(policy) as libc::thread_policy_t,
            libc::THREAD_LATENCY_QOS_POLICY_COUNT,
        );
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
