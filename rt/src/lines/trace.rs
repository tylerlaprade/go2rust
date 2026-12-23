use std::ffi::c_void;

#[cfg(unix)]
pub(crate) fn collect() -> Vec<usize> {
    unsafe extern "C" {
        fn _Unwind_Backtrace(
            tracer: extern "C" fn(*mut c_void, *mut c_void) -> i32,
            trace: *mut c_void,
        ) -> i32;
        fn _Unwind_GetIP(ctx: *mut c_void) -> usize;
    }

    extern "C" fn visit(ctx: *mut c_void, trace: *mut c_void) -> i32 {
        let ip = unsafe { _Unwind_GetIP(ctx) };
        if ip > 0 {
            unsafe { &mut *trace.cast::<Vec<usize>>() }.push(ip - 1);
        }
        0
    }

    let mut trace = Vec::new();
    unsafe { _Unwind_Backtrace(visit, std::ptr::from_mut(&mut trace).cast()) };
    trace
}

#[cfg(unix)]
pub(super) fn base() -> usize {
    let mut info = std::mem::MaybeUninit::uninit();
    unsafe {
        assert_ne!(libc::dladdr(base as *const c_void, info.as_mut_ptr()), 0);
        info.assume_init().dli_fbase as usize
    }
}

#[cfg(windows)]
pub(crate) fn collect() -> Vec<usize> {
    unsafe extern "system" {
        fn RtlCaptureStackBackTrace(
            skip: u32,
            count: u32,
            frames: *mut usize,
            hash: *mut u32,
        ) -> u16;
    }
    let mut trace = Vec::with_capacity(32);
    loop {
        let limit = trace.capacity().min(u16::MAX as usize);
        let n = unsafe {
            RtlCaptureStackBackTrace(0, limit as u32, trace.as_mut_ptr(), std::ptr::null_mut())
        } as usize;
        unsafe { trace.set_len(n) };
        if n < limit || limit == u16::MAX as usize {
            break;
        }
        trace.reserve(1);
    }
    for ip in &mut trace {
        *ip = ip.saturating_sub(1);
    }
    trace
}

#[cfg(windows)]
pub(super) fn base() -> usize {
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }
    unsafe { GetModuleHandleW(std::ptr::null()) as usize }
}
