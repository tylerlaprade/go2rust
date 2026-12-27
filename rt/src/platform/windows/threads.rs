use std::cell::{Cell, UnsafeCell};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, DuplicateHandle, HANDLE};
use windows_sys::Win32::System::Diagnostics::Debug::{GetThreadContext, InitializeContext, CONTEXT};
#[cfg(target_arch = "aarch64")]
use windows_sys::Win32::System::Diagnostics::Debug::CONTEXT_FULL_ARM64;
#[cfg(target_arch = "x86_64")]
use windows_sys::Win32::System::Diagnostics::Debug::{GetEnabledXStateFeatures, SetXStateFeaturesMask, CONTEXT_FULL_AMD64, CONTEXT_XSTATE_AMD64};
use windows_sys::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION, PAGE_GUARD, PAGE_READWRITE};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThread, GetCurrentThreadId, THREAD_GET_CONTEXT, THREAD_TERMINATE};

struct Registered {
    id: Cell<u32>,
    handle: Cell<HANDLE>,
    stack_top: Cell<*mut u8>,
    next: Cell<*const Registered>,
}

struct List(UnsafeCell<*const Registered>);
unsafe impl Sync for List {}
static REGISTERED: List = List(UnsafeCell::new(null()));

this_thread! {
    static THIS: Registered = const { Registered { id: Cell::new(0), handle: Cell::new(null_mut()), stack_top: Cell::new(null_mut()), next: Cell::new(null()) } };
}

pub(crate) fn thread_registered(stack_top: *mut u8) {
    let mut handle = null_mut();
    let duplicated = unsafe {
        let process = GetCurrentProcess();
        DuplicateHandle(process, GetCurrentThread(), process, &mut handle, THREAD_GET_CONTEXT | THREAD_TERMINATE, 0, 0)
    };
    assert_ne!(duplicated, 0, "go2rust: duplicating a thread's handle: {}", std::io::Error::last_os_error());
    THIS.with(|t| {
        t.id.set(unsafe { GetCurrentThreadId() });
        t.handle.set(handle);
        t.stack_top.set(stack_top);
        crate::gc::lock();
        t.next.set(unsafe { REGISTERED.0.get().replace(t) });
        crate::gc::unlock();
    });
}

pub(crate) fn thread_handle() -> HANDLE {
    THIS.with(|t| t.handle.get())
}

pub(crate) fn thread_unregistered() {
    THIS.with(|t| {
        crate::gc::lock();
        let mut at = REGISTERED.0.get();
        unsafe {
            while !std::ptr::eq(*at, t) {
                at = (**at).next.as_ptr();
            }
            *at = t.next.get();
        }
        crate::gc::unlock();
        unsafe { CloseHandle(t.handle.get()) };
    });
}

pub(crate) fn set_stack_top(top: *mut u8) {
    THIS.with(|t| t.stack_top.set(top));
}

fn lowest_readable(sp: *mut u8) -> *mut u8 {
    let mut page = MEMORY_BASIC_INFORMATION::default();
    let found = unsafe { VirtualQuery(sp.cast(), &mut page, std::mem::size_of_val(&page)) };
    if found != 0 && page.Protect & PAGE_READWRITE != 0 && page.Protect & PAGE_GUARD == 0 {
        sp
    } else {
        page.BaseAddress.cast::<u8>().wrapping_add(page.RegionSize)
    }
}

#[repr(C, align(64))]
struct Registers([u8; 16 << 10]);

fn must(done: i32) {
    if done == 0 {
        crate::print::write_fd(2, b"fatal error: go2rust: cannot read a stopped thread's registers\n");
        std::process::abort();
    }
}

fn read_registers(thread: HANDLE, into: &mut Registers) -> (usize, *mut u8) {
    let mut context: *mut CONTEXT = null_mut();
    let mut length = std::mem::size_of_val(into) as u32;
    #[cfg(target_arch = "aarch64")]
    let kinds = CONTEXT_FULL_ARM64;
    #[cfg(target_arch = "x86_64")]
    let (kinds, extended) = match unsafe { GetEnabledXStateFeatures() } {
        0 => (CONTEXT_FULL_AMD64, 0),
        features => (CONTEXT_FULL_AMD64 | CONTEXT_XSTATE_AMD64, features),
    };
    unsafe {
        must(InitializeContext(into.0.as_mut_ptr().cast(), kinds, &mut context, &mut length));
        #[cfg(target_arch = "x86_64")]
        if extended != 0 {
            must(SetXStateFeaturesMask(context, extended));
        }
        must(GetThreadContext(thread, context));
        #[cfg(target_arch = "x86_64")]
        let sp = (*context).Rsp;
        #[cfg(target_arch = "aarch64")]
        let sp = (*context).Sp;
        (length as usize, sp as *mut u8)
    }
}

pub(crate) fn push_running_stacks(push: &mut dyn FnMut(*mut u8, *mut u8)) -> usize {
    let me = unsafe { GetCurrentThreadId() };
    let mut pushed = 0;
    let mut at = unsafe { *REGISTERED.0.get() };
    while let Some(t) = unsafe { at.as_ref() } {
        let mut registers = Registers([0; 16 << 10]);
        let top = t.stack_top.get();
        let low = if t.id.get() == me {
            registers.0.as_mut_ptr()
        } else {
            let (length, sp) = read_registers(t.handle.get(), &mut registers);
            push(registers.0.as_mut_ptr(), registers.0.as_mut_ptr().wrapping_add(length));
            lowest_readable(sp)
        };
        push(low, top);
        pushed += (top as usize).saturating_sub(low as usize);
        at = t.next.get();
    }
    pushed
}
