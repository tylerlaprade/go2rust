pub(crate) fn page() -> usize {
    unsafe { libc::sysconf(libc::_SC_PAGESIZE) as usize }
}

pub(crate) unsafe fn deepest(seen: crate::stack::Sp, _left_at: crate::stack::Sp) -> crate::stack::Sp {
    seen
}

/// Prepares `stack` for its first switch: the switch will call
/// `entry(arg, msg)` on it, `msg` being the switch's message. The entry
/// must not return: it ends by switching away for good.
pub(crate) fn prepare(stack: &crate::stack::Stack, entry: extern "C" fn(usize, usize) -> !, arg: usize) -> crate::stack::Sp {
    let start = gort_goroutine_start as *const () as usize;
    unsafe {
        let top = stack.top as *mut usize;
        #[cfg(target_arch = "x86_64")]
        {
            // What the switch pops, lowest first: the control words
            // (MXCSR, then the x87 control word), r15, r14, r13, r12,
            // rbx, rbp, and the address it returns to.
            let frame: [usize; 8] = [0x037F_0000_1F80, 0, 0, entry as usize, arg, 0, 0, start];
            let sp = top.sub(9);
            for (i, w) in frame.iter().enumerate() {
                sp.add(i).write(*w);
            }
            sp as crate::stack::Sp
        }
        #[cfg(target_arch = "aarch64")]
        {
            // What the switch loads: x19 to x30, d8 to d15, FPCR, and
            // padding to 16 bytes.
            let sp = top.sub(22);
            for i in 0..22 {
                sp.add(i).write(0);
            }
            sp.write(arg);
            sp.add(1).write(entry as usize);
            sp.add(11).write(start);
            sp as crate::stack::Sp
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
pub(crate) unsafe extern "C" fn gort_switch(save: *mut *mut u8, to: *mut u8, msg: usize) -> usize {
    std::arch::naked_asm!(
        "push rbp",
        "push rbx",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "sub rsp, 8",
        "stmxcsr [rsp]",
        "fnstcw [rsp + 4]",
        "mov [rdi], rsp",
        "mov rsp, rsi",
        "ldmxcsr [rsp]",
        "fldcw [rsp + 4]",
        "add rsp, 8",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbx",
        "pop rbp",
        "mov rax, rdx",
        "ret",
    )
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_goroutine_start() {
    std::arch::naked_asm!(
        ".cfi_startproc",
        ".cfi_undefined rip",
        "mov rdi, r12",
        "mov rsi, rax",
        "sub rsp, 8",
        "call r13",
        "ud2",
        ".cfi_endproc",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
pub(crate) unsafe extern "C" fn gort_switch(save: *mut *mut u8, to: *mut u8, msg: usize) -> usize {
    std::arch::naked_asm!(
        "sub sp, sp, #176",
        "stp x19, x20, [sp, #0]",
        "stp x21, x22, [sp, #16]",
        "stp x23, x24, [sp, #32]",
        "stp x25, x26, [sp, #48]",
        "stp x27, x28, [sp, #64]",
        "stp x29, x30, [sp, #80]",
        "stp d8, d9, [sp, #96]",
        "stp d10, d11, [sp, #112]",
        "stp d12, d13, [sp, #128]",
        "stp d14, d15, [sp, #144]",
        "mrs x9, fpcr",
        "str x9, [sp, #160]",
        "mov x9, sp",
        "str x9, [x0]",
        "mov sp, x1",
        "ldr x9, [sp, #160]",
        "msr fpcr, x9",
        "ldp x19, x20, [sp, #0]",
        "ldp x21, x22, [sp, #16]",
        "ldp x23, x24, [sp, #32]",
        "ldp x25, x26, [sp, #48]",
        "ldp x27, x28, [sp, #64]",
        "ldp x29, x30, [sp, #80]",
        "ldp d8, d9, [sp, #96]",
        "ldp d10, d11, [sp, #112]",
        "ldp d12, d13, [sp, #128]",
        "ldp d14, d15, [sp, #144]",
        "add sp, sp, #176",
        "mov x0, x2",
        "ret",
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn gort_goroutine_start() {
    std::arch::naked_asm!(
        ".cfi_startproc",
        ".cfi_undefined x30",
        "mov x1, x0",
        "mov x0, x19",
        "blr x20",
        "brk #0",
        ".cfi_endproc",
    )
}
