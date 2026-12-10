//! os's runtime hooks.

use crate::iface::Iface;
use crate::slice::Slice;
use crate::string::GoString;

pub fn runtime_args() -> Slice<GoString> {
    Slice::from_vec(std::env::args_os().map(|a| GoString::from_vec(a.into_encoded_bytes())).collect())
}

/// A write to a closed pipe on standard output or error kills the
/// program with SIGPIPE, as Go's does. Rust starts with SIGPIPE ignored,
/// so the default action comes back first.
pub fn sigpipe() {
    use super::internal_runtime_syscall::{call, nr};
    const SIGPIPE: u64 = 13;
    // struct sigaction { handler, flags, restorer, mask }, all zero: SIG_DFL.
    let act = [0u64; 4];
    let _ = call(nr::RT_SIGACTION, &[SIGPIPE, act.as_ptr() as u64, 0, 8]);
    if let Ok(pid) = call(nr::GETPID, &[]) {
        let _ = call(nr::KILL, &[pid, SIGPIPE]);
    }
    std::process::exit(2)
}

/// pidfd process handles are not offered: os/exec waits on pids.
pub fn checkClonePidfd() -> Iface {
    crate::panic::error_value("pidfd not supported")
}

/// Go masks SIGSYS around a pidfd probe; nothing here installs a handler.
pub fn ignoreSIGSYS() {}
pub fn restoreSIGSYS() {}
