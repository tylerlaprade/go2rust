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

pub(crate) fn nil_pointer_signal(_writes: bool) -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "SIGSEGV: segmentation violation code=0x2"
    } else {
        "SIGSEGV: segmentation violation code=0x1"
    }
}

pub(crate) fn address_space() -> usize {
    1 << 47
}

pub(crate) fn guard(base: *mut u8, len: usize) -> bool {
    super::forbid(base, len)
}

pub(crate) fn counts_untouched_memory() -> bool {
    false
}

const LARGEST_GAP_IN_A_STACK: usize = 1 << 20;
const SMALLEST_PAGE: usize = 4 << 10;
const MINCORE_PAGED_OUT: c_int = 0x20;

pub(crate) fn lowest_touched(low: *mut u8, top: *mut u8) -> *mut u8 {
    const TOUCHED: libc::c_char = (libc::MINCORE_INCORE | MINCORE_PAGED_OUT) as libc::c_char;
    let page = crate::stack::page();
    let mut lowest = top;
    let mut end = top as usize;
    while end > low as usize {
        let start = end.saturating_sub(LARGEST_GAP_IN_A_STACK).max(low as usize);
        let mut pages = [0; LARGEST_GAP_IN_A_STACK / SMALLEST_PAGE];
        if unsafe { libc::mincore(start as *const libc::c_void, end - start, pages.as_mut_ptr()) } != 0 {
            return low;
        }
        match pages[..(end - start) / page].iter().position(|p| p & TOUCHED != 0) {
            Some(i) => lowest = (start + i * page) as *mut u8,
            None => break,
        }
        end = start;
    }
    lowest
}

pub(crate) fn give_back(base: *mut u8, stacks: usize, size: usize) {
    for i in 0..stacks {
        let above_guard = base.wrapping_add(i * size + crate::stack::page());
        super::map(above_guard, size - crate::stack::page(), libc::MAP_FIXED);
    }
}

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

pub(crate) fn register(with_the_collector: impl FnOnce()) {
    with_the_collector();
    crate::gc::lock();
    this_thread_can_be_stopped();
    crate::gc::unlock();
}

pub(crate) fn unregister(with_the_collector: impl FnOnce()) {
    crate::gc::lock();
    this_thread_ends();
    crate::gc::unlock();
    with_the_collector();
}

pub(crate) fn this_thread_can_be_stopped() {
    STOPPABLE.with(|thread| {
        thread.port.set(unsafe { libc::pthread_mach_thread_np(libc::pthread_self()) });
        thread.next.set(STOPPABLE_THREADS.swap(std::ptr::from_ref(thread).cast_mut(), Ordering::Relaxed));
    })
}

