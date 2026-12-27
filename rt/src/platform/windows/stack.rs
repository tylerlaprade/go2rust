use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering};
use windows_sys::Win32::System::Diagnostics::Debug::{RtlCaptureContext, CONTEXT};
use windows_sys::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::System::WindowsProgramming::FIBER_FLAG_FLOAT_SWITCH;

pub const LARGE: usize = 1 << 30;
pub const SMALL: usize = 256 << 20;
const MOST_LARGE: usize = 16384;

static LARGE_IN_USE: AtomicUsize = AtomicUsize::new(0);

pub const LEFT_FOR_AN_OVERFLOW: u32 = 16 << 10;

pub(crate) fn page() -> usize {
    let mut info = SYSTEM_INFO::default();
    unsafe { GetSystemInfo(&mut info) };
    info.dwPageSize as usize
}

pub enum Stack {
    Main,
    Unsized,
    Large,
    Small,
}

impl Stack {
    pub fn new() -> Self {
        Self::Unsized
    }

    pub fn main() -> Self {
        Self::Main
    }

    fn size(&mut self) -> usize {
        if matches!(self, Self::Unsized) {
            let one_more = |n| (n < MOST_LARGE).then_some(n + 1);
            let fits = LARGE_IN_USE.fetch_update(Ordering::Relaxed, Ordering::Relaxed, one_more).is_ok();
            *self = if fits { Self::Large } else { Self::Small };
        }
        match self {
            Self::Main | Self::Large => LARGE,
            Self::Small => SMALL,
            Self::Unsized => unreachable!("go2rust: a goroutine's stack runs without a size"),
        }
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        if matches!(self, Self::Large) {
            LARGE_IN_USE.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

pub struct Context {
    fiber: *mut c_void,
    stack: Option<Stack>,
    start: Option<Box<dyn FnOnce(usize)>>,
    message: usize,
    top: *mut u8,
    suspended: *mut u8,
    next: *mut Context,
    prev: *mut Context,
}

struct List(UnsafeCell<*mut Context>);
unsafe impl Sync for List {}
static CONTEXTS: List = List(UnsafeCell::new(null_mut()));

fn push_suspended(push: &mut dyn FnMut(*mut u8, *mut u8)) {
    unsafe {
        let mut c = *CONTEXTS.0.get();
        while !c.is_null() {
            if !(*c).suspended.is_null() {
                push((*c).suspended, (*c).top);
            }
            c = (*c).next;
        }
    }
}

impl Context {
    fn link(stack: Option<Stack>, start: Option<Box<dyn FnOnce(usize)>>) -> Box<Self> {
        let mut c = Box::new(Self {
            fiber: null_mut(), stack, start, message: 0, top: null_mut(),
            suspended: null_mut(), next: null_mut(), prev: null_mut(),
        });
        if c.stack.is_none() {
            crate::gc::push_stacks(push_suspended);
            c.top = crate::gc::thread_stack_top();
            c.fiber = unsafe { ConvertThreadToFiberEx(null_mut(), FIBER_FLAG_FLOAT_SWITCH) };
            assert!(!c.fiber.is_null(), "go2rust: converting thread to fiber: {}", std::io::Error::last_os_error());
        }
        let ptr = &mut *c as *mut Context;
        crate::gc::lock();
        unsafe {
            c.next = *CONTEXTS.0.get();
            if !c.next.is_null() {
                (*c.next).prev = ptr;
            }
            *CONTEXTS.0.get() = ptr;
        }
        crate::gc::unlock();
        c
    }

    pub fn thread() -> Box<Self> {
        Self::link(None, None)
    }

    pub fn new(stack: Stack, f: impl FnOnce(usize) + 'static) -> Box<Self> {
        Self::link(Some(stack), Some(Box::new(f)))
    }

    pub fn later(f: impl FnOnce(usize) + 'static) -> Box<Self> {
        Self::new(Stack::new(), f)
    }

    pub fn fresh(&self) -> bool {
        self.start.is_some()
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        crate::gc::lock();
        unsafe {
            if self.prev.is_null() {
                *CONTEXTS.0.get() = self.next;
            } else {
                (*self.prev).next = self.next;
            }
            if !self.next.is_null() {
                (*self.next).prev = self.prev;
            }
        }
        crate::gc::unlock();
        if self.stack.is_none() {
            assert_ne!(unsafe { ConvertFiberToThread() }, 0);
        } else if !self.fiber.is_null() {
            unsafe { DeleteFiber(self.fiber) };
        }
    }
}

unsafe extern "system" fn begin(data: *mut c_void) {
    let c = data.cast::<Context>();
    let (mut low, mut high) = (0, 0);
    GetCurrentThreadStackLimits(&mut low, &mut high);
    let mut left = LEFT_FOR_AN_OVERFLOW;
    assert_ne!(SetThreadStackGuarantee(&mut left), 0);
    (*c).top = high as *mut u8;
    crate::platform::set_stack_top((*c).top);
    crate::gc::unlock();
    let f = (*c).start.take().expect("go2rust: a context started twice");
    f((*c).message);
    std::process::abort()
}

#[repr(C, align(16))]
pub(crate) struct Registers(pub(crate) std::mem::MaybeUninit<CONTEXT>);

pub unsafe fn switch_to(from: *mut Context, to: *mut Context, msg: usize) -> usize {
    if (*to).fiber.is_null() {
        let size = (*to).stack.as_mut().unwrap().size();
        let fiber = CreateFiberEx(0, size, FIBER_FLAG_FLOAT_SWITCH, Some(begin), to.cast());
        assert!(!fiber.is_null(), "go2rust: creating fiber: {}", std::io::Error::last_os_error());
        (*to).fiber = fiber;
    }
    let mut registers = Registers(std::mem::MaybeUninit::uninit());
    crate::gc::lock();
    RtlCaptureContext(registers.0.as_mut_ptr());
    #[cfg(target_arch = "x86_64")]
    let sp = (*registers.0.as_ptr()).Rsp;
    #[cfg(target_arch = "aarch64")]
    let sp = (*registers.0.as_ptr()).Sp;
    (*from).suspended = sp as *mut u8;
    (*to).message = msg;
    SwitchToFiber((*to).fiber);
    std::hint::black_box(&registers);
    (*from).suspended = null_mut();
    crate::platform::set_stack_top((*from).top);
    crate::gc::unlock();
    (*from).message
}
