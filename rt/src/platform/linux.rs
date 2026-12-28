use std::cell::Cell;
use std::ffi::c_int;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

mod cgroup;

pub const GOOS: &str = "linux";

const MOST_PROCESSORS: usize = 64 * 1024;

pub(crate) fn usable_processors() -> isize {
    let mut usable = [0u64; MOST_PROCESSORS / 64];
    let bytes = unsafe { libc::syscall(libc::SYS_sched_getaffinity, 0, size_of_val(&usable), usable.as_mut_ptr()) };
    if bytes < 0 { 1 } else { usable.iter().map(|word| word.count_ones() as isize).sum::<isize>().max(1) }
}

static LIMIT: std::sync::OnceLock<cgroup::Limit> = std::sync::OnceLock::new();

pub(crate) fn limit_on_processors_at_start(followed_later: bool) -> Option<f64> {
    let limit = cgroup::Limit::of_this_process()?;
    let processors = limit.processors();
    if followed_later {
        LIMIT.get_or_init(|| limit);
    }
    processors
}

pub(crate) fn limit_on_processors() -> Option<f64> {
    LIMIT.get()?.processors()
}

unsafe extern "C" {
    fn GC_get_suspend_signal() -> c_int;
    fn GC_set_on_thread_event(told: Option<extern "C" fn(c_int, *mut std::ffi::c_void)>);
    fn GC_get_thr_restart_signal() -> c_int;
    fn GC_get_version() -> std::ffi::c_uint;
}

const RETRIES: &std::ffi::CStr = c"GC_RETRY_SIGNALS";
const FIRST_COLLECTOR_THAT_RETRIES: std::ffi::c_uint = 8 << 16 | 2 << 8;

static TOLD_NOT_TO_RETRY: AtomicBool = AtomicBool::new(false);

fn tell_the_collector_not_to_retry() {
    unsafe {
        if GC_get_version() >= FIRST_COLLECTOR_THAT_RETRIES && libc::getenv(RETRIES.as_ptr()).is_null() {
            assert_eq!(libc::setenv(RETRIES.as_ptr(), c"0".as_ptr(), 0), 0);
            TOLD_NOT_TO_RETRY.store(true, Ordering::Relaxed);
        }
    }
}

fn hide_what_the_collector_was_told() {
    if TOLD_NOT_TO_RETRY.swap(false, Ordering::Relaxed) {
        assert_eq!(unsafe { libc::unsetenv(RETRIES.as_ptr()) }, 0);
    }
}

#[used]
#[unsafe(link_section = ".init_array")]
static BEFORE_ANYTHING_ALLOCATES: extern "C" fn() = before_rust_s_startup;

extern "C" fn before_rust_s_startup() {
    super::mask_at_start();
    super::remember_if_ignored(libc::SIGPIPE);
    tell_the_collector_not_to_retry();
}

this_thread! {
    static BLOCKED: Cell<u64> = const { Cell::new(0) };
    static ARRIVED: Cell<u64> = const { Cell::new(0) };
}

fn bit(signal: c_int) -> u64 {
    1 << (signal - 1)
}

fn collector_s_bits() -> u64 {
    collector_s_signals().into_iter().map(bit).fold(0, |all, one| all | one)
}

fn system_mask(how: c_int, to: Option<u64>) -> Result<u64, usize> {
    let mut before = 0u64;
    let to = to.as_ref().map_or(std::ptr::null(), |mask| mask as *const u64);
    let (r, _) = unsafe { crate::native::internal_runtime_syscall_linux::raw(libc::SYS_rt_sigprocmask as usize, how as usize, to as usize, &mut before as *mut u64 as usize, size_of::<u64>(), 0, 0) };
    if r == 0 { Ok(before) } else { Err(r) }
}

pub(crate) fn mask_without_the_collector_s_signals(mask: u64) -> u64 {
    mask & !collector_s_bits()
}

pub(crate) fn change_mask_as_asked(how: c_int, to: Option<u64>) -> Result<u64, usize> {
    let ours = collector_s_bits();
    let blocked = BLOCKED.get();
    let before = system_mask(how, to.map(mask_without_the_collector_s_signals))? | blocked;
    if let Some(to) = to {
        BLOCKED.set(match how {
            libc::SIG_BLOCK => blocked | to & ours,
            libc::SIG_UNBLOCK => blocked & !to,
            _ => to & ours,
        });
        let arrived = ARRIVED.get() & !BLOCKED.get();
        ARRIVED.set(ARRIVED.get() & !arrived);
        collector_s_signals().into_iter().filter(|s| arrived & bit(*s) != 0).for_each(|s| {
            crate::native::os_signal::takes(s);
        });
    }
    Ok(before)
}

