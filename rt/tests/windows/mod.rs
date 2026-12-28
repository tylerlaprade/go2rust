use crate::{load, recovers};
use std::ffi::{c_char, c_void};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::process::{Command, Stdio};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::Threading::WaitForSingleObject;

extern "C" {
    fn GC_set_max_heap_size(size: usize);
    fn GC_get_heap_size() -> usize;
    fn GC_malloc(size: usize) -> *mut c_void;
    fn GC_get_version() -> u32;
    fn GC_get_abort_func() -> extern "C" fn(*const c_char);
    fn GC_get_push_other_roots() -> extern "C" fn();
    fn GC_set_push_other_roots(f: extern "C" fn());
    fn GC_push_all_eager(low: *mut c_void, high: *mut c_void);
}

pub fn threads() -> std::collections::BTreeSet<u32> {
    use windows_sys::Win32::Foundation::{ERROR_NO_MORE_FILES, GetLastError, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    let mut ids = std::collections::BTreeSet::new();
    unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        assert_ne!(handle, INVALID_HANDLE_VALUE);
        let snapshot = OwnedHandle::from_raw_handle(handle);
        let mut thread = THREADENTRY32 { dwSize: std::mem::size_of::<THREADENTRY32>() as u32, ..Default::default() };
        assert_ne!(Thread32First(snapshot.as_raw_handle(), &mut thread), 0);
        loop {
            if thread.th32OwnerProcessID == GetCurrentProcessId() {
                ids.insert(thread.th32ThreadID);
            }
            if Thread32Next(snapshot.as_raw_handle(), &mut thread) == 0 {
                assert_eq!(GetLastError(), ERROR_NO_MORE_FILES);
                break;
            }
        }
    }
    ids
}

