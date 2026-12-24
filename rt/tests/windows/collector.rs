use std::ffi::{c_char, c_void};
use std::os::windows::io::AsRawHandle;
use std::process::{Command, Stdio};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::Threading::WaitForSingleObject;

extern "C" {
    fn GC_set_max_heap_size(size: usize);
    fn GC_get_heap_size() -> usize;
    fn GC_malloc(size: usize) -> *mut c_void;
    fn GC_get_abort_func() -> extern "C" fn(*const c_char);
}

pub fn child() {
    let arg = std::env::args().nth(1);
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

pub fn errors() {
    for (arg, code, message) in [("collector-report", 0, "collector test"), ("collector-limit", 2, "fatal error: out of memory")] {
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
}
