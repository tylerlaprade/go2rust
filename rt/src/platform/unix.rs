mod signals;
pub(crate) use signals::*;
mod stack;
pub(crate) use stack::*;

use std::ffi::c_void;
use std::io::{PipeReader, PipeWriter, Read, Write};
use std::mem::ManuallyDrop;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};

#[cfg(go_debug)]
pub(crate) fn look_for_symbols_beside_the_program() {}

/// Writes `b` to file descriptor `fd` with no buffering, as Go's os
/// package and print builtins do.
pub fn write_fd(fd: i32, b: &[u8]) -> isize {
    let mut f = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(fd) });
    match f.write_all(b) {
        Ok(()) => b.len() as isize,
        Err(e) => -(e.raw_os_error().unwrap_or(5) as isize),
    }
}

pub(crate) fn write_stdout(mut bytes: &[u8]) {
    static WAITS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let waits = *WAITS.get_or_init(|| unsafe { libc::fcntl(libc::STDOUT_FILENO, libc::F_GETFL) } & libc::O_NONBLOCK != 0);
    let mut stdout = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(libc::STDOUT_FILENO) });
    loop {
        match stdout.write(bytes) {
            Ok(written) if written == 0 || written == bytes.len() => return,
            Ok(written) => bytes = &bytes[written..],
            Err(e) => match e.kind() {
                std::io::ErrorKind::Interrupted => {}
                std::io::ErrorKind::WouldBlock if waits => {
                    let mut ready = libc::pollfd { fd: libc::STDOUT_FILENO, events: libc::POLLOUT, revents: 0 };
                    unsafe { libc::poll(&mut ready, 1, -1) };
                }
                std::io::ErrorKind::BrokenPipe => return sigpipe(),
                _ => return,
            },
        }
    }
}

pub(crate) fn write_report(report: &[u8]) {
    write_fd(2, report);
}

/// A thread the collector knows.
pub struct Thread(libc::pthread_t);

#[cfg(target_os = "macos")]
fn no_thread(_: i32) -> ! {
    crate::print::write_fd(2, b"runtime: failed to create new OS thread\n");
    std::process::exit(1)
}

#[cfg(not(target_os = "macos"))]
fn no_thread(err: i32) -> ! {
    let have = crate::gc::threads();
    let advice = if err == libc::EAGAIN { "runtime: may need to increase max user processes (ulimit -u)\n" } else { "" };
    crate::print::write_fd(2, format!("runtime: failed to create new OS thread (have {have} already; errno={err})\n{advice}").as_bytes());
    crate::native::fatal(&crate::string::GoString::lit("newosproc"))
}

pub(crate) fn spawn(stack: usize, arg: *mut c_void) -> Thread {
    let mut attr = std::mem::MaybeUninit::<libc::pthread_attr_t>::uninit();
    let mut t: libc::pthread_t = 0;
    unsafe {
        libc::pthread_attr_init(attr.as_mut_ptr());
        libc::pthread_attr_setstacksize(attr.as_mut_ptr(), stack);
        let mut err = libc::pthread_create(&mut t, attr.as_ptr(), crate::gc::start, arg);
        for tried in 1..20 {
            if err != libc::EAGAIN {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(tried));
            err = libc::pthread_create(&mut t, attr.as_ptr(), crate::gc::start, arg);
        }
        libc::pthread_attr_destroy(attr.as_mut_ptr());
        if err != 0 {
            no_thread(err);
        }
    }
    Thread(t)
}

impl Thread {
    /// Waits for the thread to finish.
    pub fn join(self) {
        unsafe {
            libc::pthread_join(self.0, std::ptr::null_mut());
        }
    }

    /// Lets the thread finish on its own.
    pub fn detach(self) {
        unsafe {
            libc::pthread_detach(self.0);
        }
    }
}

pub(crate) struct Wake {
    reader: PipeReader,
    writer: PipeWriter,
}

