use std::any::Any;
use std::cell::Cell;
use std::mem::MaybeUninit;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub(crate) struct Landing(Cell<*mut u8>);

type Body = unsafe extern "C-unwind" fn(*mut u8) -> usize;

struct Call<F> {
    body: MaybeUninit<F>,
    unwound_with: MaybeUninit<Box<dyn Any + Send>>,
}

const RETURNED: usize = 0;
const LANDED: usize = 1;
const UNWOUND: usize = 2;

unsafe extern "C-unwind" fn call<F: FnOnce()>(at: *mut u8) -> usize {
    let at = unsafe { &mut *at.cast::<Call<F>>() };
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
        Landing(Cell::new(std::ptr::null_mut()))
    }

    #[inline]
    pub(crate) fn catch<F: FnOnce()>(&self, f: F) -> Option<std::thread::Result<()>> {
        let mut data = Call { body: MaybeUninit::new(f), unwound_with: MaybeUninit::uninit() };
        match unsafe { gort_run_with_landing((&raw mut data).cast(), call::<F>, self.0.as_ptr()) } {
            RETURNED => Some(Ok(())),
            LANDED => None,
            UNWOUND => Some(Err(unsafe { data.unwound_with.assume_init_read() })),
            how => unreachable!("go2rust: a landing that ended with {how}"),
        }
    }

    pub(crate) unsafe fn land(&self) -> ! {
        assert!(!std::thread::panicking(), "go2rust: a recovery in the middle of an unwind");
        unsafe { gort_land(self.0.get()) }
    }
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C-unwind" fn gort_run_with_landing(data: *mut u8, body: Body, landing: *mut *mut u8) -> usize {
    std::arch::naked_asm!(
        ".cfi_startproc",
        "push rbp",
        ".cfi_def_cfa_offset 16",
        ".cfi_offset rbp, -16",
        "mov rbp, rsp",
        ".cfi_def_cfa_register rbp",
        "push rbx",
        ".cfi_offset rbx, -24",
        "push r12",
        ".cfi_offset r12, -32",
        "push r13",
        ".cfi_offset r13, -40",
        "push r14",
        ".cfi_offset r14, -48",
        "push r15",
        ".cfi_offset r15, -56",
        "sub rsp, 8",
        "mov [rdx], rsp",
        "call rsi",
        "leave",
        "ret",
        ".cfi_endproc",
    )
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_land(landing: *mut u8) -> ! {
    std::arch::naked_asm!(
        "mov rsp, rdi",
        "mov eax, 1",
        "add rsp, 8",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbx",
        "pop rbp",
        "ret",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C-unwind" fn gort_run_with_landing(data: *mut u8, body: Body, landing: *mut *mut u8) -> usize {
    std::arch::naked_asm!(
        ".cfi_startproc",
        "stp x29, x30, [sp, #-160]!",
        ".cfi_def_cfa_offset 160",
        ".cfi_offset x29, -160",
        ".cfi_offset x30, -152",
        "stp x19, x20, [sp, #16]",
        ".cfi_offset x19, -144",
        ".cfi_offset x20, -136",
        "stp x21, x22, [sp, #32]",
        ".cfi_offset x21, -128",
        ".cfi_offset x22, -120",
        "stp x23, x24, [sp, #48]",
        ".cfi_offset x23, -112",
        ".cfi_offset x24, -104",
        "stp x25, x26, [sp, #64]",
        ".cfi_offset x25, -96",
        ".cfi_offset x26, -88",
        "stp x27, x28, [sp, #80]",
        ".cfi_offset x27, -80",
        ".cfi_offset x28, -72",
        "stp d8, d9, [sp, #96]",
        ".cfi_offset d8, -64",
        ".cfi_offset d9, -56",
        "stp d10, d11, [sp, #112]",
        ".cfi_offset d10, -48",
        ".cfi_offset d11, -40",
        "stp d12, d13, [sp, #128]",
        ".cfi_offset d12, -32",
        ".cfi_offset d13, -24",
        "stp d14, d15, [sp, #144]",
        ".cfi_offset d14, -16",
        ".cfi_offset d15, -8",
        "mov x29, sp",
        "str x29, [x2]",
        "blr x1",
        "ldp x29, x30, [sp], #160",
        ".cfi_def_cfa_offset 0",
        "ret",
        ".cfi_endproc",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_land(landing: *mut u8) -> ! {
    std::arch::naked_asm!(
        "mov sp, x0",
        "mov x0, #1",
        "ldp d14, d15, [sp, #144]",
        "ldp d12, d13, [sp, #128]",
        "ldp d10, d11, [sp, #112]",
        "ldp d8, d9, [sp, #96]",
        "ldp x27, x28, [sp, #80]",
        "ldp x25, x26, [sp, #64]",
        "ldp x23, x24, [sp, #48]",
        "ldp x21, x22, [sp, #32]",
        "ldp x19, x20, [sp, #16]",
        "ldp x29, x30, [sp], #160",
        "ret",
    )
}