pub fn child() {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("first-thread-holds") {
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        static COLLECTED: AtomicBool = AtomicBool::new(false);
        let object = std::hint::black_box(Box::into_raw(Box::new([7usize; 64])));
        gort::gc::spawn(1 << 20, || {
            for _ in 0..10 {
                gort::gc::collect();
                for _ in 0..1000 {
                    std::hint::black_box(Box::into_raw(Box::new([usize::MAX; 64])));
                }
            }
            COLLECTED.store(true, SeqCst);
        });
        while !COLLECTED.load(SeqCst) {
            std::thread::yield_now();
        }
        if unsafe { *std::hint::black_box(object) } != [7; 64] {
            eprintln!("the object the first thread held was freed");
            std::process::exit(1);
        }
        std::process::exit(0);
    }
    if arg.as_deref() == Some("one-processor") {
        assert_eq!(gort::native::runtime::NumCPU(), 1);
        std::process::exit(0);
    }
    if arg.as_deref() == Some("fewer-processors-later") {
        let usable = usable_processors();
        use_processors(1);
        assert_eq!(gort::native::runtime::NumCPU(), usable.count_ones() as isize);
        std::process::exit(0);
    }
    if arg.as_deref() == Some("console") {
        gort::sched::run_main(|| {
            print_to_a_console();
            std::process::exit(0);
        });
    }
    if arg.as_deref() == Some("io-deadline") {
        use gort::native::internal_poll::*;
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED;
        gort::sched::run_main(|| {
            let file = std::fs::File::options().read(true).custom_flags(FILE_FLAG_OVERLAPPED).open(std::env::current_exe().unwrap()).unwrap();
            runtime_pollServerInit();
            let (context, err) = runtime_pollOpen(gort::Uintptr(file.as_raw_handle() as usize));
            assert_eq!(err, 0);
            let read = b'r' as isize;
            runtime_pollSetDeadline(context, 100_000_000, read);
            assert_eq!(runtime_pollWait(context, read), 2);
            runtime_pollClose(context);
            std::process::exit(0);
        });
    }
    if arg.as_deref() == Some("vanishing-memory") {
        gort::sched::run_main(|| {
            for _ in 0..100 {
                collect_while_memory_vanishes();
            }
            std::process::exit(0);
        });
    }
    if let Some(words) = arg.as_deref().and_then(|a| a.strip_prefix("overflow-")) {
        let overflow = OVERFLOWS.iter().find(|(size, _)| size.to_string() == words).unwrap().1;
        gort::sched::run_main(move || {
            gort::gc::spawn(1 << 20, move || unsafe {
                use windows_sys::Win32::System::Threading::{ConvertThreadToFiber, CreateFiber, SwitchToFiber};
                assert!(!ConvertThreadToFiber(std::ptr::null()).is_null());
                let fiber = CreateFiber(1 << 20, Some(overflow_with_the_least_stack), (&raw const overflow).cast());
                assert!(!fiber.is_null());
                SwitchToFiber(fiber);
            });
            loop {
                std::thread::park();
            }
        });
    }
    if arg.as_deref() == Some("library-crash-on-a-goroutine") {
        on_a_goroutine(crash_in_a_library);
    }
    if arg.as_deref() == Some("library-that-goes-on-after-an-illegal-instruction") {
        on_a_goroutine(go_on_after_an_illegal_instruction);
    }
    if arg.as_deref() == Some("library-crash-on-a-thread") {
        gort::sched::run_main(|| {
            gort::gc::spawn(1 << 20, crash_in_a_library).join();
            std::process::exit(0);
        });
    }
    if let Some((_, before, _)) = STACKS_THAT_OVERFLOW.iter().find(|(name, ..)| arg.as_deref() == Some(*name)) {
        gort::sched::run_main(|| {
            before();
            finish_on_a_goroutine(|| {
                overflow::<64>(0);
            });
        });
    }
    if arg.as_deref() == Some("goroutine-that-starts-coroutines") {
        on_a_goroutine(|| {
            for depth in [5, 10, 20, 5, 2000, 5, 2000] {
                gort::sched::coroswitch(gort::sched::new_coro(move |_| drop(descend(depth))));
                check_the_stack_limit();
            }
        });
    }
    if arg.as_deref() == Some("stack-without-memory") {
        on_a_goroutine(|| {
            limit_memory(200 << 20);
            overflow::<64>(0);
        });
    }
    if arg.as_deref() == Some("stacks-without-memory") {
        on_a_goroutine(|| {
            limit_memory(100 << 20);
            block_goroutines(1 << 20);
        });
    }
    if arg.as_deref() == Some("heap-without-memory") {
        on_a_goroutine(|| {
            limit_memory(100 << 20);
            for _ in 0..8 {
                gort::func::go_spawn(|| {
                    let mut kept = Vec::new();
                    loop {
                        kept.push(vec![1u8; 1 << 16]);
                    }
                });
            }
            gort::Chan::<bool>::make(0).recv();
        });
    }
    if arg.as_deref() == Some("damaged-stack") {
        gort::sched::run_main(|| fault_on_a_damaged_stack());
    }
    if arg.as_deref() == Some("call-to-nowhere") {
        gort::sched::run_main(|| unsafe { std::mem::transmute::<usize, extern "C" fn()>(std::hint::black_box(0x1000))() });
    }
    if arg.as_deref() == Some("recoveries") {
        gort::sched::run_main(|| {
            recover_from_faults();
            assert_eq!(unsafe { lstrlenA(16 as *const u8) }, 0);
            recover_from_faults();
            recover_under_a_callback();
            recover_from_faults();
            std::process::exit(0);
        });
    }
    if arg.as_deref() == Some("collector-limit") {
        unsafe {
            let size = GC_get_heap_size();
            GC_set_max_heap_size(size);
            GC_malloc(size + 1);
        }
        panic!("allocation returned after exceeding the collector heap limit");
    }
    if arg.as_deref() == Some("collector-report") {
        unsafe { GC_get_abort_func()(c"collector test".as_ptr()) };
        std::process::exit(0);
    }
}

