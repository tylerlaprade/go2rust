use std::ffi::c_void;
use std::io::{IsTerminal, Write};
use std::mem::ManuallyDrop;
use std::ops::Range;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::Storage::FileSystem::WriteFile;
use windows_sys::Win32::System::Console::{GetConsoleMode, GetStdHandle, WriteConsoleW, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE};
use windows_sys::Win32::System::Memory::{VirtualAlloc, MEM_RESERVE, PAGE_READWRITE};
use windows_sys::Win32::System::SystemServices::IMAGE_TLS_DIRECTORY64;
use windows_sys::Win32::System::Threading::*;

pub(crate) mod callbacks;
mod faults;
pub(crate) use faults::{exit_at_once, Fault, nil_pointer_signal, watch_for_faults};
mod stack;
pub use stack::LEFT_FOR_AN_OVERFLOW;
pub(crate) use stack::{address_space, close, commit, deepest, gort_switch, guard, open, page, prepare};
#[cfg(go_debug)]
mod symbols;
#[cfg(go_debug)]
pub(crate) use symbols::look_for_symbols_beside_the_program;
mod threads;
pub(crate) use threads::{is_registered, push_running_stacks, set_stack_top, thread_registered, thread_unregistered};
pub(crate) mod walk;

pub const GOOS: &str = "windows";

