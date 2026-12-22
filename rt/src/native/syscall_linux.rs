//! syscall's hooks that only Linux's standard library has.

use super::syscall::unsupported;

pub fn rawSyscallNoError(trap: usize, a1: usize, a2: usize, a3: usize) -> (usize, usize) {
    unsafe { super::internal_runtime_syscall::raw(trap, a1, a2, a3, 0, 0, 0) }
}

pub fn gettimeofday<T, E>(_tv: crate::mem::Ptr<T>) -> E {
    unsupported("gettimeofday")
}

/// clone(2) for os/exec, as a fork: the child is a copy of the process,
/// not a vfork sharing its memory, because the child runs translated Go
/// code (forkAndExecInChild1 up to its execve), which allocates where Go's
/// does not. glibc's fork keeps the allocator usable in the child. The
/// child then sees r1 0, and the parent the child's pid.
pub fn rawVforkSyscall<E: crate::go::GoUnder<Under = usize>>(trap: usize, a1: usize, _a2: usize, _a3: usize) -> (usize, E) {
    const SYS_CLONE: usize = 56;
    const CSIGNAL: usize = 0xff;
    const CLONE_VM: usize = 0x100;
    const CLONE_VFORK: usize = 0x4000;
    const SIGCHLD: usize = 17;
    const CLONE_PIDFD: usize = 0x1000;
    const EINVAL: usize = 22;
    if trap != SYS_CLONE {
        unsupported("rawVforkSyscall of clone3 (a cgroup, pidfd or time namespace for the child)")
    }
    if a1 & CLONE_PIDFD != 0 {
        // A pidfd for the child is not offered, as a kernel before Linux
        // 5.2 does not: os's probe (syscall's checkClonePidfd) gets
        // EINVAL, and os/exec waits on pids.
        return (usize::MAX, E::wrap(EINVAL));
    }
    if a1 & !(CLONE_VM | CLONE_VFORK | CSIGNAL) != 0 || a1 & CSIGNAL != SIGCHLD {
        unsupported("rawVforkSyscall with clone flags (namespaces) for the child")
    }
    let pid = unsafe { libc::fork() };
    if pid < 0 {
        return (usize::MAX, E::wrap(super::errno() as usize));
    }
    (pid as usize, E::wrap(0))
}

pub fn runtime_doAllThreadsSyscall(_trap: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> (usize, usize, usize) {
    unsupported("AllThreadsSyscall")
}
