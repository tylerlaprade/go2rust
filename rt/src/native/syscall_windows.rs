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
        gort_system_call(self, &words);
        GetLastError()
    }
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "system" fn gort_system_call(call: *mut Call, words: *const [usize; 8]) {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "push rbp",
        ".seh_pushreg rbp",
        "push rbx",
        ".seh_pushreg rbx",
        "sub rsp, 8",
        ".seh_stackalloc 8",
        "mov rbp, rsp",
        ".seh_setframe rbp, 0",
        ".seh_endprologue",
        "mov rbx, rcx",
        "mov r10, [rbx + {count}]",
        "mov r11, [rbx + {arguments}]",
        "mov eax, 4",
        "cmp r10, rax",
        "cmovb r10, rax",
        "test r10, 1",
        "jz 2f",
        "push 0",
        "2:",
        "cmp r10, 4",
        "jbe 3f",
        "dec r10",
        "push qword ptr [r11 + 8*r10]",
        "jmp 2b",
        "3:",
        "sub rsp, 32",
        "mov rcx, [rdx]",
        "mov r8, [rdx + 16]",
        "mov r9, [rdx + 24]",
        "mov rdx, [rdx + 8]",
        "movq xmm0, rcx",
        "movq xmm1, rdx",
        "movq xmm2, r8",
        "movq xmm3, r9",
        "call [rbx + {function}]",
        "mov [rbx + {result}], rax",
        "movq [rbx + {second}], xmm0",
        "lea rsp, [rbp + 8]",
        "pop rbx",
        "pop rbp",
        "ret",
        ".seh_endproc",
        this = sym gort_system_call,
        function = const std::mem::offset_of!(Call, function),
        count = const std::mem::offset_of!(Call, count),
        arguments = const std::mem::offset_of!(Call, arguments),
        result = const std::mem::offset_of!(Call, result),
        second = const std::mem::offset_of!(Call, second),
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "system" fn gort_system_call(call: *mut Call, words: *const [usize; 8]) {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "stp x29, x30, [sp, #-32]!",
        ".seh_save_fplr_x 32",
        "str x19, [sp, #16]",
        ".seh_save_reg x19, 16",
        "mov x29, sp",
        ".seh_set_fp",
        ".seh_endprologue",
        "mov x19, x0",
        "mov x8, x1",
        "ldr x9, [x19, {count}]",
        "ldr x10, [x19, {arguments}]",
        "subs x9, x9, #8",
        "b.ls 3f",
        "add x11, x9, #1",
        "and x11, x11, #0xfffffffffffffffe",
        "sub sp, sp, x11, lsl #3",
        "add x10, x10, #64",
        "2:",
        "sub x9, x9, #1",
        "ldr x11, [x10, x9, lsl #3]",
        "str x11, [sp, x9, lsl #3]",
        "cbnz x9, 2b",
        "3:",
        "ldp x0, x1, [x8]",
        "ldp x2, x3, [x8, #16]",
        "ldp x4, x5, [x8, #32]",
        "ldp x6, x7, [x8, #48]",
        "ldr x12, [x19, {function}]",
        "blr x12",
        "str x0, [x19, {result}]",
        ".seh_startepilogue",
        "mov sp, x29",
        ".seh_set_fp",
        "ldr x19, [sp, #16]",
        ".seh_save_reg x19, 16",
        "ldp x29, x30, [sp], #32",
        ".seh_save_fplr_x 32",
        ".seh_endepilogue",
        "ret",
        ".seh_endproc",
        this = sym gort_system_call,
        function = const std::mem::offset_of!(Call, function),
        count = const std::mem::offset_of!(Call, count),
        arguments = const std::mem::offset_of!(Call, arguments),
        result = const std::mem::offset_of!(Call, result),
    )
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