fn go_on_after_an_illegal_instruction() {
    use windows_sys::Win32::Foundation::EXCEPTION_ILLEGAL_INSTRUCTION;
    use windows_sys::Win32::System::Diagnostics::Debug::{AddVectoredExceptionHandler, EXCEPTION_CONTINUE_EXECUTION, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, FlushInstructionCache};
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    #[cfg(target_arch = "aarch64")]
    const ILLEGAL_THEN_RETURN: [u32; 2] = [0, 0xD65F_03C0];
    #[cfg(target_arch = "x86_64")]
    const ILLEGAL_THEN_RETURN: [u8; 3] = [0x0F, 0x0B, 0xC3];
    unsafe extern "system" fn step_past(info: *mut EXCEPTION_POINTERS) -> i32 {
        let (record, context) = unsafe { (&*(*info).ExceptionRecord, &mut *(*info).ContextRecord) };
        if record.ExceptionCode != EXCEPTION_ILLEGAL_INSTRUCTION {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        #[cfg(target_arch = "aarch64")]
        {
            context.Pc += 4;
        }
        #[cfg(target_arch = "x86_64")]
        {
            context.Rip += 2;
        }
        EXCEPTION_CONTINUE_EXECUTION
    }
    let size = std::mem::size_of_val(&ILLEGAL_THEN_RETURN);
    unsafe {
        let code = VirtualAlloc(std::ptr::null(), size, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
        assert!(!code.is_null());
        std::ptr::copy_nonoverlapping(ILLEGAL_THEN_RETURN.as_ptr().cast::<u8>(), code.cast(), size);
        assert_ne!(FlushInstructionCache(GetCurrentProcess(), code, size), 0);
        assert!(!AddVectoredExceptionHandler(0, Some(step_past)).is_null());
        std::mem::transmute::<*mut c_void, extern "C" fn()>(code)();
    }
}

pub fn a_library_may_go_on_after_an_illegal_instruction_on_arm() {
    let (code, report) = run_child("library-that-goes-on-after-an-illegal-instruction");
    let reports = report.matches("Exception 0xc000001d ").count();
    assert_eq!((code, reports), if cfg!(target_arch = "aarch64") { (Some(0), 0) } else { (Some(2), 1) }, "{report}");
}

pub fn collector_errors() {
    check_child("collector-report", 0, "collector test");
    check_child("collector-limit", 2, "fatal error: out of memory");
}

fn collect_while_memory_vanishes() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_NOACCESS, PAGE_READWRITE, VirtualAlloc, VirtualFree, VirtualProtect};
    const SIZE: usize = 4096;
    static PAGE: AtomicUsize = AtomicUsize::new(0);
    static SCANS: AtomicUsize = AtomicUsize::new(0);
    static OTHERS: AtomicUsize = AtomicUsize::new(0);
    extern "C" fn push_a_page_that_vanishes_once() {
        let page = PAGE.load(SeqCst) as *mut c_void;
        let access = if SCANS.fetch_add(1, SeqCst) == 0 { PAGE_NOACCESS } else { PAGE_READWRITE };
        let mut before = 0;
        unsafe {
            VirtualProtect(page, SIZE, access, &mut before);
            GC_push_all_eager(page, page.byte_add(SIZE));
            std::mem::transmute::<usize, extern "C" fn()>(OTHERS.load(SeqCst))();
        }
    }
    unsafe {
        let page = VirtualAlloc(std::ptr::null(), SIZE, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        assert!(!page.is_null());
        PAGE.store(page as usize, SeqCst);
        SCANS.store(0, SeqCst);
        let others = GC_get_push_other_roots();
        OTHERS.store(others as usize, SeqCst);
        GC_set_push_other_roots(push_a_page_that_vanishes_once);
        gort::gc::collect();
        GC_set_push_other_roots(others);
        assert!(SCANS.load(SeqCst) >= 2);
        assert_ne!(VirtualFree(page, 0, MEM_RELEASE), 0);
    }
}

pub fn the_collector_starts_again_when_memory_vanishes() {
    check_child("vanishing-memory", 0, "");
}

pub fn the_collector_is_the_version_whose_scan_was_read() {
    let version = unsafe { GC_get_version() };
    assert_eq!(
        (version >> 16, version >> 8 & 0xff, version & 0xff),
        (8, 2, 12),
        "the runtime scans threads in place of the collector's GC_default_push_other_roots: read what that does in this version, bring push_running_stacks up to it, then change the version here",
    );
}

pub fn threads_get_no_priority_boosts() {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessPriorityBoost};
    let mut off = 0;
    assert_ne!(unsafe { GetProcessPriorityBoost(GetCurrentProcess(), &mut off) }, 0);
    assert_ne!(off, 0, "Go turns priority boosts off; with them on, each thread the collector resumes can take the collecting thread's processor for a whole time slice");
}