impl Wake {
    pub(crate) fn new() -> std::io::Result<Wake> {
        let (reader, writer) = std::io::pipe()?;
        if unsafe { libc::fcntl(writer.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Wake { reader, writer })
    }

    pub(crate) fn fd(&self) -> RawFd {
        self.reader.as_raw_fd()
    }

    pub(crate) fn wake(&self) {
        let _ = (&self.writer).write(&[1]);
    }

    pub(crate) fn wait(&self) {
        let _ = (&self.reader).read(&mut [0; 64]);
    }
}

pub fn sigpipe() {
    if !crate::native::os_signal::takes(libc::SIGPIPE) {
        end_with(libc::SIGPIPE);
    }
}

pub(crate) fn end_with(signal: i32) -> ! {
    unsafe {
        let mut only = std::mem::MaybeUninit::<libc::sigset_t>::uninit();
        libc::sigemptyset(only.as_mut_ptr());
        libc::sigaddset(only.as_mut_ptr(), signal);
        libc::signal(signal, libc::SIG_DFL);
        libc::pthread_sigmask(libc::SIG_UNBLOCK, only.as_ptr(), std::ptr::null_mut());
        libc::raise(signal);
        libc::usleep(1000);
        libc::_exit(128 + signal)
    }
}

this_thread! {
    static MASK_BEFORE_A_FORK: std::cell::Cell<Option<libc::sigset_t>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn hold_signals_for_a_fork() {
    crate::stack::open_what_runs_with_signals_held();
    let before = super::change_mask(libc::SIG_SETMASK, &every_signal());
    MASK_BEFORE_A_FORK.with(|m| m.set(Some(before)));
}

pub(crate) fn take_signals_after_a_fork() {
    if let Some(before) = MASK_BEFORE_A_FORK.with(|m| m.get()) {
        super::change_mask(libc::SIG_SETMASK, &before);
    }
}

pub(crate) fn take_signals_in_a_child() {
    take_signals_after_a_fork();
    super::block_what_the_program_blocks();
}

pub(crate) fn mask_at_start() -> libc::sigset_t {
    static MASK: std::sync::OnceLock<libc::sigset_t> = std::sync::OnceLock::new();
    *MASK.get_or_init(|| super::change_mask(libc::SIG_BLOCK, &no_signal()))
}

pub(crate) fn start_with_the_mask_at_start() {
    let mut mask = mask_at_start();
    for signal in (1..=super::LAST_SIGNAL).filter(|s| is_never_blocked_at_first(*s)) {
        unsafe { libc::sigdelset(&mut mask, signal) };
    }
    super::change_mask(libc::SIG_SETMASK, &mask);
}

fn is_never_blocked_at_first(signal: i32) -> bool {
    match unasked(signal) {
        Unasked::Ends | Unasked::Crashes | Unasked::Panics | Unasked::IsProfiling => true,
        Unasked::GoesOn => signal == libc::SIGCHLD || signal == libc::SIGURG,
        Unasked::IsTheSystems => super::SIGNALS_OF_THE_C_LIBRARY.contains(&signal),
        Unasked::StopsOrContinues => false,
    }
}

fn no_signal() -> libc::sigset_t {
    let mut none = std::mem::MaybeUninit::uninit();
    unsafe {
        libc::sigemptyset(none.as_mut_ptr());
        none.assume_init()
    }
}

fn every_signal() -> libc::sigset_t {
    let mut all = std::mem::MaybeUninit::uninit();
    unsafe {
        libc::sigfillset(all.as_mut_ptr());
        all.assume_init()
    }
}

pub fn debug_write(fd: usize, p: crate::mem::UPtr, n: i32) -> i32 {
    match unsafe { libc::write(fd as i32, p.p as *const std::ffi::c_void, n as usize) } {
        -1 => -crate::native::errno(),
        r => r as i32,
    }
}

pub(crate) fn map(at: *mut u8, len: usize, fixed: i32) -> *mut u8 {
    let access = if super::counts_untouched_memory() { libc::PROT_NONE } else { libc::PROT_READ | libc::PROT_WRITE };
    let p = unsafe { libc::mmap(at.cast(), len, access, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE | fixed, -1, 0) };
    if p == libc::MAP_FAILED { std::ptr::null_mut() } else { p.cast() }
}

pub(crate) fn reserve(len: usize) -> *mut u8 {
    map(std::ptr::null_mut(), len, 0)
}

pub(crate) fn commit(base: *mut u8, len: usize) {
    if super::counts_untouched_memory() && unsafe { libc::mprotect(base.cast(), len, libc::PROT_READ | libc::PROT_WRITE) } != 0 {
        crate::panic::start_crash();
        crate::print::write_fd(2, b"fatal error: out of memory\n");
        unsafe { libc::_exit(2) };
    }
}

pub(crate) fn forbid(base: *mut u8, len: usize) -> bool {
    unsafe { libc::mprotect(base.cast(), len, libc::PROT_NONE) == 0 }
}

pub(crate) fn allow(base: *mut u8, len: usize) -> bool {
    unsafe { libc::mprotect(base.cast(), len, libc::PROT_READ | libc::PROT_WRITE) == 0 }
}

pub(crate) fn decommit(base: *mut u8, len: usize) {
    if super::counts_untouched_memory() {
        map(base, len, libc::MAP_FIXED);
    } else {
        unsafe { libc::madvise(base.cast(), len, super::PAGES_UNUSED) };
    }
}

pub(crate) fn caught(sig: i32) {
    let errno = super::errno_of_this_thread();
    let interrupted = unsafe { *errno };
    crate::native::os_signal::caught(sig);
    unsafe { *errno = interrupted };
}

pub(crate) struct FaultStack {
    low: *mut u8,
    stopped_at: std::cell::Cell<*mut u8>,
}

impl FaultStack {
    const SIZE: usize = 64 << 10;

    pub(crate) fn of_this_thread() -> FaultStack {
        static WATCHING: std::sync::Once = std::sync::Once::new();
        let low = reserve(Self::SIZE);
        if !low.is_null() {
            commit(low, Self::SIZE);
            WATCHING.call_once(|| {
                FAULTS.iter().for_each(watch);
                signals::start();
            });
        }
        FaultStack { low, stopped_at: std::cell::Cell::new(std::ptr::null_mut()) }
    }

    pub(crate) fn takes_signals(&self) {
        if !self.low.is_null() {
            unsafe { libc::sigaltstack(&libc::stack_t { ss_sp: self.low.cast(), ss_flags: 0, ss_size: Self::SIZE }, std::ptr::null_mut()) };
        }
    }

    pub(crate) fn leaves_signals(&self) {
        unsafe { libc::sigaltstack(&libc::stack_t { ss_sp: std::ptr::null_mut(), ss_flags: libc::SS_DISABLE, ss_size: Self::SIZE }, std::ptr::null_mut()) };
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn stops_at(&self, sp: *mut u8) {
        self.stopped_at.set(sp);
    }

    pub(crate) fn stopped_at(&self) -> Option<*mut u8> {
        std::ptr::NonNull::new(self.stopped_at.get()).map(|sp| sp.as_ptr())
    }

    pub(crate) fn end(&self) -> *mut u8 {
        self.low.wrapping_add(Self::SIZE)
    }

    pub(crate) fn holds(&self, p: *const u8) -> bool {
        let low = self.low as usize;
        low != 0 && (low..low + Self::SIZE).contains(&(p as usize))
    }
}

impl Drop for FaultStack {
    fn drop(&mut self) {
        if !self.low.is_null() {
            unsafe { libc::munmap(self.low.cast(), Self::SIZE) };
        }
    }
}

pub(crate) fn exit_at_once(code: i32) -> ! {
    unsafe { libc::_exit(code) }
}

struct Fault {
    signal: i32,
    before: std::sync::OnceLock<libc::sigaction>,
}

static FAULTS: [Fault; 3] = [Fault { signal: libc::SIGSEGV, before: std::sync::OnceLock::new() }, Fault { signal: libc::SIGBUS, before: std::sync::OnceLock::new() }, Fault { signal: libc::SIGFPE, before: std::sync::OnceLock::new() }];

pub(crate) fn handle(signal: i32) {
    let mut ours: libc::sigaction = unsafe { std::mem::zeroed() };
    ours.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK | libc::SA_RESTART;
    ours.sa_mask = every_signal();
    ours.sa_sigaction = arrived as extern "C" fn(i32, *mut libc::siginfo_t, *mut c_void) as usize;
    unsafe { libc::sigaction(signal, &ours, std::ptr::null_mut()) };
}

fn sigpipe_reaches_the_program() -> bool {
    super::SIGPIPE_REACHES_THE_PROGRAM && (crate::sched::runs_a_goroutine() || !signals::sigpipe_was_ignored())
}

extern "C" fn arrived(signal: i32, info: *mut libc::siginfo_t, interrupted: *mut c_void) {
    use crate::native::os_signal::takes;
    use signals::{unasked, Unasked};
    match unasked(signal) {
        Unasked::Panics => faulted(signal, info, interrupted),
        Unasked::IsProfiling => {}
        Unasked::GoesOn if signal == libc::SIGPIPE && !sigpipe_reaches_the_program() => {}
        Unasked::GoesOn | Unasked::StopsOrContinues | Unasked::IsTheSystems => {
            takes(signal);
        }
        Unasked::Ends => {
            if !takes(signal) {
                end_with(signal);
            }
        }
        Unasked::Crashes => {
            let may_be_taken = matches!(signal, libc::SIGQUIT | libc::SIGABRT) || unsafe { super::was_sent(&*info, interrupted) };
            if !(may_be_taken && takes(signal)) {
                crash_from_a_signal(&fault_of(signal, unsafe { &*info }, unsafe { *super::registers(interrupted).pc }));
            }
        }
    }
}

fn watch(fault: &Fault) {
    let mut before = std::mem::MaybeUninit::<libc::sigaction>::uninit();
    let mut ours: libc::sigaction = unsafe { std::mem::zeroed() };
    ours.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
    ours.sa_mask = every_signal();
    ours.sa_sigaction = faulted as extern "C" fn(i32, *mut libc::siginfo_t, *mut c_void) as usize;
    unsafe {
        if libc::sigaction(fault.signal, std::ptr::null(), before.as_mut_ptr()) == 0 && fault.before.set(before.assume_init()).is_ok() {
            libc::sigaction(fault.signal, &ours, std::ptr::null_mut());
        }
    }
}

fn overflowed(info: &libc::siginfo_t, interrupted: *const c_void) -> Option<crate::stack::Stack> {
    let stack = crate::sched::running_stack()?;
    let touched: *const u8 = unsafe { info.si_addr() }.cast();
    let no_room = || unsafe { super::stack_pointer_a_signal_found_no_room_at(info, interrupted) }.is_some_and(|sp| stack.has_no_room_for_a_signal(sp));
    (stack.guard_holds(touched) || no_room()).then_some(stack)
}

fn opens_more_of_its_stack(info: &libc::siginfo_t, interrupted: *mut c_void) -> bool {
    let touched: *mut u8 = unsafe { info.si_addr() }.cast();
    let ran_it = unsafe { *super::registers(interrupted).pc } == touched as usize;
    super::counts_untouched_memory() && !ran_it && crate::sched::running_stack().is_some_and(|s| s.holds(touched) && s.open_down_to(touched))
}

fn crash_from_a_signal(fault: &crate::panic::Fault) -> ! {
    crate::panic::start_crash();
    let mut text = [0; 512];
    let mut to = &mut text[..];
    let _ = write!(to, "{}\nPC={:#x} sigcode={}", fault.name(), fault.pc, fault.code);
    if matches!(fault.signal, libc::SIGSEGV | libc::SIGBUS) {
        let _ = write!(to, " addr={:#x}", fault.address);
    }
    let _ = to.write_all(b"\n");
    if matches!(fault.signal, libc::SIGILL | libc::SIGFPE) {
        let _ = to.write_all(b"instruction bytes:");
        let on_its_page = crate::stack::page() - fault.pc % crate::stack::page();
        for at in fault.pc..fault.pc + on_its_page.min(16) {
            let _ = write!(to, " {:#x}", unsafe { *(at as *const u8) });
        }
        let _ = to.write_all(b"\n");
    }
    let left = to.len();
    crate::print::write_fd(2, &text[..text.len() - left]);
    exit_at_once(2)
}

extern "C" fn faulted(signal: i32, info: *mut libc::siginfo_t, interrupted: *mut c_void) {
    if unsafe { super::was_sent(&*info, interrupted) } {
        if !(super::a_sent_fault_reaches_the_program(signal) && crate::native::os_signal::takes(signal)) {
            crash_from_a_signal(&fault_of(signal, unsafe { &*info }, unsafe { *super::registers(interrupted).pc }));
        }
        return;
    }
    if let Some(stack) = overflowed(unsafe { &*info }, interrupted) {
        crate::panic::start_crash();
        stack.print_overflow();
        exit_at_once(2);
    }
    if opens_more_of_its_stack(unsafe { &*info }, interrupted) {
        return;
    }
    if crate::sched::running_stack().is_some_and(|s| unsafe { go_on_in_the_fault_handler(&s, signal, &*info, interrupted) }) {
        return;
    }
    let before = FAULTS.iter().find(|f| f.signal == signal).and_then(|f| f.before.get());
    let before = before.map_or(std::ptr::null(), std::ptr::from_ref);
    unsafe { libc::sigaction(signal, before, std::ptr::null_mut()) };
}

pub(crate) struct Registers {
    pub(crate) pc: *mut usize,
    pub(crate) sp: *mut usize,
    pub(crate) lr: usize,
    pub(crate) fp: usize,
}

#[repr(C, align(16))]
struct Interrupted {
    after_pc: usize,
    sp: usize,
    lr: usize,
    fp: usize,
    fault: crate::panic::Fault,
}

fn fault_of(signal: i32, info: &libc::siginfo_t, pc: usize) -> crate::panic::Fault {
    crate::panic::Fault { signal, code: info.si_code, address: unsafe { info.si_addr() } as usize, pc }
}

pub(crate) const BELOW_THE_STACK_POINTER: usize = 128;

unsafe fn go_on_in_the_fault_handler(stack: &crate::stack::Stack, signal: i32, info: &libc::siginfo_t, interrupted: *mut c_void) -> bool {
    let Registers { pc, sp, lr, fp } = unsafe { super::registers(interrupted) };
    let (pc_then, sp_then) = unsafe { (*pc, *sp) };
    let at = ((sp_then - BELOW_THE_STACK_POINTER) & !(align_of::<Interrupted>() - 1)) - size_of::<Interrupted>();
    if !stack.holds(at as *const u8) || stack.guard_holds(at as *const u8) {
        return false;
    }
    let fault = fault_of(signal, info, pc_then);
    stack.open_down_to(at as *mut u8);
    unsafe {
        (at as *mut Interrupted).write(Interrupted { after_pc: pc_then + 1, sp: sp_then, lr, fp, fault });
        *sp = at;
        *pc = gort_after_a_fault as *const () as usize;
    }
    true
}

unsafe extern "C" {
    fn _Unwind_FindEnclosingFunction(pc: *const c_void) -> *const c_void;
}

fn can_be_unwound(pc: usize) -> bool {
    !unsafe { _Unwind_FindEnclosingFunction(pc as *const c_void) }.is_null()
}

impl Interrupted {
    #[cfg(target_arch = "aarch64")]
    fn go_on_from_the_caller(&mut self) {
        self.after_pc = self.lr;
    }

    #[cfg(target_arch = "x86_64")]
    fn go_on_from_the_caller(&mut self) {
        let word = |at: usize| unsafe { *(at as *const usize) };
        if self.sp == self.fp {
            self.fp = word(self.sp);
            self.sp += size_of::<usize>();
        }
        self.after_pc = word(self.sp);
        self.sp += size_of::<usize>();
    }
}

extern "C-unwind" fn after_a_fault(interrupted: &mut Interrupted) -> ! {
    crate::panic::end_if_in_a_lookup(interrupted.fault);
    if !can_be_unwound(interrupted.after_pc) {
        interrupted.go_on_from_the_caller();
    }
    crate::panic::faulted(interrupted.fault)
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C-unwind" fn gort_after_a_fault() -> ! {
    std::arch::naked_asm!(
        ".cfi_startproc",
        ".cfi_escape 0x0f, 0x03, 0x77, 0x08, 0x06",
        ".cfi_escape 0x10, 0x10, 0x02, 0x77, 0x00",
        ".cfi_escape 0x10, 0x06, 0x02, 0x77, 0x18",
        "mov rdi, rsp",
        "call {after}",
        "ud2",
        ".cfi_endproc",
        after = sym after_a_fault,
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C-unwind" fn gort_after_a_fault() -> ! {
    std::arch::naked_asm!(
        ".cfi_startproc",
        ".cfi_return_column {pc}",
        ".cfi_escape 0x0f, 0x03, 0x8f, 0x08, 0x06",
        ".cfi_escape 0x10, {pc}, 0x02, 0x8f, 0x00",
        ".cfi_escape 0x10, 0x1e, 0x02, 0x8f, 0x10",
        ".cfi_escape 0x10, 0x1d, 0x02, 0x8f, 0x18",
        "mov x0, sp",
        "bl {after}",
        "brk #1",
        ".cfi_endproc",
        after = sym after_a_fault,
        pc = const if cfg!(target_os = "macos") { 32 } else { 96 },
    )
}
