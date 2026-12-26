use crate::go::{GoUnder, Variadic};
use crate::mem::Ptr;
use crate::types::Uintptr;
use windows_sys::Win32::Foundation::{GetLastError, SetLastError};

#[repr(C)]
struct Call {
    function: usize,
    count: usize,
    arguments: *const usize,
    result: usize,
    second: usize,
}

impl Call {
    unsafe fn invoke(&mut self) -> u32 {
        assert_ne!(self.function, 0, "go2rust: nil Windows procedure");
        let mut words = [0usize; 8];
        let n = words.len().min(self.count);
        if n > 0 {
            std::ptr::copy_nonoverlapping(self.arguments, words.as_mut_ptr(), n);
        }
        SetLastError(0);
        #[cfg(target_arch = "x86_64")]
        std::arch::asm!(
            "mov r12, rsp",
            "test r10, 1",
            "jz 2f",
            "sub rsp, 8",
            "2:",
            "cmp r10, 4",
            "jbe 3f",
            "dec r10",
            "push qword ptr [r11 + 8*r10]",
            "jmp 2b",
            "3:",
            "sub rsp, 32",
            "movq xmm0, rcx",
            "movq xmm1, rdx",
            "movq xmm2, r8",
            "movq xmm3, r9",
            "call rax",
            "mov rsp, r12",
            "movq rdx, xmm0",
            inlateout("rax") self.function => self.result,
            in("rcx") words[0], inlateout("rdx") words[1] => self.second,
            in("r8") words[2], in("r9") words[3],
            in("r10") self.count.max(4), in("r11") self.arguments,
            out("r12") _, clobber_abi("system"),
        );
        #[cfg(target_arch = "aarch64")]
        std::arch::asm!(
            "mov x20, sp",
            "tbz x9, #0, 2f",
            "sub x9, x9, #1",
            "ldr x11, [x10, x9, lsl #3]",
            "str x11, [sp, #-16]!",
            "2:",
            "cmp x9, #8",
            "b.ls 3f",
            "sub x9, x9, #2",
            "add x13, x10, x9, lsl #3",
            "ldp x11, x14, [x13]",
            "stp x11, x14, [sp, #-16]!",
            "b 2b",
            "3:",
            "blr x12",
            "mov sp, x20",
            inlateout("x0") words[0] => self.result, in("x1") words[1],
            in("x2") words[2], in("x3") words[3],
            in("x4") words[4], in("x5") words[5],
            in("x6") words[6], in("x7") words[7],
            in("x9") self.count.max(8), in("x10") self.arguments,
            in("x12") self.function, out("x20") _, clobber_abi("system"),
        );
        GetLastError()
    }
}

pub fn StdCall<T>(call: Ptr<T>) -> u32 {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<Call>());
    unsafe { (*call.raw().cast::<Call>()).invoke() }
}

pub fn asmstdcall<T>(call: Ptr<T>) {
    StdCall(call);
}

pub fn syscalln<E: GoUnder<Under = usize>>(Uintptr(function): Uintptr, Uintptr(count): Uintptr, args: Variadic<Uintptr>) -> (Uintptr, Uintptr, E) {
    if count > args.0.len() as usize {
        crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::lit("syscall: n > len(args)")));
    }
    let mut call = Call { function, count, arguments: args.0.data().raw().cast(), result: 0, second: 0 };
    super::runtime::CGO_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let error = unsafe { call.invoke() };
    (Uintptr(call.result), Uintptr(call.second), E::wrap(error as usize))
}

pub fn compileCallback(_function: crate::iface::Iface, _clean_stack: bool) -> Uintptr {
    super::syscall::unsupported("NewCallback")
}