pub fn crashes_open_no_dialogs() {
    use windows_sys::Win32::System::Diagnostics::Debug::{GetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX};
    use windows_sys::Win32::System::ErrorReporting::{WerGetFlags, WER_FAULT_REPORTING_NO_UI};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let modes = SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX;
    assert_eq!(unsafe { GetErrorMode() } & modes, modes);
    let mut flags = 0;
    assert_eq!(unsafe { WerGetFlags(GetCurrentProcess(), &mut flags) }, 0);
    assert_ne!(flags & WER_FAULT_REPORTING_NO_UI, 0);
}

pub fn the_first_thread_keeps_what_only_it_holds() {
    check_child("first-thread-holds", 0, "");
}

fn usable_processors() -> usize {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessAffinityMask};
    let (mut own, mut all) = (0, 0);
    assert_ne!(unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut own, &mut all) }, 0);
    own
}

fn use_processors(mask: usize) {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessAffinityMask};
    assert_ne!(unsafe { SetProcessAffinityMask(GetCurrentProcess(), mask) }, 0);
}

pub fn only_usable_processors_count() {
    let usable = usable_processors();
    use_processors(1);
    check_child("one-processor", 0, "");
    use_processors(usable);
}

pub fn processors_are_counted_at_the_start() {
    check_child("fewer-processors-later", 0, "");
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn lstrlenA(text: *const u8) -> i32;
}

fn recover_from_faults() {
    for address in (8..4096).step_by(8) {
        assert!(recovers(|| {
            assert!(recovers(|| {
                load(address);
            }));
            load(address);
        }));
    }
    assert!(!recovers(|| ()));
}

#[inline(never)]
fn fault_on_a_damaged_stack() {
    let mut here = 0usize;
    let words = std::hint::black_box(&raw mut here);
    let (mut low, mut high) = (0, 0);
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadStackLimits(&mut low, &mut high) };
    let damage: Vec<usize> = (0x7fff_0000..0x7fff_0100).collect();
    let above = (high - words as usize) / size_of::<usize>();
    unsafe { damage.as_ptr().copy_to(words, damage.len().min(above)) };
    std::hint::black_box(words);
    load(0x7fff_0000);
}

fn overflow<const WORDS: usize>(depth: usize) -> usize {
    let words = std::hint::black_box([depth; WORDS]);
    overflow::<WORDS>(depth + 1) + std::hint::black_box(&words)[depth % WORDS]
}

const OVERFLOWS: [(usize, fn(usize) -> usize); 4] = [(1, overflow::<1>), (64, overflow::<64>), (700, overflow::<700>), (6000, overflow::<6000>)];

#[cfg(target_arch = "x86_64")]
fn unsaved_tile_registers() -> u32 {
    use windows_sys::Win32::System::Diagnostics::Debug::GetEnabledXStateFeatures;
    const TILE_DATA: u64 = 1 << 18;
    if unsafe { GetEnabledXStateFeatures() } & TILE_DATA == 0 { 8 << 10 } else { 0 }
}

#[cfg(target_arch = "aarch64")]
fn unsaved_tile_registers() -> u32 {
    8 << 10
}

unsafe extern "system" fn overflow_with_the_least_stack(overflow: *mut c_void) {
    use windows_sys::Win32::System::Threading::SetThreadStackGuarantee;
    let least = gort::platform::LEFT_FOR_AN_OVERFLOW as u32 - unsaved_tile_registers();
    let (mut wanted, mut kept) = (least, 0);
    unsafe {
        assert_ne!(SetThreadStackGuarantee(&mut wanted), 0);
        assert_ne!(SetThreadStackGuarantee(&mut kept), 0);
        assert_eq!(kept, least);
        (*overflow.cast::<fn(usize) -> usize>())(0);
    }
}

pub fn a_stack_overflow_is_reported_on_every_processor() {
    for (words, _) in OVERFLOWS {
        let (code, report) = run_child(&format!("overflow-{words}"));
        assert_eq!(code, Some(2), "{words}: {report}");
        assert!(report.ends_with("fatal error: stack overflow\n"), "{words}: {report}");
    }
}

