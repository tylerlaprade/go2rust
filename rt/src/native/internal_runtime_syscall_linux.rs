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
    let mut waiting = without_the_collector_s_signals(num, [a1, a2, a3, a4, a5, a6]);
    let [a1, a2, a3, a4, a5, a6] = waiting.arguments();
    let (r1, r2) = match num {
        SYS_RT_SIGPROCMASK if a4 == SIZE_OF_A_MASK => unsafe { change_mask(a1, a2, a3) },
        SYS_EXECVE | SYS_EXECVEAT => {
            crate::platform::block_what_the_program_blocks();
            let failed = unsafe { raw(num, a1, a2, a3, a4, a5, a6) };
            crate::platform::unblock_the_collector_s_signals();
            failed
        }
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
const SYS_RT_SIGPROCMASK: usize = libc::SYS_rt_sigprocmask as usize;
const SYS_RT_SIGSUSPEND: usize = libc::SYS_rt_sigsuspend as usize;
const SYS_PPOLL: usize = libc::SYS_ppoll as usize;
const SYS_PSELECT6: usize = libc::SYS_pselect6 as usize;
const SYS_EPOLL_PWAIT: usize = libc::SYS_epoll_pwait as usize;
const SYS_EPOLL_PWAIT2: usize = libc::SYS_epoll_pwait2 as usize;

const SIZE_OF_A_MASK: usize = size_of::<u64>();
const NO_WAY_TO_CHANGE_A_MASK: usize = usize::MAX;

fn kernel_reads(from: usize) -> bool {
    let (r, _) = unsafe { raw(SYS_RT_SIGPROCMASK, NO_WAY_TO_CHANGE_A_MASK, from, 0, SIZE_OF_A_MASK, 0, 0) };
    r != (libc::EFAULT as usize).wrapping_neg()
}

fn word_the_kernel_reads(from: usize) -> Option<usize> {
    kernel_reads(from).then(|| unsafe { (from as *const usize).read_unaligned() })
}

unsafe fn change_mask(how: usize, to: usize, before: usize) -> (usize, usize) {
    let to = match to {
        0 => None,
        _ => match word_the_kernel_reads(to) {
            Some(mask) => Some(mask as u64),
            None => return ((libc::EFAULT as usize).wrapping_neg(), 0),
        },
    };
    match crate::platform::change_mask_as_asked(how as i32, to) {
        Ok(_) if before == 0 => (0, 0),
        Ok(mask) => {
            let (written, _) = raw(SYS_RT_SIGPROCMASK, 0, 0, before, SIZE_OF_A_MASK, 0, 0);
            if written == 0 {
                (before as *mut u64).write_unaligned(mask);
            }
            (written, 0)
        }
        Err(e) => (e, 0),
    }
}

struct WhileWaiting {
    arguments: [usize; 6],
    mask: u64,
    pointer_and_size: [usize; 2],
    place: Place,
}

enum Place {
    Nowhere,
    Argument(usize),
    BehindTheSixth,
}

fn without_the_collector_s_signals(num: usize, arguments: [usize; 6]) -> WhileWaiting {
    let mut w = WhileWaiting { arguments, mask: 0, pointer_and_size: [0; 2], place: Place::Nowhere };
    let place = match num {
        SYS_RT_SIGSUSPEND => Place::Argument(0),
        SYS_PPOLL => Place::Argument(3),
        SYS_EPOLL_PWAIT | SYS_EPOLL_PWAIT2 => Place::Argument(4),
        SYS_PSELECT6 if arguments[5] != 0 => {
            let words = (word_the_kernel_reads(arguments[5]), word_the_kernel_reads(arguments[5].wrapping_add(size_of::<usize>())));
            let (Some(pointer), Some(size)) = words else { return w };
            w.pointer_and_size = [pointer, size];
            Place::BehindTheSixth
        }
        _ => return w,
    };
    let from = match place {
        Place::Argument(i) => arguments[i],
        _ => w.pointer_and_size[0],
    };
    if from == 0 {
        return w;
    }
    if let Some(mask) = word_the_kernel_reads(from) {
        w.mask = crate::platform::mask_without_the_collector_s_signals(mask as u64);
        w.place = place;
    }
    w
}

impl WhileWaiting {
    fn arguments(&mut self) -> [usize; 6] {
        let mut arguments = self.arguments;
        let mask = &self.mask as *const u64 as usize;
        match self.place {
            Place::Nowhere => {}
            Place::Argument(i) => arguments[i] = mask,
            Place::BehindTheSixth => {
                self.pointer_and_size[0] = mask;
                arguments[5] = &self.pointer_and_size as *const [usize; 2] as usize;
            }
        }
        arguments
    }
}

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
