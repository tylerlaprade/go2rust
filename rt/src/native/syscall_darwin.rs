//! syscall's calls of libSystem, macOS's system interface: `f` is a C
//! function's address, as internal/abi.FuncPCABI0 gives it.

use crate::types::Uintptr;
use crate::go::GoUnder;

type C9 = unsafe extern "C" fn(usize, usize, usize, usize, usize, usize, usize, usize, usize) -> usize;

unsafe fn call(f: usize, a: [usize; 6], variadic: usize) -> usize {
    let f = std::mem::transmute::<usize, C9>(f);
    f(a[0], a[1], a[2], a[3], a[4], a[5], 0, 0, variadic)
}

fn result<E: GoUnder<Under = usize>>(r: usize, failed: bool) -> (Uintptr, Uintptr, E) {
    (Uintptr(r), Uintptr(0), E::wrap(if failed { super::errno() as usize } else { 0 }))
}

fn failed32(r: usize) -> bool {
    r as i32 == -1
}

pub fn syscall<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr) -> (Uintptr, Uintptr, E) {
    let r = unsafe { call(f, [a1, a2, a3, 0, 0, 0], a3) };
    result(r, failed32(r))
}

pub fn syscallX<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr) -> (Uintptr, Uintptr, E) {
    let r = unsafe { call(f, [a1, a2, a3, 0, 0, 0], a3) };
    result(r, r == usize::MAX)
}

pub fn syscallPtr<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr) -> (Uintptr, Uintptr, E) {
    let r = unsafe { call(f, [a1, a2, a3, 0, 0, 0], a3) };
    result(r, r == 0)
}

pub fn syscall6<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr, Uintptr(a4): Uintptr, Uintptr(a5): Uintptr, Uintptr(a6): Uintptr) -> (Uintptr, Uintptr, E) {
    let r = unsafe { call(f, [a1, a2, a3, a4, a5, a6], a4) };
    result(r, failed32(r))
}

pub fn syscall6X<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr, Uintptr(a4): Uintptr, Uintptr(a5): Uintptr, Uintptr(a6): Uintptr) -> (Uintptr, Uintptr, E) {
    let r = unsafe { call(f, [a1, a2, a3, a4, a5, a6], a4) };
    result(r, r == usize::MAX)
}

pub fn syscall9<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr, Uintptr(a4): Uintptr, Uintptr(a5): Uintptr, Uintptr(a6): Uintptr, Uintptr(a7): Uintptr, Uintptr(a8): Uintptr, Uintptr(a9): Uintptr) -> (Uintptr, Uintptr, E) {
    let r = unsafe { std::mem::transmute::<usize, C9>(f)(a1, a2, a3, a4, a5, a6, a7, a8, a9) };
    result(r, failed32(r))
}

pub fn rawSyscall<E: GoUnder<Under = usize>>(f: Uintptr, a1: Uintptr, a2: Uintptr, a3: Uintptr) -> (Uintptr, Uintptr, E) {
    syscall(f, a1, a2, a3)
}

pub fn rawSyscall6<E: GoUnder<Under = usize>>(f: Uintptr, a1: Uintptr, a2: Uintptr, a3: Uintptr, a4: Uintptr, a5: Uintptr, a6: Uintptr) -> (Uintptr, Uintptr, E) {
    syscall6(f, a1, a2, a3, a4, a5, a6)
}

#[cfg(target_arch = "aarch64")]
unsafe fn ask_the_kernel(trap: usize, a: [usize; 9]) -> (usize, usize, bool) {
    let (first, second, failed): (usize, usize, usize);
    std::arch::asm!(
        "svc #0x80",
        "cset x2, cs",
        in("x16") trap,
        inlateout("x0") a[0] => first,
        inlateout("x1") a[1] => second,
        inlateout("x2") a[2] => failed,
        in("x3") a[3],
        in("x4") a[4],
        in("x5") a[5],
        in("x6") a[6],
        clobber_abi("C"),
    );
    (first, second, failed != 0)
}

