//! internal/runtime/syscall: the raw Linux system call.

/// Syscall6 makes a system call and returns Go's (r1, r2, errno): on
/// failure r1 is -1 and errno the error number.
pub fn Syscall6(num: usize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize, a6: usize) -> (usize, usize, usize) {
    let (r1, r2) = unsafe { raw(num, a1, a2, a3, a4, a5, a6) };
    if r1 > (-4096i64) as usize {
        return (usize::MAX, r2, r1.wrapping_neg());
    }
    (r1, r2, 0)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(crate) unsafe fn raw(num: usize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize, a6: usize) -> (usize, usize) {
    let r1: usize;
    let r2: usize;
    std::arch::asm!(
        "syscall",
        inlateout("rax") num => r1,
        in("rdi") a1,
        in("rsi") a2,
        inlateout("rdx") a3 => r2,
        in("r10") a4,
        in("r8") a5,
        in("r9") a6,
        lateout("rcx") _,
        lateout("r11") _,
        options(nostack),
    );
    (r1, r2)
}

#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub(crate) unsafe fn raw(num: usize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize, a6: usize) -> (usize, usize) {
    let r1: usize;
    let r2: usize;
    std::arch::asm!(
        "svc 0",
        in("x8") num,
        inlateout("x0") a1 => r1,
        inlateout("x1") a2 => r2,
        in("x2") a3,
        in("x3") a4,
        in("x4") a5,
        in("x5") a6,
        options(nostack),
    );
    (r1, r2)
}

/// A system call's result as Rust sees it: Ok(r1) or Err(errno).
pub(crate) fn call(num: usize, args: &[usize]) -> Result<usize, usize> {
    let mut a = [0usize; 6];
    a[..args.len()].copy_from_slice(args);
    let (r1, _, e) = Syscall6(num, a[0], a[1], a[2], a[3], a[4], a[5]);
    if e != 0 {
        Err(e)
    } else {
        Ok(r1)
    }
}

#[cfg(target_arch = "x86_64")]
pub(crate) mod nr {
    pub const WRITE: usize = 1;
    pub const FCNTL: usize = 72;
    pub const GETPID: usize = 39;
    pub const KILL: usize = 62;
    pub const RT_SIGACTION: usize = 13;
}

#[cfg(target_arch = "aarch64")]
pub(crate) mod nr {
    pub const WRITE: usize = 64;
    pub const FCNTL: usize = 25;
    pub const GETPID: usize = 172;
    pub const KILL: usize = 129;
    pub const RT_SIGACTION: usize = 134;
}
