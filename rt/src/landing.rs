use std::any::Any;
use std::arch::{asm, naked_asm};
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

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

struct UnwindingTo(usize);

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
            UNWOUND => self.unwound(unsafe { data.unwound_with.assume_init_read() }),
            how => unreachable!("go2rust: a landing that ended with {how}"),
        }
    }

    #[cold]
    fn unwound(&self, with: Box<dyn Any + Send>) -> Option<std::thread::Result<()>> {
        match with.downcast_ref() {
            Some(UnwindingTo(at)) if *at == self.0.get().addr() => None,
            Some(_) => resume_unwind(with),
            None => Some(Err(with)),
        }
    }

    pub(crate) fn unwind_to(&self) -> ! {
        resume_unwind(Box::new(UnwindingTo(self.0.get().addr())))
    }

    pub(crate) unsafe fn land(&self) -> ! {
        assert!(!std::thread::panicking(), "go2rust: a recovery in the middle of an unwind");
        unsafe { gort_land(self.0.get().cast()) }
    }
}

#[cfg(all(unix, target_arch = "x86_64"))]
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

#[cfg(all(unix, target_arch = "x86_64"))]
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

#[cfg(all(windows, target_arch = "x86_64"))]
#[inline(always)]
unsafe fn call_with_landing<F: FnOnce()>(data: *mut Call<F>, place: *mut Place) -> usize {
    let how;
    unsafe {
        asm!(
            "call {body}",
            body = sym call_with_room_for_its_arguments::<F>,
            inlateout("rcx") data => _,
            inlateout("rdx") place => _,
            lateout("rax") how,
            lateout("rsi") _,
            lateout("rdi") _,
            lateout("r12") _,
            lateout("r13") _,
            lateout("r14") _,
            lateout("r15") _,
            clobber_abi("C"),
        );
    }
    how
}

#[cfg(all(windows, target_arch = "x86_64"))]
#[unsafe(naked)]
unsafe extern "C-unwind" fn call_with_room_for_its_arguments<F: FnOnce()>(data: *mut Call<F>, place: *mut Place) -> usize {
    naked_asm!(
        ".seh_proc {this}",
        "sub rsp, 40",
        ".seh_stackalloc 40",
        ".seh_endprologue",
        "mov [rdx], rsp",
        "mov [rdx + 8], rbp",
        "mov [rdx + 16], rbx",
        "call {body}",
        "add rsp, 40",
        "ret",
        ".seh_endproc",
        this = sym call_with_room_for_its_arguments::<F>,
        body = sym call::<F>,
    )
}

#[cfg(all(windows, target_arch = "x86_64"))]
#[unsafe(naked)]
unsafe extern "C" fn gort_land(place: *const Place) -> ! {
    naked_asm!(
        "mov rsp, [rcx]",
        "mov rbp, [rcx + 8]",
        "mov rbx, [rcx + 16]",
        "mov eax, 1",
        "add rsp, 40",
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

#[cfg(test)]
mod tests {
    use super::Landing;
    use std::arch::asm;
    use std::hint::black_box;

    #[inline(always)]
    fn scramble_the_registers_a_call_preserves() {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            asm!("mov r12, -1", "mov r13, -1", "mov r14, -1", "mov r15, -1", out("r12") _, out("r13") _, out("r14") _, out("r15") _);
        }
        #[cfg(all(windows, target_arch = "x86_64"))]
        unsafe {
            asm!(
                "mov rsi, -1", "mov rdi, -1",
                "pcmpeqd xmm6, xmm6", "pcmpeqd xmm7, xmm7", "pcmpeqd xmm8, xmm8", "pcmpeqd xmm9, xmm9", "pcmpeqd xmm10, xmm10",
                "pcmpeqd xmm11, xmm11", "pcmpeqd xmm12, xmm12", "pcmpeqd xmm13, xmm13", "pcmpeqd xmm14, xmm14", "pcmpeqd xmm15, xmm15",
                out("rsi") _, out("rdi") _,
                out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, out("xmm10") _,
                out("xmm11") _, out("xmm12") _, out("xmm13") _, out("xmm14") _, out("xmm15") _,
            );
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            asm!(
                "mov x20, #-1", "mov x21, #-1", "mov x22, #-1", "mov x23, #-1", "mov x24, #-1",
                "mov x25, #-1", "mov x26, #-1", "mov x27, #-1", "mov x28, #-1",
                "fmov d8, #1.0", "fmov d9, #1.0", "fmov d10, #1.0", "fmov d11, #1.0",
                "fmov d12, #1.0", "fmov d13, #1.0", "fmov d14, #1.0", "fmov d15, #1.0",
                out("x20") _, out("x21") _, out("x22") _, out("x23") _, out("x24") _,
                out("x25") _, out("x26") _, out("x27") _, out("x28") _,
                out("d8") _, out("d9") _, out("d10") _, out("d11") _,
                out("d12") _, out("d13") _, out("d14") _, out("d15") _,
            );
        }
    }

    #[test]
    fn a_landing_keeps_what_its_function_had_in_registers() {
        let one = black_box(1u64);
        let half = black_box(0.5f64);
        let (mut a, mut b, mut c, mut d, mut e, mut f) = (one, one * 2, one * 3, one * 4, one * 5, one * 6);
        let (mut p, mut q, mut r, mut s, mut t, mut u, mut v, mut w) = (half, half * 2.0, half * 3.0, half * 4.0, half * 5.0, half * 6.0, half * 7.0, half * 8.0);
        for _ in 0..100 {
            let landing = Landing::new();
            let landed = landing.catch(|| {
                scramble_the_registers_a_call_preserves();
                unsafe { landing.land() }
            });
            assert!(landed.is_none());
            (a, b, c, d, e, f) = (a + one, b + one, c + one, d + one, e + one, f + one);
            (p, q, r, s, t, u, v, w) = (p + half, q + half, r + half, s + half, t + half, u + half, v + half, w + half);
        }
        assert_eq!([a, b, c, d, e, f], [101, 102, 103, 104, 105, 106]);
        assert_eq!([p, q, r, s, t, u, v, w], [50.5, 51.0, 51.5, 52.0, 52.5, 53.0, 53.5, 54.0]);
    }
}
