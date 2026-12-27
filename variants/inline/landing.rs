use std::arch::{asm, naked_asm};
use std::any::Any;
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[repr(C)]
struct Place {
    stack: *mut u8,
    frame: usize,
    reserved: usize,
    #[cfg(target_arch = "aarch64")]
    resume: usize,
}

pub(crate) struct Landing(UnsafeCell<MaybeUninit<Place>>);

struct Call<F> {
    body: MaybeUninit<F>,
    unwound_with: MaybeUninit<Box<dyn Any + Send>>,
}

const RETURNED: usize = 0;
const LANDED: usize = 1;
const UNWOUND: usize = 2;

unsafe extern "C-unwind" fn call<F: FnOnce()>(at: *mut Call<F>) -> usize {
    let at = unsafe { &mut *at };
    let body = unsafe { at.body.assume_init_read() };
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(()) => RETURNED,
        Err(p) => {
            at.unwound_with.write(p);
            UNWOUND
        }
    }
}

impl Landing {
    pub(crate) const fn new() -> Landing {
        Landing(UnsafeCell::new(MaybeUninit::uninit()))
    }

    #[inline]
    pub(crate) fn catch<F: FnOnce()>(&self, f: F) -> Option<std::thread::Result<()>> {
        let mut data = Call { body: MaybeUninit::new(f), unwound_with: MaybeUninit::uninit() };
        match unsafe { call_with_landing(&raw mut data, self.0.get().cast()) } {
            RETURNED => Some(Ok(())),
            LANDED => None,
            UNWOUND => Some(Err(unsafe { data.unwound_with.assume_init_read() })),
            how => unreachable!("go2rust: a landing that ended with {how}"),
        }
    }

    pub(crate) unsafe fn land(&self) -> ! {
        assert!(!std::thread::panicking(), "go2rust: a recovery in the middle of an unwind");
        unsafe { gort_land(self.0.get().cast()) }
    }
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
unsafe fn call_with_landing<F: FnOnce()>(data: *mut Call<F>, place: *mut Place) -> usize {
    let how;
    unsafe {
        asm!(
            "mov [rsi], rsp",
            "mov [rsi + 8], rbp",
            "mov [rsi + 16], rbx",
            "call {body}",
            body = sym call::<F>,
            in("rdi") data,
            in("rsi") place,
            lateout("rax") how,
            lateout("r12") _,
            lateout("r13") _,
            lateout("r14") _,
            lateout("r15") _,
            clobber_abi("C"),
        );
    }
    how
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_land(place: *const Place) -> ! {
    naked_asm!(
        "mov rsp, [rdi]",
        "mov rbp, [rdi + 8]",
        "mov rbx, [rdi + 16]",
        "mov eax, 1",
        "sub rsp, 8",
        "ret",
    )
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn call_with_landing<F: FnOnce()>(data: *mut Call<F>, place: *mut Place) -> usize {
    let how;
    unsafe {
        asm!(
            "mov x2, sp",
            "adr x3, 2f",
            "stp x2, x29, [x1]",
            "stp x19, x3, [x1, #16]",
            "bl {body}",
            "2:",
            body = sym call::<F>,
            inlateout("x0") data => how,
            in("x1") place,
            lateout("x20") _,
            lateout("x21") _,
            lateout("x22") _,
            lateout("x23") _,
            lateout("x24") _,
            lateout("x25") _,
            lateout("x26") _,
            lateout("x27") _,
            lateout("x28") _,
            clobber_abi("C"),
        );
    }
    how
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_land(place: *const Place) -> ! {
    naked_asm!(
        "ldp x2, x29, [x0]",
        "ldp x19, x3, [x0, #16]",
        "mov sp, x2",
        "mov x0, #1",
        "ret x3",
    )
}