pub fn a_damaged_stack_ends_its_crash_report() {
    let (code, report) = run_child("damaged-stack");
    assert_eq!(code, Some(2), "{report}");
    assert!(report.contains("unexpected fault address 0x7fff0000\nfatal error: fault\n[signal 0xc0000005 code=0x0 "), "{report}");
}

pub fn a_call_to_nowhere_is_reported() {
    let (code, report) = run_child("call-to-nowhere");
    assert_eq!(code, Some(2), "{report}");
    assert!(report.contains("Exception 0xc0000005 0x8 0x1000 0x1000\nPC=0x1000\n"), "{report}");
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlFillMemory(to: *mut u8, length: usize, fill: i32);
}

fn crash_in_a_library() {
    unsafe { RtlFillMemory(std::hint::black_box(16 as *mut u8), 8, 1) };
}

fn finish_on_a_goroutine(f: fn()) {
    let done: gort::Chan<bool> = gort::Chan::make(0);
    let ended = done.clone();
    gort::func::go_spawn(move || {
        f();
        ended.send(true);
    });
    done.recv();
}

fn on_a_goroutine(f: fn()) -> ! {
    gort::sched::run_main(move || {
        finish_on_a_goroutine(f);
        std::process::exit(0);
    })
}

fn block_goroutines(count: usize) -> gort::Chan<bool> {
    let started: gort::Chan<bool> = gort::Chan::make(0);
    let stop: gort::Chan<bool> = gort::Chan::make(0);
    for _ in 0..count {
        let (started, stop) = (started.clone(), stop.clone());
        gort::func::go_spawn(move || {
            started.send(true);
            stop.recv();
            started.send(true);
        });
    }
    (0..count).for_each(|_| drop(started.recv()));
    stop.close();
    started
}

const LARGE_STACKS: usize = 16384;

fn finish_shallow() {
    finish_on_a_goroutine(|| ());
}

#[inline(never)]
fn descend(left: usize) -> usize {
    let words = std::hint::black_box([left; 512]);
    if left == 0 { 0 } else { descend(left - 1) + std::hint::black_box(&words)[0] }
}

fn finish_at<const DEPTH: usize>() {
    finish_on_a_goroutine(|| assert_eq!(descend(DEPTH), DEPTH * (DEPTH + 1) / 2));
}

fn stack_limit() -> usize {
    let limit;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        std::arch::asm!("mov {}, gs:[0x10]", out(reg) limit);
        #[cfg(target_arch = "aarch64")]
        std::arch::asm!("ldr {}, [x18, #0x10]", out(reg) limit);
    }
    limit
}

fn check_the_stack_limit() {
    let (mut low, mut high) = (0, 0);
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadStackLimits(&mut low, &mut high) };
    let (limit, here) = (stack_limit(), (&raw const low) as usize);
    assert!((low..here).contains(&limit), "the limit of a stack from {low:#x} to {high:#x}, in use down to {here:#x}, became {limit:#x}");
}

pub fn a_goroutine_keeps_its_stack_when_it_starts_coroutines() {
    let (code, report) = run_child("goroutine-that-starts-coroutines");
    assert_eq!(code, Some(0), "{report}");
}

const STACKS_THAT_OVERFLOW: [(&str, fn(), usize); 6] = [
    ("new-stack-overflows", || (), 1_000_000_000),
    ("reused-stack-overflows", finish_shallow, 1_000_000_000),
    ("partly-used-stack-overflows", finish_at::<100>, 1_000_000_000),
    ("stack-given-back-overflows", finish_at::<2000>, 1_000_000_000),
    ("stack-among-many-overflows", || drop(block_goroutines(LARGE_STACKS)), 256 << 20),
    ("stack-after-many-overflows", || {
        let ended = block_goroutines(LARGE_STACKS + 100);
        (0..LARGE_STACKS + 100).for_each(|_| drop(ended.recv()));
    }, 1_000_000_000),
];

pub fn overflows_of_every_kind_of_stack_are_reported() {
    for (name, _, limit) in STACKS_THAT_OVERFLOW {
        let (code, report) = run_child(name);
        assert_eq!(code, Some(2), "{name}: {report}");
        assert!(report.starts_with(&format!("runtime: goroutine stack exceeds {limit}-byte limit\n")), "{name}: {report}");
        assert!(report.ends_with("fatal error: stack overflow\n"), "{name}: {report}");
    }
}

