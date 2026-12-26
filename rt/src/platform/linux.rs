use std::ffi::c_int;
use std::ops::Range;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

pub const GOOS: &str = "linux";
unsafe extern "C" {
    fn GC_set_suspend_signal(signal: c_int);
    fn GC_set_thr_restart_signal(signal: c_int);
    fn GC_get_suspend_signal() -> c_int;
    fn GC_get_thr_restart_signal() -> c_int;
}

fn collector_s_signals() -> [c_int; 2] {
    [libc::SIGRTMIN(), libc::SIGRTMAX()]
}

#[used]
#[unsafe(link_section = ".init_array")]
static BEFORE_ANYTHING_ALLOCATES: extern "C" fn() = before_rust_s_startup;

extern "C" fn before_rust_s_startup() {
    crate::native::os_signal::remember_if_ignored(libc::SIGPIPE);
    choose_the_collector_s_signals();
}

fn choose_the_collector_s_signals() {
    let [suspend, restart] = collector_s_signals();
    unsafe {
        GC_set_suspend_signal(suspend);
        GC_set_thr_restart_signal(restart);
    }
}

type CollectorHandler = extern "C" fn(c_int, *mut libc::siginfo_t, *mut std::ffi::c_void);

static COLLECTOR_HANDLERS: std::sync::OnceLock<[(c_int, CollectorHandler); 2]> = std::sync::OnceLock::new();

fn collector_handler(signal: c_int) -> Option<CollectorHandler> {
    COLLECTOR_HANDLERS.get()?.iter().find(|(s, _)| *s == signal).map(|(_, handler)| *handler)
}

pub(crate) fn stops_threads(signal: c_int) -> bool {
    collector_handler(signal).is_some()
}

pub(crate) fn share_the_collector_s_signals() {
    assert_eq!(unsafe { [GC_get_suspend_signal(), GC_get_thr_restart_signal()] }, collector_s_signals(), "go2rust: the collector started before its signals were chosen");
    let installed = |signal| unsafe {
        let mut action = std::mem::MaybeUninit::<libc::sigaction>::uninit();
        assert_eq!(libc::sigaction(signal, std::ptr::null(), action.as_mut_ptr()), 0);
        (signal, action.assume_init())
    };
    let actions = collector_s_signals().map(installed);
    COLLECTOR_HANDLERS.get_or_init(|| actions.map(|(signal, action)| (signal, unsafe { std::mem::transmute::<usize, CollectorHandler>(action.sa_sigaction) })));
    for (signal, mut action) in actions {
        action.sa_flags |= libc::SA_SIGINFO;
        action.sa_sigaction = stop_or_notify as CollectorHandler as usize;
        assert_eq!(unsafe { libc::sigaction(signal, &action, std::ptr::null_mut()) }, 0);
    }
}

extern "C" fn stop_or_notify(signal: c_int, info: *mut libc::siginfo_t, interrupted: *mut std::ffi::c_void) {
    let from_this_process = unsafe { (*info).si_code == libc::SI_TKILL && (*info).si_pid() == libc::getpid() };
    match collector_handler(signal) {
        Some(handler) if from_this_process => handler(signal, info, interrupted),
        _ if SIGNALS_OF_THE_C_LIBRARY.contains(&signal) => super::end_with(signal),
        _ => {
            crate::native::os_signal::takes(signal);
        }
    }
}

pub(crate) fn errno_of_this_thread() -> *mut c_int {
    unsafe { libc::__errno_location() }
}

pub(crate) const LAST_SIGNAL: c_int = 64;
pub(crate) const DIVIDED_BY_ZERO: c_int = 1;
pub(crate) const OVERFLOWED: c_int = 2;
pub(crate) const SIGNALS_OF_THE_C_LIBRARY: std::ops::RangeInclusive<c_int> = 32..=34;
pub(crate) const ANOTHER_SIGNAL_THAT_CRASHES: c_int = libc::SIGSTKFLT;
pub(crate) const NAME_OF_THAT_SIGNAL: &str = "SIGSTKFLT: stack fault";
pub(crate) const SIGPIPE_REACHES_THE_PROGRAM: bool = true;

pub(crate) fn a_sent_fault_reaches_the_program(_signal: c_int) -> bool {
    true
}

pub(crate) unsafe fn was_sent(info: &libc::siginfo_t, _interrupted: *const std::ffi::c_void) -> bool {
    matches!(info.si_code, libc::SI_USER | libc::SI_TKILL)
}

pub const NIL_POINTER_SIGNAL: &str = "SIGSEGV: segmentation violation code=0x1";
pub(crate) const PAGES_UNUSED: c_int = libc::MADV_DONTNEED;

pub(crate) unsafe fn stack_pointer_a_signal_found_no_room_at(fault: &libc::siginfo_t, interrupted: *const libc::c_void) -> Option<*const u8> {
    if fault.si_code != libc::SI_KERNEL {
        return None;
    }
    let registers = unsafe { &(*interrupted.cast::<libc::ucontext_t>()).uc_mcontext };
    #[cfg(target_arch = "x86_64")]
    let sp = registers.gregs[libc::REG_RSP as usize] as usize;
    #[cfg(target_arch = "aarch64")]
    let sp = registers.sp as usize;
    Some(sp as *const u8)
}

pub(crate) unsafe fn registers(interrupted: *mut std::ffi::c_void) -> super::Registers {
    let registers = unsafe { &mut (*interrupted.cast::<libc::ucontext_t>()).uc_mcontext };
    #[cfg(target_arch = "x86_64")]
    return super::Registers { pc: (&raw mut registers.gregs[libc::REG_RIP as usize]).cast(), sp: (&raw mut registers.gregs[libc::REG_RSP as usize]).cast(), lr: 0, fp: registers.gregs[libc::REG_RBP as usize] as usize };
    #[cfg(target_arch = "aarch64")]
    return super::Registers { pc: (&raw mut registers.pc).cast(), sp: (&raw mut registers.sp).cast(), lr: registers.regs[30] as usize, fp: registers.regs[29] as usize };
}

pub(crate) struct Alarm(std::sync::Condvar);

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

pub(crate) fn after_thread_locals_drop(f: extern "C" fn()) {
    static KEY: std::sync::OnceLock<libc::pthread_key_t> = std::sync::OnceLock::new();
    this_thread! {
        static OTHER_KEYS_DROPPED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    extern "C" fn call(f: *mut libc::c_void) {
        if OTHER_KEYS_DROPPED.with(|d| d.replace(true)) {
            unsafe { std::mem::transmute::<*mut libc::c_void, extern "C" fn()>(f)() }
        } else {
            set(f);
        }
    }
    fn set(f: *mut libc::c_void) {
        let key = *KEY.get_or_init(|| {
            let mut key = 0;
            let err = unsafe { libc::pthread_key_create(&mut key, Some(call)) };
            assert!(err == 0, "go2rust: cannot learn when a thread ends: error {err}");
            key
        });
        let err = unsafe { libc::pthread_setspecific(key, f) };
        assert!(err == 0, "go2rust: cannot learn when this thread ends: error {err}");
    }
    set(f as *mut libc::c_void);
}

pub(crate) fn this_thread_can_be_stopped() {}

pub(crate) fn this_thread_ends() {}

pub(crate) fn each_vector_register_of_stopped_threads(_: &mut dyn FnMut(*mut u8, *mut u8)) {}
