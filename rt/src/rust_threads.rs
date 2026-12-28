use std::ffi::c_void;
use std::sync::OnceLock;

struct Made {
    routine: Routine,
    arg: *mut c_void,
}

fn make(routine: Routine, arg: *mut c_void) -> *mut c_void {
    crate::gc::init();
    let made = Box::into_raw(Box::new(Made { routine, arg })).cast();
    crate::gc::hold_until_started(made);
    crate::gc::register_threads();
    made
}

unsafe fn started(made: *mut c_void) -> Made {
    crate::gc::register_this_thread();
    take(made)
}

unsafe fn take(made: *mut c_void) -> Made {
    crate::gc::let_go_of(made);
    unsafe { *Box::from_raw(made.cast()) }
}

#[cfg(unix)]
pub(crate) use unix::create;
#[cfg(unix)]
use unix::Routine;

#[cfg(unix)]
mod unix {
    use super::*;
    use libc::{pthread_attr_t, pthread_t};
    use std::ffi::c_int;

    pub(super) type Routine = unsafe extern "C-unwind" fn(*mut c_void) -> *mut c_void;
    type Create = unsafe extern "C" fn(*mut pthread_t, *const pthread_attr_t, *const c_void, *mut c_void) -> c_int;

    #[no_mangle]
    unsafe extern "C" fn pthread_create(thread: *mut pthread_t, attributes: *const pthread_attr_t, routine: Routine, arg: *mut c_void) -> c_int {
        if crate::gc::this_thread_is_starting_helpers() {
            return unsafe { create(thread, attributes, routine as *const c_void, arg) };
        }
        let made = make(routine, arg);
        let error = unsafe { create(thread, attributes, start as *const c_void, made) };
        if error != 0 {
            unsafe { take(made) };
        }
        error
    }

    unsafe extern "C-unwind" fn start(made: *mut c_void) -> *mut c_void {
        unsafe {
            let Made { routine, arg } = started(made);
            routine(arg)
        }
    }

    pub(crate) unsafe fn create(thread: *mut pthread_t, attributes: *const pthread_attr_t, routine: *const c_void, arg: *mut c_void) -> c_int {
        static CREATE: OnceLock<Create> = OnceLock::new();
        let create = CREATE.get_or_init(|| unsafe {
            let found = libc::dlsym(libc::RTLD_NEXT, c"pthread_create".as_ptr());
            assert!(!found.is_null(), "go2rust: the system has no pthread_create");
            std::mem::transmute::<*mut c_void, Create>(found)
        });
        unsafe { create(thread, attributes, routine, arg) }
    }
}

#[cfg(windows)]
pub(crate) use windows::create;
#[cfg(windows)]
use windows::Routine;

#[cfg(windows)]
mod windows {
    use super::*;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

    pub(super) type Routine = unsafe extern "system" fn(*mut c_void) -> u32;
    type Create = unsafe extern "system" fn(*const SECURITY_ATTRIBUTES, usize, Option<Routine>, *const c_void, u32, *mut u32) -> HANDLE;

    #[no_mangle]
    static __imp_CreateThread: Create = create_thread;

    unsafe extern "system" fn create_thread(security: *const SECURITY_ATTRIBUTES, stack: usize, routine: Option<Routine>, arg: *const c_void, flags: u32, id: *mut u32) -> HANDLE {
        let Some(routine) = routine.filter(|_| !crate::gc::this_thread_is_starting_helpers()) else {
            return unsafe { create(security, stack, routine, arg, flags, id) };
        };
        let made = make(routine, arg.cast_mut());
        let thread = unsafe { create(security, stack, Some(start), made, flags, id) };
        if thread.is_null() {
            let error = std::io::Error::last_os_error();
            unsafe {
                take(made);
                windows_sys::Win32::Foundation::SetLastError(error.raw_os_error().unwrap_or(0) as u32);
            }
        }
        thread
    }

    unsafe extern "system" fn start(made: *mut c_void) -> u32 {
        unsafe {
            let Made { routine, arg } = started(made);
            routine(arg)
        }
    }

    pub(crate) unsafe fn create(security: *const SECURITY_ATTRIBUTES, stack: usize, routine: Option<Routine>, arg: *const c_void, flags: u32, id: *mut u32) -> HANDLE {
        static CREATE: OnceLock<Create> = OnceLock::new();
        let create = CREATE.get_or_init(|| unsafe {
            let found = GetProcAddress(GetModuleHandleA(c"kernel32.dll".as_ptr().cast()), c"CreateThread".as_ptr().cast());
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Create>(found.expect("go2rust: Windows has no CreateThread"))
        });
        unsafe { create(security, stack, routine, arg, flags, id) }
    }
}