#[cfg(target_arch = "x86_64")]
unsafe fn ask_the_kernel(trap: usize, a: [usize; 9]) -> (usize, usize, bool) {
    const UNIX_CALL: usize = 0x2000000;
    let (first, second, failed): (usize, usize, usize);
    std::arch::asm!(
        "sub rsp, 32",
        "mov [rsp + 8], r11",
        "mov [rsp + 16], r12",
        "mov [rsp + 24], r13",
        "syscall",
        "sbb r12, r12",
        "add rsp, 32",
        inlateout("rax") trap + UNIX_CALL => first,
        in("rdi") a[0],
        in("rsi") a[1],
        inlateout("rdx") a[2] => second,
        in("r10") a[3],
        in("r8") a[4],
        in("r9") a[5],
        in("r11") a[6],
        inlateout("r12") a[7] => failed,
        in("r13") a[8],
        clobber_abi("C"),
    );
    (first, second, failed != 0)
}

fn kernel_call<E: GoUnder<Under = usize>>(trap: usize, a: [usize; 9]) -> (Uintptr, Uintptr, E) {
    match unsafe { ask_the_kernel(trap, a) } {
        (error, _, true) => (Uintptr(usize::MAX), Uintptr(0), E::wrap(error)),
        (first, second, false) => (Uintptr(first), Uintptr(second), E::wrap(0)),
    }
}

pub fn Syscall6<E: GoUnder<Under = usize>>(Uintptr(trap): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr, Uintptr(a4): Uintptr, Uintptr(a5): Uintptr, Uintptr(a6): Uintptr) -> (Uintptr, Uintptr, E) {
    kernel_call(trap, [a1, a2, a3, a4, a5, a6, 0, 0, 0])
}

pub fn Syscall<E: GoUnder<Under = usize>>(trap: Uintptr, a1: Uintptr, a2: Uintptr, a3: Uintptr) -> (Uintptr, Uintptr, E) {
    Syscall6(trap, a1, a2, a3, Uintptr(0), Uintptr(0), Uintptr(0))
}

pub fn RawSyscall<E: GoUnder<Under = usize>>(trap: Uintptr, a1: Uintptr, a2: Uintptr, a3: Uintptr) -> (Uintptr, Uintptr, E) {
    Syscall6(trap, a1, a2, a3, Uintptr(0), Uintptr(0), Uintptr(0))
}

pub fn RawSyscall6<E: GoUnder<Under = usize>>(trap: Uintptr, a1: Uintptr, a2: Uintptr, a3: Uintptr, a4: Uintptr, a5: Uintptr, a6: Uintptr) -> (Uintptr, Uintptr, E) {
    Syscall6(trap, a1, a2, a3, a4, a5, a6)
}

pub fn Syscall9<E: GoUnder<Under = usize>>(Uintptr(trap): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr, Uintptr(a4): Uintptr, Uintptr(a5): Uintptr, Uintptr(a6): Uintptr, Uintptr(a7): Uintptr, Uintptr(a8): Uintptr, Uintptr(a9): Uintptr) -> (Uintptr, Uintptr, E) {
    kernel_call(trap, [a1, a2, a3, a4, a5, a6, a7, a8, a9])
}

pub fn syscalln<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, args: crate::go::Variadic<Uintptr>) -> (Uintptr, Uintptr, E) {
    let args = args.0.as_slice();
    let mut a = [0; 9];
    for (a, arg) in a.iter_mut().zip(args) {
        *a = arg.0;
    }
    if let 3 | 4 | 6 = args.len() {
        a[8] = a[args.len().min(4) - 1];
    }
    let r = unsafe { std::mem::transmute::<usize, C9>(f)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]) };
    result(r, true)
}

#[inline(never)]
fn is_libc_fork(f: usize) -> bool {
    f == libc::fork as *const () as usize
}

pub fn rawsyscalln<E: GoUnder<Under = usize>>(Uintptr(f): Uintptr, args: crate::go::Variadic<Uintptr>) -> (Uintptr, Uintptr, E) {
    if is_libc_fork(f) {
        let (pid, e) = super::syscall::fork();
        return (Uintptr(pid), Uintptr(0), e);
    }
    syscalln(Uintptr(f), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_of_the_kernel_passes_its_seventh_argument() {
        const KEVENT64: usize = 369;
        let queue = unsafe { libc::kqueue() } as usize;
        let mut event = [0u64; 6];
        let at_once = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        let mut wait = |until: usize| unsafe { ask_the_kernel(KEVENT64, [queue, 0, 0, event.as_mut_ptr() as usize, 1, 0, until, 0, 0]) };
        let (events, _, failed) = wait(&raw const at_once as usize);
        assert_eq!((events, failed), (0, false));
        let (error, _, failed) = wait(1);
        assert_eq!((error, failed), (libc::EFAULT as usize, true));
        unsafe { libc::close(queue as i32) };
    }
}
