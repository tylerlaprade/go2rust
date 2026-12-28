//! syscall's hooks that only Linux's standard library has.

use crate::types::Uintptr;
use super::syscall::unsupported;

pub fn rawSyscallNoError(Uintptr(trap): Uintptr, Uintptr(a1): Uintptr, Uintptr(a2): Uintptr, Uintptr(a3): Uintptr) -> (Uintptr, Uintptr) {
    let (r1, r2) = unsafe { super::internal_runtime_syscall_linux::raw(trap, a1, a2, a3, 0, 0, 0) };
    (Uintptr(r1), Uintptr(r2))
}

pub fn gettimeofday<T, E: crate::go::GoUnder<Under = usize>>(tv: crate::mem::Ptr<T>) -> E {
    let failed = unsafe { libc::gettimeofday(tv.raw().cast(), std::ptr::null_mut()) } != 0;
    E::wrap(if failed { super::errno() as usize } else { 0 })
}

/// clone(2) for os/exec, as a fork: the child is a copy of the process,
/// not a vfork sharing its memory, because the child runs translated Go
/// code (forkAndExecInChild1 up to its execve), which allocates where Go's
/// does not. The child then sees r1 0, and the parent the child's pid.
pub fn rawVforkSyscall<E: crate::go::GoUnder<Under = usize>>(Uintptr(trap): Uintptr, Uintptr(a1): Uintptr, _a2: Uintptr, _a3: Uintptr) -> (Uintptr, E) {
    const CSIGNAL: usize = libc::CSIGNAL as usize;
    const CLONE_VM: usize = libc::CLONE_VM as usize;
    const CLONE_VFORK: usize = libc::CLONE_VFORK as usize;
    const CLONE_PIDFD: usize = libc::CLONE_PIDFD as usize;
    const SIGCHLD: usize = libc::SIGCHLD as usize;
    if trap != libc::SYS_clone as usize {
        unsupported("rawVforkSyscall of clone3 (a cgroup, pidfd or time namespace for the child)")
    }
    if a1 & CLONE_PIDFD != 0 {
        // A pidfd for the child is not offered, as a kernel before Linux
        // 5.2 does not: os's probe (syscall's checkClonePidfd) gets
        // EINVAL, and os/exec waits on pids.
        return (Uintptr(usize::MAX), E::wrap(libc::EINVAL as usize));
    }
    if a1 & !(CLONE_VM | CLONE_VFORK | CSIGNAL) != 0 || a1 & CSIGNAL != SIGCHLD {
        unsupported("rawVforkSyscall with clone flags (namespaces) for the child")
    }
    let (pid, e) = super::syscall::fork();
    (Uintptr(pid), e)
}

pub fn runtime_doAllThreadsSyscall(_trap: Uintptr, _a1: Uintptr, _a2: Uintptr, _a3: Uintptr, _a4: Uintptr, _a5: Uintptr, _a6: Uintptr) -> (Uintptr, Uintptr, Uintptr) {
    unsupported("AllThreadsSyscall")
}
