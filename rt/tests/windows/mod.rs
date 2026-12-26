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
    if arg.as_deref() == Some("io-deadline") {
        use gort::native::internal_poll::*;
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OVERLAPPED;
        gort::sched::run_main(|| {
            let file = std::fs::File::options().read(true).custom_flags(FILE_FLAG_OVERLAPPED).open(std::env::current_exe().unwrap()).unwrap();
            runtime_pollServerInit();
            let (context, err) = runtime_pollOpen(file.as_raw_handle() as usize);
            assert_eq!(err, 0);
            let read = b'r' as isize;
            runtime_pollSetDeadline(context, 100_000_000, read);
            assert_eq!(runtime_pollWait(context, read), 2);
            runtime_pollClose(context);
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

pub fn collector_errors() {
    check_child("collector-report", 0, "collector test");
    check_child("collector-limit", 2, "fatal error: out of memory");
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

pub fn first_io_deadline() {
    check_child("io-deadline", 0, "");
}

fn check_child(arg: &str, code: i32, message: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap()).arg(arg).stderr(Stdio::piped()).spawn().unwrap();
    let status = unsafe { WaitForSingleObject(child.as_raw_handle(), 10000) };
    if status != WAIT_OBJECT_0 {
        child.kill().unwrap();
        child.wait().unwrap();
        panic!("{arg} did not exit, wait status {status}");
    }
    let output = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(code), "{arg}: {stderr}");
    assert_eq!(stderr.trim(), message, "{arg}");
}

pub fn missing_crash_lines() {
    use gort::lines::{panic_traceback, traceback, GoFrame};
    let frame = GoFrame { function: "main.main", file: "main.go", line: 7 };
    let missing = GoFrame { line: 0, ..frame };
    assert_eq!(panic_traceback(&[frame]), traceback(&[frame]));
    assert!(!traceback(&[missing]).contains("column numbers"));
    let report = panic_traceback(&[missing, frame, missing]);
    assert_eq!(report.matches("column numbers").count(), 1);
    assert!(report.contains("?:0"));
    assert!(report.contains("main.go:7"));
}
