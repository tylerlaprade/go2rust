use std::cell::Cell;
use std::ffi::c_int;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

pub const GOOS: &str = "darwin";

pub(crate) fn usable_processors() -> isize {
    std::thread::available_parallelism().map_or(1, |n| n.get() as isize)
}

pub(crate) fn limit_on_processors_at_start(_followed_later: bool) -> Option<f64> {
    None
}

pub(crate) fn limit_on_processors() -> Option<f64> {
    None
}

pub(crate) fn stops_threads(_signal: c_int) -> bool {
    false
}

pub(crate) fn share_the_collector_s_signals() {}

pub(crate) fn change_mask(how: c_int, to: &libc::sigset_t) -> libc::sigset_t {
    let mut before = std::mem::MaybeUninit::uninit();
    unsafe {
        assert_eq!(libc::pthread_sigmask(how, to, before.as_mut_ptr()), 0);
        before.assume_init()
    }
}

pub(crate) fn block_what_the_program_blocks() {}

pub(crate) fn errno_of_this_thread() -> *mut c_int {
    unsafe { libc::__error() }
}

pub(crate) const LAST_SIGNAL: c_int = 31;
pub(crate) const DIVIDED_BY_ZERO: c_int = 7;
pub(crate) const OVERFLOWED: c_int = 8;
pub(crate) const SIGNALS_OF_THE_C_LIBRARY: std::ops::Range<c_int> = 0..0;
pub(crate) const ANOTHER_SIGNAL_THAT_CRASHES: c_int = libc::SIGEMT;
pub(crate) const NAME_OF_THAT_SIGNAL: &str = "SIGEMT: emulate instruction executed";
pub(crate) const SIGPIPE_REACHES_THE_PROGRAM: bool = false;

pub(crate) fn a_sent_fault_reaches_the_program(signal: c_int) -> bool {
    signal == libc::SIGFPE
}

pub(crate) unsafe fn was_sent(info: &libc::siginfo_t, interrupted: *const std::ffi::c_void) -> bool {
    match info.si_signo {
        libc::SIGSEGV | libc::SIGBUS => unsafe { was_in_a_system_call(interrupted) },
        libc::SIGTRAP => !unsafe { is_at_a_breakpoint(interrupted) },
        _ => info.si_code == 0,
    }
}

#[cfg(target_arch = "x86_64")]
unsafe fn is_at_a_breakpoint(interrupted: *const std::ffi::c_void) -> bool {
    let before = unsafe { ((*(*interrupted.cast::<libc::ucontext_t>()).uc_mcontext).__ss.__rip as *const [u8; 2]).sub(1).read() };
    before[1] == 0xcc || before == [0xcd, 3]
}

#[cfg(target_arch = "aarch64")]
unsafe fn is_at_a_breakpoint(interrupted: *const std::ffi::c_void) -> bool {
    let pc = unsafe { (*(*interrupted.cast::<libc::ucontext_t>()).uc_mcontext).__ss.__pc } as *const u32;
    unsafe { [pc.sub(1).read(), pc.read()] }.iter().any(|instruction| instruction & 0xffe0_001f == 0xd420_0000)
}

#[cfg(target_arch = "x86_64")]
unsafe fn was_in_a_system_call(interrupted: *const std::ffi::c_void) -> bool {
    const SYSTEM_CALL_TRAP: u16 = 133;
    const SYSTEM_CALL: [u8; 2] = [0x0f, 0x05];
    let state = unsafe { &*(*interrupted.cast::<libc::ucontext_t>()).uc_mcontext };
    state.__es.__trapno == SYSTEM_CALL_TRAP && unsafe { (state.__ss.__rip as *const [u8; 2]).sub(1).read() } == SYSTEM_CALL
}

#[cfg(target_arch = "aarch64")]
unsafe fn was_in_a_system_call(interrupted: *const std::ffi::c_void) -> bool {
    const SYSTEM_CALL_CLASS: u32 = 0x15;
    const SYSTEM_CALL: u32 = 0xd400_1001;
    let state = unsafe { &*(*interrupted.cast::<libc::ucontext_t>()).uc_mcontext };
    state.__es.__esr >> 26 == SYSTEM_CALL_CLASS && unsafe { (state.__ss.__pc as *const u32).sub(1).read() } == SYSTEM_CALL
}

pub const NIL_POINTER_SIGNAL: &str = if cfg!(target_arch = "aarch64") {
    "SIGSEGV: segmentation violation code=0x2"
} else {
    "SIGSEGV: segmentation violation code=0x1"
};
pub(crate) const PAGES_UNUSED: c_int = libc::MADV_FREE;

pub(crate) unsafe fn stack_pointer_a_signal_found_no_room_at(_: &libc::siginfo_t, _: *const libc::c_void) -> Option<*const u8> {
    None
}