macro_rules! linked_slice {
    ($section:literal, $t:ty) => {{
        #[used]
        #[link_section = concat!($section, "$a")]
        static START: usize = 0;
        #[used]
        #[link_section = concat!($section, "$z")]
        static STOP: usize = 0;
        let marker: usize;
        unsafe {
            #[cfg(target_arch = "x86_64")]
            std::arch::asm!("lea {}, [rip + {}]", out(reg) marker, sym START, options(nomem, nostack, preserves_flags));
            #[cfg(target_arch = "aarch64")]
            std::arch::asm!("adrp {0}, {1}", "add {0}, {0}, :lo12:{1}", out(reg) marker, sym START, options(nomem, nostack, preserves_flags));
        }
        let start = marker + std::mem::size_of_val(&START);
        let bytes = std::ptr::addr_of!(STOP) as usize - start;
        assert_eq!(bytes % std::mem::size_of::<$t>(), 0);
        unsafe { std::slice::from_raw_parts::<'static, $t>(start as *const $t, bytes / std::mem::size_of::<$t>()) }
    }};
}
pub(super) use linked_slice;

pub(crate) fn reserve(len: usize) -> *mut u8 {
    unsafe { VirtualAlloc(null(), len, MEM_RESERVE, PAGE_READWRITE).cast() }
}

pub(crate) fn thread_locals_off_stack() -> Option<Range<*mut u8>> {
    extern "C" {
        static _tls_used: IMAGE_TLS_DIRECTORY64;
    }
    unsafe {
        let slots: *const *mut u8;
        #[cfg(target_arch = "x86_64")]
        std::arch::asm!("mov {}, gs:[0x58]", out(reg) slots, options(readonly, nostack, preserves_flags));
        #[cfg(target_arch = "aarch64")]
        std::arch::asm!("ldr {}, [x18, #0x58]", out(reg) slots, options(readonly, nostack, preserves_flags));
        let tls = &_tls_used;
        let index = *(tls.AddressOfIndex as *const u32);
        let base = *slots.add(index as usize);
        let len = (tls.EndAddressOfRawData - tls.StartAddressOfRawData) as usize + tls.SizeOfZeroFill as usize;
        Some(base..base.add(len))
    }
}

fn owned(handle: HANDLE) -> OwnedHandle {
    assert!(!handle.is_null(), "go2rust: {}", std::io::Error::last_os_error());
    unsafe { OwnedHandle::from_raw_handle(handle) }
}

this_thread! {
    static ON_THREAD_DETACH: std::cell::Cell<Option<extern "C" fn()>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn after_thread_locals_drop(f: extern "C" fn()) {
    ON_THREAD_DETACH.set(Some(f));
}

#[used]
#[link_section = ".CRT$XLY"]
static THREAD_DETACH: unsafe extern "system" fn(*mut c_void, u32, *mut c_void) = thread_detach;

unsafe extern "system" fn thread_detach(_: *mut c_void, reason: u32, _: *mut c_void) {
    if reason == windows_sys::Win32::System::SystemServices::DLL_THREAD_DETACH {
        if let Some(f) = ON_THREAD_DETACH.with(std::cell::Cell::take) {
            f();
        }
    }
}

pub struct Thread(OwnedHandle);

pub(crate) fn spawn(stack: usize, arg: *mut c_void) -> Thread {
    unsafe extern "system" fn start(arg: *mut c_void) -> u32 {
        crate::gc::start(arg);
        0
    }
    let thread = unsafe { CreateThread(null(), stack, Some(start), arg, STACK_SIZE_PARAM_IS_A_RESERVATION, null_mut()) };
    if thread.is_null() {
        let err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        let have = crate::gc::threads();
        end_the_program(&format!("runtime: failed to create new OS thread (have {have} already; errno={err})\nfatal error: runtime.newosproc\n"));
    }
    Thread(owned(thread))
}

impl Thread {
    pub fn join(self) {
        assert_eq!(unsafe { WaitForSingleObject(self.0.as_raw_handle(), INFINITE) }, WAIT_OBJECT_0);
    }

    pub fn detach(self) {}
}

pub(crate) fn prepare_process() {
    prevent_error_dialogs();
    long_paths_work();
    crate::native::runtime::NumCPU();
    unsafe { SetProcessPriorityBoost(GetCurrentProcess(), 1) };
}

fn prevent_error_dialogs() {
    use windows_sys::Win32::System::Diagnostics::Debug::{GetErrorMode, SetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX};
    use windows_sys::Win32::System::ErrorReporting::{WerGetFlags, WerSetFlags, WER_FAULT_REPORTING_NO_UI};
    unsafe {
        SetErrorMode(GetErrorMode() | SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
        let mut flags = 0;
        WerGetFlags(GetCurrentProcess(), &mut flags);
        WerSetFlags(flags | WER_FAULT_REPORTING_NO_UI);
    }
}

pub(crate) fn long_paths_work() -> bool {
    use windows_sys::Win32::System::SystemInformation::OSVERSIONINFOW;
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(info: *mut OSVERSIONINFOW) -> i32;
        fn RtlGetCurrentPeb() -> *mut PEB;
    }
    const FIRST_BUILD: (u32, u32, u32) = (10, 0, 15063);
    const IS_LONG_PATH_AWARE_PROCESS: u8 = 0x80;
    static WORK: OnceLock<bool> = OnceLock::new();
    *WORK.get_or_init(|| unsafe {
        let mut info = OSVERSIONINFOW { dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32, ..Default::default() };
        RtlGetVersion(&mut info);
        let work = (info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber) >= FIRST_BUILD;
        if work {
            (*RtlGetCurrentPeb()).Reserved2[0] |= IS_LONG_PATH_AWARE_PROCESS;
        }
        work
    })
}

pub(crate) fn limit_on_processors_at_start(_followed_later: bool) -> Option<f64> {
    None
}

pub(crate) fn limit_on_processors() -> Option<f64> {
    None
}

pub(crate) fn usable_processors() -> isize {
    let (mut own, mut all) = (0, 0);
    let known = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut own, &mut all) } != 0;
    if known && own != 0 {
        own.count_ones() as isize
    } else {
        std::thread::available_parallelism().map_or(1, |n| n.get() as isize)
    }
}

pub(crate) fn report_out_of_memory() {
    extern "C" {
        fn GC_set_oom_fn(f: extern "C" fn(usize) -> *mut c_void);
    }
    extern "C" fn no_object(_: usize) -> *mut c_void {
        end_without_memory()
    }
    unsafe { GC_set_oom_fn(no_object) };
}

pub(crate) fn end_without_memory() -> ! {
    end_the_program("fatal error: out of memory\n")
}

pub(crate) fn write_report(report: &[u8]) {
    unsafe { WriteFile(GetStdHandle(STD_ERROR_HANDLE), report.as_ptr(), report.len() as u32, &mut 0, null_mut()) };
}

fn end_the_program(report: &str) -> ! {
    crate::panic::start_crash();
    static REPORTER: AtomicU32 = AtomicU32::new(0);
    static REPORTED: AtomicBool = AtomicBool::new(false);
    let this_thread = unsafe { GetCurrentThreadId() };
    let reporter = REPORTER.compare_exchange(0, this_thread, Ordering::SeqCst, Ordering::SeqCst);
    if reporter.is_err_and(|id| id != this_thread) {
        loop {
            unsafe { Sleep(INFINITE) };
        }
    }
    if !REPORTED.load(Ordering::SeqCst) {
        write_report(report.as_bytes());
        REPORTED.store(true, Ordering::SeqCst);
    }
    exit_at_once(2)
}

