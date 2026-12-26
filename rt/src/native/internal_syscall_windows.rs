use crate::string::GoString;
use windows_sys::Win32::System::{Performance, SystemInformation};

pub fn GetSystemDirectory() -> GoString {
    let mut buf = vec![0; 261];
    let n = unsafe { SystemInformation::GetSystemDirectoryA(buf.as_mut_ptr(), 260) } as usize;
    assert!((1..=260).contains(&n), "Unable to determine system directory");
    buf[n] = b'\\';
    buf.truncate(n + 1);
    GoString::from_vec(buf)
}

pub fn CanUseLongPaths() -> bool {
    crate::platform::long_paths_work()
}

pub fn QueryPerformanceCounter() -> i64 {
    let mut counter = 0;
    assert_ne!(unsafe { Performance::QueryPerformanceCounter(&mut counter) }, 0);
    counter
}

pub fn QueryPerformanceFrequency() -> i64 {
    let mut frequency = 0;
    assert_ne!(unsafe { Performance::QueryPerformanceFrequency(&mut frequency) }, 0);
    frequency
}