fn limit_memory(bytes: usize) {
    use windows_sys::Win32::System::JobObjects::*;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
    limits.ProcessMemoryLimit = bytes;
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        assert!(!job.is_null());
        assert_ne!(SetInformationJobObject(job, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32), 0);
        assert_ne!(AssignProcessToJobObject(job, GetCurrentProcess()), 0);
    }
}

pub fn stacks_that_get_no_memory_end_the_program() {
    for name in ["stack-without-memory", "stacks-without-memory", "heap-without-memory"] {
        for _ in 0..20 {
            let (code, report) = run_child(name);
            assert_eq!(code, Some(2), "{name}: {report}");
            let no_new_thread = report.starts_with("runtime: failed to create new OS thread") && report.lines().count() == 2;
            assert!(report == "fatal error: out of memory\n" || no_new_thread, "{name}: {report}");
        }
    }
}

pub fn crashes_in_libraries_are_reported_on_every_stack() {
    for name in ["library-crash-on-a-goroutine", "library-crash-on-a-thread"] {
        let (code, report) = run_child(name);
        assert_eq!(code, Some(2), "{name}: {report}");
        assert_eq!(report.matches("Exception 0xc0000005 0x1 0x10 0x").count(), 1, "{name}: {report}");
    }
}

unsafe extern "system" fn call_once(_: *mut windows_sys::Win32::System::Threading::INIT_ONCE, body: *mut c_void, _: *mut *mut c_void) -> i32 {
    let body = unsafe { &mut *body.cast::<Option<&mut dyn FnMut()>>() };
    body.take().unwrap()();
    1
}

fn call_through_windows(mut body: impl FnMut()) {
    use windows_sys::Win32::System::Threading::{INIT_ONCE, InitOnceExecuteOnce};
    let mut body: Option<&mut dyn FnMut()> = Some(&mut body);
    let mut once = INIT_ONCE::default();
    assert_ne!(unsafe { InitOnceExecuteOnce(&mut once, Some(call_once), (&raw mut body).cast(), std::ptr::null_mut()) }, 0);
    assert!(body.is_none());
}

fn recover_under_a_callback() {
    for _ in 0..100 {
        let mut inside = false;
        assert!(recovers(|| {
            call_through_windows(|| inside = recovers(|| call_through_windows(recover_from_faults_once)));
            load(16);
        }));
        assert!(!inside);
    }
}

fn recover_from_faults_once() {
    assert!(recovers(|| {
        load(24);
    }));
}

pub fn faults_are_recovered_under_windows_own_code() {
    check_child("recoveries", 0, "");
}

pub fn a_debugger_sees_faults_and_lets_them_be_recovered() {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::Foundation::{CloseHandle, DBG_CONTINUE, DBG_EXCEPTION_NOT_HANDLED, EXCEPTION_ACCESS_VIOLATION, EXCEPTION_BREAKPOINT};
    use windows_sys::Win32::System::Diagnostics::Debug::*;
    use windows_sys::Win32::System::Threading::DEBUG_ONLY_THIS_PROCESS;
    let mut child = Command::new(std::env::current_exe().unwrap()).arg("recoveries").creation_flags(DEBUG_ONLY_THIS_PROCESS).spawn().unwrap();
    let mut faults = 0;
    loop {
        let mut event = DEBUG_EVENT::default();
        assert_ne!(unsafe { WaitForDebugEvent(&mut event, 60_000) }, 0, "no debug event for a minute");
        let mut answer = DBG_CONTINUE;
        match event.dwDebugEventCode {
            CREATE_PROCESS_DEBUG_EVENT => unsafe {
                CloseHandle(event.u.CreateProcessInfo.hFile);
            },
            LOAD_DLL_DEBUG_EVENT => unsafe {
                CloseHandle(event.u.LoadDll.hFile);
            },
            EXCEPTION_DEBUG_EVENT => {
                let exception = unsafe { event.u.Exception };
                assert_ne!(exception.dwFirstChance, 0, "nothing handled exception {:#x}", exception.ExceptionRecord.ExceptionCode);
                if exception.ExceptionRecord.ExceptionCode == EXCEPTION_ACCESS_VIOLATION {
                    faults += 1;
                }
                if exception.ExceptionRecord.ExceptionCode != EXCEPTION_BREAKPOINT {
                    answer = DBG_EXCEPTION_NOT_HANDLED;
                }
            }
            _ => {}
        }
        assert_ne!(unsafe { ContinueDebugEvent(event.dwProcessId, event.dwThreadId, answer) }, 0);
        if event.dwDebugEventCode == EXIT_PROCESS_DEBUG_EVENT {
            break;
        }
    }
    assert_eq!(child.wait().unwrap().code(), Some(0));
    assert!(faults > 3000, "the debugger saw {faults} faults");
}

