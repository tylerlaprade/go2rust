//! internal/runtime/syscall: the raw Linux system call.

use crate::types::Uintptr;

/// Syscall6 makes a system call and returns Go's (r1, r2, errno): on
/// failure r1 is -1 and errno the error number.
pub fn Syscall6(Uintptr(num): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr, Uintptr(a4): Uintptr, Uintptr(a5): Uintptr, Uintptr(a6): Uintptr) -> (Uintptr, Uintptr, Uintptr) {
    // execve's argv and envp are Go []*byte, arrays of Ptr<u8>, each an
    // address with its keeper; the kernel reads arrays of bare addresses.
    let (argv, envp);
    let (a2, a3, a4) = match num {
        SYS_EXECVE => {
            (argv, envp) = unsafe { (c_pointers(a2), c_pointers(a3)) };
            (addr_of(&argv, a2), addr_of(&envp, a3), a4)
        }
        SYS_EXECVEAT => {
            (argv, envp) = unsafe { (c_pointers(a3), c_pointers(a4)) };
            (a2, addr_of(&argv, a3), addr_of(&envp, a4))
        }
        _ => (a2, a3, a4),
    };
    let (r1, r2) = match num {
        SYS_TGKILL if a1 == std::process::id() as usize && crate::platform::stops_threads(a3 as i32) => unsafe { send_one_of_the_collector_s_signals(a2, a3) },
        _ => unsafe { raw(num, a1, a2, a3, a4, a5, a6) },
    };
    if r1 > (-4096i64) as usize {
        return (Uintptr(usize::MAX), Uintptr(r2), Uintptr(r1.wrapping_neg()));
    }
    (Uintptr(r1), Uintptr(r2), Uintptr(0))
}

const SYS_EXECVE: usize = libc::SYS_execve as usize;
const SYS_EXECVEAT: usize = libc::SYS_execveat as usize;
const SYS_TGKILL: usize = libc::SYS_tgkill as usize;

#[repr(C)]
struct QueuedSignal {
    signal: i32,
    errno: i32,
    code: i32,
    padding: i32,
    from: u32,
    user: u32,
    rest: [i32; 26],
}

unsafe fn send_one_of_the_collector_s_signals(thread: usize, signal: usize) -> (usize, usize) {
    let process = std::process::id();
    let info = QueuedSignal { signal: signal as i32, errno: 0, code: libc::SI_QUEUE, padding: 0, from: process, user: libc::getuid(), rest: [0; 26] };
    raw(libc::SYS_rt_tgsigqueueinfo as usize, process as usize, thread, signal, &info as *const QueuedSignal as usize, 0, 0)
}

/// The addresses of a null-terminated array of Ptr<u8>, as the kernel
/// reads such an array: addresses alone, the last null. None for a null
/// array.
unsafe fn c_pointers(p: usize) -> Option<Vec<usize>> {
    if p == 0 {
        return None;
    }
    let mut out = Vec::new();
    let mut q = p as *const crate::mem::UPtr;
    loop {
        let a = (*q).p as usize;
        out.push(a);
        if a == 0 {
            return Some(out);
        }
        q = q.add(1);
    }
}

fn addr_of(v: &Option<Vec<usize>>, orig: usize) -> usize {
    match v {
        Some(v) => v.as_ptr() as usize,
        None => orig,
    }
}

#[cfg(target_arch = "x86_64")]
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

#[cfg(target_arch = "aarch64")]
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
