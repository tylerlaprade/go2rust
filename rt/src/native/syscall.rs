//! syscall's runtime hooks.

use crate::slice::Slice;
use crate::string::GoString;

pub fn Getpagesize() -> isize {
    4096
}

pub fn rawSyscallNoError(trap: usize, a1: usize, a2: usize, a3: usize) -> (usize, usize) {
    unsafe { super::internal_runtime_syscall::raw(trap, a1, a2, a3, 0, 0, 0) }
}

/// The scheduler's bookkeeping around a blocking call; a goroutine here
/// is a thread, which blocks on its own.
pub fn runtime_entersyscall() {}
pub fn runtime_exitsyscall() {}

/// The environment, as "key=value" strings.
pub fn runtime_envs() -> Slice<GoString> {
    let v: Vec<GoString> = std::env::vars_os()
        .map(|(k, v)| {
            let mut b = k.into_encoded_bytes();
            b.push(b'=');
            b.extend(v.into_encoded_bytes());
            GoString::from_vec(b)
        })
        .collect();
    Slice::from_vec(v)
}

fn unsupported(what: &str) -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(GoString::from_str(&format!("go2rust: syscall.{what} is not supported"))))
}

/// os.Exit: the program ends now, its output written.
pub fn Exit(code: isize) {
    crate::print::flush_stdout();
    std::process::exit(code as i32)
}

/// syscall's copy of the environment is the program's; the runtime only
/// passes changes on to C's environ for cgo, which a program translated
/// with CGO_ENABLED=0 has not (Go's setenv_c and unsetenv_c do nothing
/// then). Keys Go accepts and C rejects, "" or "A=B", are no error.
pub fn runtimeSetenv(_k: GoString, _v: GoString) {}

pub fn runtimeUnsetenv(_k: GoString) {}


pub fn gettimeofday<T, E>(_tv: crate::mem::Ptr<T>) -> E {
    unsupported("gettimeofday")
}

/// Whether a goroutine waits to read-lock rw (syscall's fork lock).
pub fn hasWaitingReaders(rw: crate::mem::Ptr<super::sync::RWMutex>) -> bool {
    super::sync::has_waiting_readers(&rw)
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
    extern "C" {
        fn fork() -> i32;
    }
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
    crate::print::flush_stdout();
    let pid = unsafe { fork() };
    if pid < 0 {
        let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as usize;
        return (usize::MAX, E::wrap(errno));
    }
    (pid as usize, E::wrap(0))
}

pub fn runtime_doAllThreadsSyscall(_trap: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> (usize, usize, usize) {
    unsupported("AllThreadsSyscall")
}

pub fn cgocaller(_f: crate::mem::UPtr, _args: crate::go::Variadic<usize>) -> usize {
    unsupported("cgocaller")
}

/// The scheduler's hooks around fork and exec; nothing to do here.
pub fn runtime_BeforeFork() {}
pub fn runtime_AfterFork() {}
pub fn runtime_AfterForkInChild() {}
pub fn runtime_BeforeExec() {}
pub fn runtime_AfterExec() {}