fn write_bytes(out: &mut impl Write, terminal: bool, bytes: &[u8]) -> std::io::Result<()> {
    if !terminal {
        return out.write_all(bytes);
    }
    for chunk in bytes.utf8_chunks() {
        out.write_all(chunk.valid().as_bytes())?;
        for _ in chunk.invalid() {
            out.write_all("�".as_bytes())?;
        }
    }
    Ok(())
}

pub fn write_fd(fd: i32, bytes: &[u8]) -> isize {
    let result = match fd {
        1 => write_bytes(&mut std::io::stdout().lock(), std::io::stdout().is_terminal(), bytes),
        2 => write_bytes(&mut std::io::stderr().lock(), std::io::stderr().is_terminal(), bytes),
        _ => panic!("go2rust: unexpected standard descriptor {fd}"),
    };
    match result {
        Ok(()) => bytes.len() as isize,
        Err(e) => -(e.raw_os_error().unwrap_or(5) as isize),
    }
}

pub(crate) fn write_stdout(bytes: &[u8]) {
    static CONSOLE: OnceLock<bool> = OnceLock::new();
    let stdout = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    if stdout.is_null() || stdout == INVALID_HANDLE_VALUE {
        return;
    }
    let console = *CONSOLE.get_or_init(|| unsafe { GetConsoleMode(stdout, &mut 0) } != 0);
    if console {
        return write_console(stdout, bytes);
    }
    let _ = ManuallyDrop::new(unsafe { std::fs::File::from_raw_handle(stdout) }).write_all(bytes);
}

fn write_console(console: HANDLE, bytes: &[u8]) {
    const MOST_AT_ONCE: usize = 16000;
    static UNFINISHED: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let mut unfinished = UNFINISHED.lock().unwrap_or_else(|e| e.into_inner());
    unfinished.extend_from_slice(bytes);
    let text = crate::string::take_finished_characters(&mut unfinished);
    let mut text = &text[..];
    while !text.is_empty() {
        let mut written = 0;
        let length = text.len().min(MOST_AT_ONCE) as u32;
        if unsafe { WriteConsoleW(console, text.as_ptr().cast(), length, &mut written, null()) } == 0 {
            return;
        }
        text = &text[written as usize..];
    }
}

pub fn debug_write(fd: usize, p: crate::mem::UPtr, n: i32) -> i32 {
    if n == 0 {
        return 0;
    }
    write_fd(fd as i32, unsafe { std::slice::from_raw_parts(p.p.cast(), n as usize) }) as i32
}

pub(crate) struct Alarm(OnceLock<(OwnedHandle, OwnedHandle)>);

impl Alarm {
    pub(crate) const fn new() -> Self {
        Self(OnceLock::new())
    }

    pub(crate) fn ring<T>(&self, _: &MutexGuard<T>) {
        if let Some((event, _)) = self.0.get() {
            assert_ne!(unsafe { SetEvent(event.as_raw_handle()) }, 0);
        }
    }

    pub(crate) fn wait<'a, T>(&self, lock: &'a Mutex<T>, held: MutexGuard<'a, T>, longest: Option<Duration>) -> MutexGuard<'a, T> {
        let (event, timer) = self.0.get_or_init(|| unsafe {
            let event = owned(CreateEventW(null(), 0, 0, null()));
            ring_when_the_computer_wakes(event.as_raw_handle());
            (event, owned(CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS)))
        });
        let handles = [event.as_raw_handle(), timer.as_raw_handle()];
        if let Some(d) = longest {
            let due = -(d.as_nanos().div_ceil(100).clamp(1, i64::MAX as u128) as i64);
            assert_ne!(unsafe { SetWaitableTimer(handles[1], &due, 0, None, null(), 0) }, 0);
        }
        drop(held);
        let count = 1 + u32::from(longest.is_some());
        let result = unsafe { WaitForMultipleObjects(count, handles.as_ptr(), 0, INFINITE) };
        assert!(result < count, "go2rust: timer wait failed");
        lock.lock().unwrap_or_else(|e| e.into_inner())
    }
}

unsafe extern "system" fn computer_woke(event: *const c_void, _: u32, _: *const c_void) -> u32 {
    SetEvent(event.cast_mut());
    0
}

