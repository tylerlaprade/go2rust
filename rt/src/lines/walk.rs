use std::ffi::c_void;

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