fn print_to_a_console() {
    use gort::{args, fmt, GoString};
    use windows_sys::Win32::System::Console::*;
    const CODE_PAGE_WITHOUT_UTF_8: u32 = 437;
    let screen = unsafe {
        FreeConsole();
        assert_ne!(AllocConsole(), 0, "{}", std::io::Error::last_os_error());
        assert_ne!(SetConsoleOutputCP(CODE_PAGE_WITHOUT_UTF_8), 0, "{}", std::io::Error::last_os_error());
        let screen = std::fs::File::options().read(true).write(true).open("CONOUT$").unwrap();
        assert_ne!(SetStdHandle(STD_OUTPUT_HANDLE, screen.as_raw_handle()), 0, "{}", std::io::Error::last_os_error());
        screen
    };
    let row_above_the_cursor = |rows: i16| unsafe {
        let mut at: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed();
        assert_ne!(GetConsoleScreenBufferInfo(screen.as_raw_handle(), &mut at), 0);
        let mut row = vec![0; at.dwSize.X as usize];
        let mut read = 0;
        let start = COORD { X: 0, Y: at.dwCursorPosition.Y - rows };
        assert_ne!(ReadConsoleOutputCharacterW(screen.as_raw_handle(), row.as_mut_ptr(), row.len() as u32, start, &mut read), 0);
        String::from_utf16(&row[..read as usize]).unwrap().trim_end().to_string()
    };
    let more_than_one_write: String = (0..10000).map(|n| format!("{n}\n")).collect();
    fmt::Print(args![GoString::from_bytes(more_than_one_write.as_bytes())]);
    fmt::Print(args![GoString::from_bytes(b"caf\xc3")]);
    assert_eq!(row_above_the_cursor(0), "caf");
    fmt::Print(args![GoString::from_bytes(b"\xa9")]);
    assert_eq!(row_above_the_cursor(0), "caf\u{e9}");
    assert_eq!(row_above_the_cursor(1), "9999");
    assert_eq!(row_above_the_cursor(2), "9998");
}

pub fn a_console_shows_whole_characters() {
    check_child("console", 0, "");
}

pub fn first_io_deadline() {
    check_child("io-deadline", 0, "");
}

fn check_child(arg: &str, code: i32, message: &str) {
    let (exit, stderr) = run_child(arg);
    assert_eq!(exit, Some(code), "{arg}: {stderr}");
    assert_eq!(stderr.trim(), message, "{arg}");
}

fn run_child(arg: &str) -> (Option<i32>, String) {
    let mut child = Command::new(std::env::current_exe().unwrap()).arg(arg).stderr(Stdio::piped()).spawn().unwrap();
    let status = unsafe { WaitForSingleObject(child.as_raw_handle(), 10000) };
    if status != WAIT_OBJECT_0 {
        child.kill().unwrap();
        child.wait().unwrap();
        panic!("{arg} did not exit, wait status {status}");
    }
    let output = child.wait_with_output().unwrap();
    (output.status.code(), String::from_utf8_lossy(&output.stderr).into_owned())
}

pub fn missing_crash_lines() {
    use gort::lines::explain_missing_lines;
    let known = "goroutine 1 [running]:\nmain.main()\n\tmain.go:7\n";
    let missing = "main.f()\n\t?:0\n";
    assert_eq!(explain_missing_lines(known.to_string()), known);
    let report = explain_missing_lines(format!("{known}{missing}{missing}"));
    assert_eq!(report.matches("column numbers").count(), 1);
    assert!(report.starts_with(&format!("{known}{missing}{missing}")));
}