pub(crate) fn change_mask(how: c_int, to: &libc::sigset_t) -> libc::sigset_t {
    let words = (to as *const libc::sigset_t).cast::<u64>();
    let mut before = *to;
    let mask = change_mask_as_asked(how, Some(unsafe { words.read() })).expect("go2rust: a thread's signal mask could not be changed");
    unsafe { (&mut before as *mut libc::sigset_t).cast::<u64>().write(mask) };
    before
}

pub(crate) fn block_what_the_program_blocks() {
    let _ = system_mask(libc::SIG_BLOCK, Some(BLOCKED.get()));
}

pub(crate) fn unblock_the_collector_s_signals() {
    let _ = system_mask(libc::SIG_UNBLOCK, Some(collector_s_bits()));
}

fn collector_s_signals() -> [c_int; 2] {
    unsafe { [GC_get_suspend_signal(), GC_get_thr_restart_signal()] }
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
    hide_what_the_collector_was_told();
    unsafe { GC_set_on_thread_event(Some(a_thread_was_told)) };
    let installed = |signal| unsafe {
        let mut action = std::mem::MaybeUninit::<libc::sigaction>::uninit();
        assert_eq!(libc::sigaction(signal, std::ptr::null(), action.as_mut_ptr()), 0);
        (signal, action.assume_init())
    };
    let actions = collector_s_signals().map(installed);
    COLLECTOR_HANDLERS.get_or_init(|| actions.map(|(signal, action)| (signal, unsafe { std::mem::transmute::<usize, CollectorHandler>(action.sa_sigaction) })));
    for (signal, mut action) in actions {
        action.sa_flags |= libc::SA_SIGINFO;
        if counts_untouched_memory() {
            action.sa_flags |= libc::SA_ONSTACK;
        }
        action.sa_sigaction = stop_or_notify as CollectorHandler as usize;
        assert_eq!(unsafe { libc::sigaction(signal, &action, std::ptr::null_mut()) }, 0);
    }
}

struct StoppableThread {
    id: AtomicUsize,
    told_to_stop: AtomicBool,
    awaits_another_signal: AtomicBool,
    restart_is_due: Cell<bool>,
    next: Cell<*const StoppableThread>,
}

this_thread! {
    static STOPPABLE: StoppableThread = const {
        StoppableThread { id: AtomicUsize::new(0), told_to_stop: AtomicBool::new(false), awaits_another_signal: AtomicBool::new(false), restart_is_due: Cell::new(false), next: Cell::new(std::ptr::null()) }
    };
}

static STOPPABLE_THREADS: AtomicPtr<StoppableThread> = AtomicPtr::new(std::ptr::null_mut());
static STOPPING_THREAD: AtomicUsize = AtomicUsize::new(0);

fn this_thread_s_id() -> usize {
    unsafe { libc::pthread_self() as usize }
}

fn stoppable_threads() -> impl Iterator<Item = &'static StoppableThread> {
    let first = unsafe { STOPPABLE_THREADS.load(Ordering::Relaxed).as_ref() };
    std::iter::successors(first, |thread| unsafe { thread.next.get().as_ref() })
}

impl StoppableThread {
    fn takes_its_order_to_stop(&self) -> bool {
        self.told_to_stop.swap(false, Ordering::SeqCst)
    }

    fn may_be_told_after_its_signal(&self) -> bool {
        let stopping = STOPPING_THREAD.load(Ordering::SeqCst);
        stopping != 0 && stopping != this_thread_s_id()
    }

    fn is_to_stop(&self) -> bool {
        self.takes_its_order_to_stop()
            || self.may_be_told_after_its_signal() && {
                self.awaits_another_signal.store(true, Ordering::SeqCst);
                self.takes_its_order_to_stop()
            }
    }
}