pub(crate) unsafe fn registers(interrupted: *mut std::ffi::c_void) -> super::Registers {
    let registers = unsafe { &mut (*(*interrupted.cast::<libc::ucontext_t>()).uc_mcontext).__ss };
    #[cfg(target_arch = "x86_64")]
    return super::Registers { pc: (&raw mut registers.__rip).cast(), sp: (&raw mut registers.__rsp).cast(), lr: 0, fp: registers.__rbp as usize };
    #[cfg(target_arch = "aarch64")]
    return super::Registers { pc: (&raw mut registers.__pc).cast(), sp: (&raw mut registers.__sp).cast(), lr: registers.__lr as usize, fp: registers.__fp as usize };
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

struct StoppableThread {
    port: Cell<libc::mach_port_t>,
    next: Cell<*const StoppableThread>,
}

this_thread! {
    static STOPPABLE: StoppableThread = const { StoppableThread { port: Cell::new(0), next: Cell::new(std::ptr::null()) } };
}

static STOPPABLE_THREADS: AtomicPtr<StoppableThread> = AtomicPtr::new(std::ptr::null_mut());

pub(crate) fn this_thread_can_be_stopped() {
    STOPPABLE.with(|thread| {
        thread.port.set(unsafe { libc::pthread_mach_thread_np(libc::pthread_self()) });
        thread.next.set(STOPPABLE_THREADS.swap(std::ptr::from_ref(thread).cast_mut(), Ordering::Relaxed));
    })
}

pub(crate) fn this_thread_ends() {
    STOPPABLE.with(|ending| {
        let next = ending.next.get();
        if std::ptr::eq(STOPPABLE_THREADS.load(Ordering::Relaxed), ending) {
            STOPPABLE_THREADS.store(next.cast_mut(), Ordering::Relaxed);
        } else if let Some(before) = stoppable_threads().find(|thread| std::ptr::eq(thread.next.get(), ending)) {
            before.next.set(next);
        }
    })
}

fn stoppable_threads() -> impl Iterator<Item = &'static StoppableThread> {
    let first = unsafe { STOPPABLE_THREADS.load(Ordering::Relaxed).as_ref() };
    std::iter::successors(first, |thread| unsafe { thread.next.get().as_ref() })
}

extern "C" {
    fn thread_get_state(thread: libc::mach_port_t, flavor: c_int, state: *mut u32, words: *mut u32) -> c_int;
}

#[repr(align(16))]
struct VectorRegisters([u32; 611]);

#[cfg(target_arch = "aarch64")]
const FLAVORS_WITH_VECTOR_REGISTERS: [(c_int, usize); 1] = {
    const ARM_NEON_STATE64: c_int = 17;
    [(ARM_NEON_STATE64, 132)]
};
#[cfg(target_arch = "x86_64")]
const FLAVORS_WITH_VECTOR_REGISTERS: [(c_int, usize); 3] = {
    const X86_FLOAT_STATE64: c_int = 5;
    const X86_AVX_STATE64: c_int = 17;
    const X86_AVX512_STATE64: c_int = 20;
    [(X86_AVX512_STATE64, 611), (X86_AVX_STATE64, 211), (X86_FLOAT_STATE64, 131)]
};

#[cfg(target_arch = "aarch64")]
const WORDS_OF_LOW_VECTOR_REGISTERS: Range<usize> = 0..128;
#[cfg(target_arch = "x86_64")]
const WORDS_OF_LOW_VECTOR_REGISTERS: Range<usize> = 42..106;
const FIRST_WORD_OF_WIDER_VECTOR_REGISTERS: usize = 147;

pub(crate) fn each_vector_register_of_stopped_threads(each: &mut dyn FnMut(*mut u8, *mut u8)) {
    let collecting = unsafe { libc::pthread_mach_thread_np(libc::pthread_self()) };
    let mut registers = VectorRegisters([0; 611]);
    for thread in stoppable_threads().map(|thread| thread.port.get()).filter(|thread| *thread != collecting) {
        let known = FLAVORS_WITH_VECTOR_REGISTERS.iter().find_map(|&(flavor, words)| {
            let mut words = words as u32;
            let read = unsafe { thread_get_state(thread, flavor, registers.0.as_mut_ptr(), &mut words) } == 0;
            read.then_some(words as usize)
        });
        let Some(known) = known else {
            crate::print::write_fd(2, b"fatal error: go2rust: cannot read a stopped thread's vector registers\n");
            std::process::abort()
        };
        let low = registers.0[WORDS_OF_LOW_VECTOR_REGISTERS].as_mut_ptr_range();
        each(low.start.cast(), low.end.cast());
        if known > FIRST_WORD_OF_WIDER_VECTOR_REGISTERS {
            registers.0.copy_within(FIRST_WORD_OF_WIDER_VECTOR_REGISTERS..known, FIRST_WORD_OF_WIDER_VECTOR_REGISTERS - 1);
            let wider = registers.0[FIRST_WORD_OF_WIDER_VECTOR_REGISTERS - 1..known - 1].as_mut_ptr_range();
            each(wider.start.cast(), wider.end.cast())
        }
    }
}