fn this_thread_ends() {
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
const WORDS_OF_LOW_VECTOR_REGISTERS: Range<usize> = 0..128;
#[cfg(target_arch = "x86_64")]
const WORDS_OF_LOW_VECTOR_REGISTERS: Range<usize> = 42..106;
const FIRST_WORD_OF_WIDER_VECTOR_REGISTERS: usize = 147;

#[cfg(any(target_arch = "x86_64", test))]
const KERN_FAILURE: c_int = 5;
const KERN_ABORTED: c_int = 14;

#[derive(Debug, PartialEq)]
struct Unreadable {
    state: c_int,
    why: c_int,
}

fn read_when_ready(state: c_int, words: usize, not_ready: &[c_int], read: &mut impl FnMut(c_int, usize) -> Result<usize, c_int>) -> Result<usize, Unreadable> {
    const LONGEST_WAIT: std::time::Duration = std::time::Duration::from_secs(10);
    let mut first_try = None;
    loop {
        match read(state, words) {
            Ok(known) => return Ok(known),
            Err(why) if not_ready.contains(&why) && first_try.get_or_insert_with(std::time::Instant::now).elapsed() < LONGEST_WAIT => std::thread::yield_now(),
            Err(why) => return Err(Unreadable { state, why }),
        }
    }
}

#[cfg(target_arch = "aarch64")]
fn read_vector_registers(read: &mut impl FnMut(c_int, usize) -> Result<usize, c_int>) -> Result<usize, Unreadable> {
    const ARM_NEON_STATE64: c_int = 17;
    read_when_ready(ARM_NEON_STATE64, 132, &[KERN_ABORTED], read)
}

#[cfg(target_arch = "x86_64")]
fn read_vector_registers(read: &mut impl FnMut(c_int, usize) -> Result<usize, c_int>) -> Result<usize, Unreadable> {
    read_intel_vector_registers(std::arch::is_x86_feature_detected!("avx"), read)
}

#[cfg(any(target_arch = "x86_64", test))]
fn read_intel_vector_registers(has_avx: bool, read: &mut impl FnMut(c_int, usize) -> Result<usize, c_int>) -> Result<usize, Unreadable> {
    const X86_FLOAT_STATE64: c_int = 5;
    const X86_AVX_STATE64: c_int = 17;
    const X86_AVX512_STATE64: c_int = 20;
    const NOT_SAVED_YET: c_int = KERN_FAILURE;
    const NONE_IN_THIS_THREAD: c_int = KERN_FAILURE;
    if !has_avx {
        return read_when_ready(X86_FLOAT_STATE64, 131, &[KERN_ABORTED, NOT_SAVED_YET], read);
    }
    let saved = read_when_ready(X86_AVX_STATE64, 211, &[KERN_ABORTED, NOT_SAVED_YET], read)?;
    match read_when_ready(X86_AVX512_STATE64, 611, &[KERN_ABORTED], read) {
        Err(Unreadable { why: NONE_IN_THIS_THREAD, .. }) => Ok(saved),
        wider => wider,
    }
}

fn cannot_read_vector_registers(Unreadable { state, why }: Unreadable) -> ! {
    use std::io::Write;
    let mut message = [0; 160];
    let mut rest = &mut message[..];
    let _ = writeln!(rest, "fatal error: go2rust: cannot read a stopped thread's vector registers: error {why} for state {state}");
    let unused = rest.len();
    crate::print::write_fd(2, &message[..message.len() - unused]);
    std::process::abort()
}

pub(crate) fn each_vector_register_of_stopped_threads(each: &mut dyn FnMut(*mut u8, *mut u8)) {
    let collecting = unsafe { libc::pthread_mach_thread_np(libc::pthread_self()) };
    let mut registers = VectorRegisters([0; 611]);
    for thread in stoppable_threads().map(|thread| thread.port.get()).filter(|thread| *thread != collecting) {
        let known = read_vector_registers(&mut |state, words| {
            let mut words = words as u32;
            match unsafe { thread_get_state(thread, state, registers.0.as_mut_ptr(), &mut words) } {
                0 => Ok(words as usize),
                why => Err(why),
            }
        })
        .unwrap_or_else(|unreadable| cannot_read_vector_registers(unreadable));
        let low = registers.0[WORDS_OF_LOW_VECTOR_REGISTERS].as_mut_ptr_range();
        each(low.start.cast(), low.end.cast());
        if known > FIRST_WORD_OF_WIDER_VECTOR_REGISTERS {
            registers.0.copy_within(FIRST_WORD_OF_WIDER_VECTOR_REGISTERS..known, FIRST_WORD_OF_WIDER_VECTOR_REGISTERS - 1);
            let wider = registers.0[FIRST_WORD_OF_WIDER_VECTOR_REGISTERS - 1..known - 1].as_mut_ptr_range();
            each(wider.start.cast(), wider.end.cast())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_from(has_avx: bool, answers: &[(c_int, Result<usize, c_int>)]) -> Result<usize, Unreadable> {
        let mut answers = answers.iter();
        let known = read_intel_vector_registers(has_avx, &mut |state, _| {
            let (asked, answer) = answers.next().expect("one read too many");
            assert_eq!(state, *asked);
            *answer
        });
        assert_eq!(answers.next(), None);
        known
    }

    #[test]
    fn a_stack_is_read_down_to_the_lowest_page_it_touched() {
        const SIZE: usize = 256 << 20;
        let low = crate::platform::reserve(SIZE);
        let top = low.wrapping_add(SIZE);
        let page = crate::stack::page();
        let touch = |below_the_top: usize| {
            let p = top.wrapping_sub(below_the_top);
            unsafe { p.write_volatile(1) };
            p
        };
        assert_eq!(super::lowest_touched(low, top), top);
        assert_eq!(super::lowest_touched(low, top), top);
        for pages in 1..=3 {
            let p = touch(pages * page);
            assert_eq!(super::lowest_touched(low, top), p);
        }
        for below in (page..=5 << 20).step_by(page) {
            touch(below);
        }
        assert_eq!(super::lowest_touched(low, top), top.wrapping_sub(5 << 20));
        assert_eq!(super::lowest_touched(top.wrapping_sub(3 << 20), top), top.wrapping_sub(3 << 20));
        unsafe { libc::munmap(low.cast(), SIZE) };
    }

    #[test]
    fn registers_not_saved_yet_are_read_again() {
        assert_eq!(read_from(true, &[(17, Err(5)), (17, Err(5)), (17, Ok(211)), (20, Err(5))]), Ok(211));
        assert_eq!(read_from(true, &[(17, Err(5)), (17, Ok(211)), (20, Ok(611))]), Ok(611));
        assert_eq!(read_from(false, &[(5, Err(5)), (5, Ok(131))]), Ok(131));
    }

    #[test]
    fn an_interrupted_read_is_made_again() {
        assert_eq!(read_from(true, &[(17, Err(14)), (17, Ok(211)), (20, Err(14)), (20, Ok(611))]), Ok(611));
        assert_eq!(read_from(true, &[(17, Ok(211)), (20, Err(14)), (20, Err(5))]), Ok(211));
        assert_eq!(read_from(false, &[(5, Err(14)), (5, Ok(131))]), Ok(131));
    }

    #[test]
    fn any_other_failure_is_reported() {
        assert_eq!(read_from(true, &[(17, Err(4))]), Err(Unreadable { state: 17, why: 4 }));
        assert_eq!(read_from(true, &[(17, Ok(211)), (20, Err(4))]), Err(Unreadable { state: 20, why: 4 }));
        assert_eq!(read_from(false, &[(5, Err(37))]), Err(Unreadable { state: 5, why: 37 }));
    }
}

/// The part of the program's memory that holds the constant at `known`.
pub(crate) fn constants_around(known: usize) -> std::ops::Range<usize> {
    /// mach_header_64.
    #[repr(C)]
    struct Header {
        kinds: [u32; 4],
        commands: u32,
        rest: [u32; 3],
    }
    /// segment_command_64, as far as its size in the file; every load
    /// command starts with the first two.
    #[repr(C)]
    struct Segment {
        kind: u32,
        size: u32,
        name: [u8; 16],
        address: u64,
        length: u64,
        file_offset: u64,
        file_size: u64,
    }
    const SEGMENT_64: u32 = 0x19;
    extern "C" {
        #[link_name = "_mh_execute_header"]
        static HEADER: Header;
    }
    // SAFETY: the linker puts the program's header there, and its load
    // commands after it.
    unsafe {
        let header = &raw const HEADER;
        let mut command = header.add(1) as *const Segment;
        let mut slide = 0;
        for _ in 0..(*header).commands {
            if (*command).kind == SEGMENT_64 && (*command).file_size != 0 {
                let segment = &*command;
                if segment.file_offset == 0 {
                    slide = (header as usize).wrapping_sub(segment.address as usize);
                }
                let start = (segment.address as usize).wrapping_add(slide);
                let part = start..start + segment.length as usize;
                if part.contains(&known) {
                    return part;
                }
            }
            command = command.byte_add((*command).size as usize);
        }
    }
    known..known
}