extern "C" fn a_thread_was_told(event: c_int, thread: *mut std::ffi::c_void) {
    const THREAD_SUSPENDED: c_int = 10;
    if event != THREAD_SUSPENDED {
        return;
    }
    if let Some(told) = stoppable_threads().find(|t| t.id.load(Ordering::Relaxed) == thread as usize) {
        told.told_to_stop.store(true, Ordering::SeqCst);
        if told.awaits_another_signal.swap(false, Ordering::SeqCst) {
            unsafe { libc::pthread_kill(thread as libc::pthread_t, GC_get_suspend_signal()) };
        }
    }
}

pub(crate) fn this_thread_stops_the_others() {
    STOPPING_THREAD.store(this_thread_s_id(), Ordering::SeqCst);
}

pub(crate) fn the_others_may_run_again() {
    STOPPING_THREAD.store(0, Ordering::SeqCst);
}

enum Sender {
    ThisProcess,
    Outside,
    Unnamed,
}

unsafe fn sender(info: *const libc::siginfo_t) -> Sender {
    match unsafe { ((*info).si_code, (*info).si_pid()) } {
        (libc::SI_TKILL, pid) if pid == unsafe { libc::getpid() } => Sender::ThisProcess,
        (libc::SI_USER, 0) => Sender::Unnamed,
        _ => Sender::Outside,
    }
}

extern "C" fn stop_or_notify(signal: c_int, info: *mut libc::siginfo_t, interrupted: *mut std::ffi::c_void) {
    let Some(handler) = collector_handler(signal) else { return };
    let stops = signal == unsafe { GC_get_suspend_signal() };
    let sender = unsafe { sender(info) };
    STOPPABLE.with(|thread| {
        let for_the_program = match sender {
            Sender::ThisProcess => false,
            Sender::Outside => true,
            Sender::Unnamed => {
                let expected = if stops { thread.may_be_told_after_its_signal() } else { thread.restart_is_due.get() };
                !(expected && the_queue_of_signals_is_full())
            }
        };
        if for_the_program && BLOCKED.get() & bit(signal) != 0 {
            ARRIVED.set(ARRIVED.get() | bit(signal));
        } else if for_the_program {
            crate::native::os_signal::takes(signal);
        }
        match sender {
            Sender::Outside => {}
            Sender::ThisProcess | Sender::Unnamed if stops => {
                if thread.is_to_stop() {
                    thread.restart_is_due.set(true);
                    crate::sched::stops_at(unsafe { *super::registers(interrupted).sp });
                    handler(signal, info, interrupted);
                }
            }
            Sender::ThisProcess | Sender::Unnamed => {
                thread.restart_is_due.set(false);
                handler(signal, info, interrupted);
            }
        }
    })
}

fn the_queue_of_signals_is_full() -> bool {
    const LABEL: &[u8] = b"\nSigQ:\t";
    let errno = errno_of_this_thread();
    let interrupted = unsafe { *errno };
    let status = unsafe { libc::open(c"/proc/self/status".as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) };
    let (mut matched, mut queued, mut number, mut full) = (0, 0u64, 0u64, None);
    let mut part = [0u8; 256];
    while full.is_none() {
        let n = unsafe { libc::read(status, part.as_mut_ptr().cast(), part.len()) };
        if n <= 0 {
            break;
        }
        for &byte in &part[..n as usize] {
            match byte {
                _ if matched < LABEL.len() => matched = if byte == LABEL[matched] { matched + 1 } else { (byte == LABEL[0]) as usize },
                b'0'..=b'9' => number = number.saturating_mul(10).saturating_add((byte - b'0') as u64),
                b'/' => (queued, number) = (number, 0),
                _ => {
                    full = Some(queued >= number);
                    break;
                }
            }
        }
    }
    unsafe {
        libc::close(status);
        *errno = interrupted;
    }
    full.unwrap_or(false)
}

pub(crate) fn errno_of_this_thread() -> *mut c_int {
    unsafe { libc::__errno_location() }
}

pub(crate) fn lowest_touched(low: *mut u8, _top: *mut u8) -> *mut u8 {
    low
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

pub(crate) fn nil_pointer_signal(_writes: bool) -> &'static str {
    "SIGSEGV: segmentation violation code=0x1"
}

pub(crate) fn address_space() -> usize {
    let on_the_stack = 0u8;
    let allowed = 1usize << (usize::BITS - (&raw const on_the_stack as usize).leading_zeros());
    let mut limit = libc::rlimit { rlim_cur: libc::RLIM_INFINITY, rlim_max: libc::RLIM_INFINITY };
    unsafe { libc::getrlimit(libc::RLIMIT_AS, &mut limit) };
    allowed.min(limit.rlim_cur as usize)
}

