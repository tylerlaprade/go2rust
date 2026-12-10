//! internal/runtime/syscall: the raw Linux system call.

/// Syscall6 makes a system call and returns Go's (r1, r2, errno): on
/// failure r1 is -1 and errno the error number.
pub fn Syscall6(num: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> (u64, u64, u64) {
    let (r1, r2) = unsafe { raw(num, a1, a2, a3, a4, a5, a6) };
    if r1 > (-4096i64) as u64 {
        return (u64::MAX, r2, r1.wrapping_neg());
    }
    (r1, r2, 0)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(crate) unsafe fn raw(num: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> (u64, u64) {
    let r1: u64;
    let r2: u64;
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
pub(crate) unsafe fn raw(num: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64) -> (u64, u64) {
    let r1: u64;
    let r2: u64;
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
pub(crate) fn call(num: u64, args: &[u64]) -> Result<u64, u64> {
    let mut a = [0u64; 6];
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
    pub const WRITE: u64 = 1;
    pub const FCNTL: u64 = 72;
    pub const GETPID: u64 = 39;
    pub const KILL: u64 = 62;
    pub const RT_SIGACTION: u64 = 13;
}

#[cfg(target_arch = "aarch64")]
pub(crate) mod nr {
    pub const WRITE: u64 = 64;
    pub const FCNTL: u64 = 25;
    pub const GETPID: u64 = 172;
    pub const KILL: u64 = 129;
    pub const RT_SIGACTION: u64 = 134;
}