fn ring_when_the_computer_wakes(event: HANDLE) {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
    use windows_sys::Win32::System::Power::DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS;
    type Register = unsafe extern "system" fn(u32, *const DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, *mut *mut c_void) -> u32;
    const DEVICE_NOTIFY_CALLBACK: u32 = 2;
    unsafe {
        let library = LoadLibraryExW(windows_sys::w!("powrprof.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if library.is_null() {
            return;
        }
        let Some(register) = GetProcAddress(library, windows_sys::s!("PowerRegisterSuspendResumeNotification")) else {
            return;
        };
        let register: Register = std::mem::transmute(register);
        let parameters = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(computer_woke), Context: event };
        let mut registration = null_mut();
        register(DEVICE_NOTIFY_CALLBACK, &parameters, &mut registration);
    }
}

pub(crate) struct Wake(OwnedHandle);

impl Wake {
    pub(crate) fn new() -> std::io::Result<Self> {
        let h = unsafe { CreateEventW(null(), 0, 0, null()) };
        if h.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self(owned(h)))
    }

    pub(crate) fn wake(&self) {
        assert_ne!(unsafe { SetEvent(self.0.as_raw_handle()) }, 0);
    }

    pub(crate) fn wait(&self) {
        assert_eq!(unsafe { WaitForSingleObject(self.0.as_raw_handle(), INFINITE) }, WAIT_OBJECT_0);
    }
}

unsafe extern "system" fn console_event(event: u32) -> i32 {
    use windows_sys::Win32::System::Console::*;
    let signal = match event {
        CTRL_C_EVENT | CTRL_BREAK_EVENT => 2,
        CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT => 15,
        _ => return 0,
    };
    if !crate::native::os_signal::wants(signal) {
        return 0;
    }
    crate::native::os_signal::caught(signal);
    if signal == 15 {
        Sleep(INFINITE);
    }
    1
}

pub(crate) fn set_signal(_sig: i32, action: super::Disposition) {
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
    match action {
        super::Disposition::Catch => {
            static INSTALLED: std::sync::Once = std::sync::Once::new();
            INSTALLED.call_once(|| assert_ne!(unsafe { SetConsoleCtrlHandler(Some(console_event), 1) }, 0));
        }
        super::Disposition::Ignore | super::Disposition::Default => {}
    }
}

#[test]
fn console_replaces_each_invalid_byte_and_redirection_preserves_it() {
    let input = b"ok\xff\xc3\xa9\xe2\x82";
    let mut out = Vec::new();
    write_bytes(&mut out, true, input).unwrap();
    assert_eq!(out, "ok�é��".as_bytes());
    out.clear();
    write_bytes(&mut out, false, input).unwrap();
    assert_eq!(out, input);
}

#[test]
fn a_waking_computer_ends_a_long_wait() {
    static ALARM: Alarm = Alarm::new();
    static LOCK: Mutex<()> = Mutex::new(());
    let waiter = std::thread::spawn(|| drop(ALARM.wait(&LOCK, LOCK.lock().unwrap(), Some(Duration::from_secs(3600)))));
    let event = loop {
        if let Some((event, _)) = ALARM.0.get() {
            break event;
        }
        std::thread::yield_now();
    };
    unsafe { computer_woke(event.as_raw_handle(), 0, null()) };
    waiter.join().unwrap();
}

/// The part of the program's memory that holds the constant at `known`.
pub(crate) fn constants_around(known: usize) -> Range<usize> {
    use windows_sys::Win32::System::Diagnostics::Debug::{IMAGE_NT_HEADERS64, IMAGE_SECTION_HEADER};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::SystemServices::IMAGE_DOS_HEADER;
    // SAFETY: the program's module handle is where Windows loaded it, and
    // it starts with its headers, whose sections follow the optional one.
    unsafe {
        let program = GetModuleHandleW(std::ptr::null()) as usize;
        let headers = (program + (*(program as *const IMAGE_DOS_HEADER)).e_lfanew as usize) as *const IMAGE_NT_HEADERS64;
        let file = (*headers).FileHeader;
        let sections = (&raw const (*headers).OptionalHeader as usize + file.SizeOfOptionalHeader as usize) as *const IMAGE_SECTION_HEADER;
        for i in 0..file.NumberOfSections as usize {
            let section = sections.add(i).read_unaligned();
            let start = program + section.VirtualAddress as usize;
            let part = start..start + section.Misc.VirtualSize as usize;
            if part.contains(&known) {
                return part;
            }
        }
    }
    known..known
}