const MAPPINGS_ALLOWED_BY_DEFAULT: usize = 65530;

fn mappings_allowed() -> usize {
    let limit = std::fs::read_to_string("/proc/sys/vm/max_map_count");
    limit.ok().and_then(|text| text.trim().parse().ok()).unwrap_or(MAPPINGS_ALLOWED_BY_DEFAULT)
}

fn most_guards_that_are_mappings(allowed: usize) -> usize {
    const MAPPINGS_A_GUARD_MAKES: usize = 2;
    const PART_FOR_GUARDS: usize = 2;
    allowed / PART_FOR_GUARDS / MAPPINGS_A_GUARD_MAKES
}

pub(crate) fn guard(base: *mut u8, len: usize) -> bool {
    const MADV_GUARD_INSTALL: c_int = 102;
    static MOST: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let most = *MOST.get_or_init(|| most_guards_that_are_mappings(mappings_allowed()));
    if counts_untouched_memory() || MADE.fetch_add(1, Ordering::Relaxed) < most {
        super::forbid(base, len)
    } else {
        unsafe { libc::madvise(base.cast(), len, MADV_GUARD_INSTALL) == 0 }
    }
}

pub(crate) fn counts_untouched_memory() -> bool {
    static COUNTS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *COUNTS.get_or_init(|| {
        const ALWAYS: u8 = b'2';
        let mut policy = 0u8;
        unsafe {
            let file = libc::open(c"/proc/sys/vm/overcommit_memory".as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC);
            if file >= 0 {
                libc::read(file, (&raw mut policy).cast(), 1);
                libc::close(file);
            }
        }
        policy == ALWAYS
    })
}

pub(crate) fn give_back(base: *mut u8, stacks: usize, size: usize) {
    super::decommit(base, stacks * size);
}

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

/// The part of the program's memory that holds the constant at `known`.
pub(crate) fn constants_around(known: usize) -> Range<usize> {
    use libc::{c_void, dl_phdr_info, size_t};

    unsafe extern "C" fn find(info: *mut dl_phdr_info, _: size_t, data: *mut c_void) -> c_int {
        // SAFETY: dl_iterate_phdr passes valid program headers, and
        // `data` is the range below.
        unsafe {
            let found = &mut *(data as *mut Range<usize>);
            let info = &*info;
            for i in 0..info.dlpi_phnum as usize {
                let ph = &*info.dlpi_phdr.add(i);
                let start = info.dlpi_addr as usize + ph.p_vaddr as usize;
                let part = start..start + ph.p_memsz as usize;
                if ph.p_type == libc::PT_LOAD && part.contains(&found.start) {
                    *found = part;
                    return 1;
                }
            }
        }
        0
    }

    let mut found = known..known;
    unsafe { libc::dl_iterate_phdr(Some(find), &mut found as *mut Range<usize> as *mut c_void) };
    found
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

pub(crate) fn this_thread_can_be_stopped() {
    STOPPABLE.with(|thread| {
        thread.id.store(this_thread_s_id(), Ordering::Relaxed);
        thread.next.set(STOPPABLE_THREADS.swap(std::ptr::from_ref(thread).cast_mut(), Ordering::Relaxed));
    })
}

pub(crate) fn register(with_the_collector: impl FnOnce()) {
    crate::gc::lock();
    this_thread_can_be_stopped();
    crate::gc::unlock();
    with_the_collector();
}

pub(crate) fn unregister(with_the_collector: impl FnOnce()) {
    with_the_collector();
    crate::gc::lock();
    STOPPABLE.with(|ending| {
        let next = ending.next.get();
        if std::ptr::eq(STOPPABLE_THREADS.load(Ordering::Relaxed), ending) {
            STOPPABLE_THREADS.store(next.cast_mut(), Ordering::Relaxed);
        } else if let Some(before) = stoppable_threads().find(|thread| std::ptr::eq(thread.next.get(), ending)) {
            before.next.set(next);
        }
    });
    crate::gc::unlock();
}

pub(crate) fn each_vector_register_of_stopped_threads(_: &mut dyn FnMut(*mut u8, *mut u8)) {}
