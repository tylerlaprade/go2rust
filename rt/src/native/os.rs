//! os's runtime hooks.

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
    const SIGPIPE: usize = 13;
    // struct sigaction { handler, flags, restorer, mask }, all zero: SIG_DFL.
    let act = [0usize; 4];
    let _ = call(nr::RT_SIGACTION, &[SIGPIPE, act.as_ptr() as usize, 0, 8]);
    if let Ok(pid) = call(nr::GETPID, &[]) {
        let _ = call(nr::KILL, &[pid, SIGPIPE]);
    }
    std::process::exit(2)
}

/// pidfd process handles are not offered: os/exec waits on pids.
pub fn checkClonePidfd() -> crate::go::error {
    crate::go::error(crate::panic::error_value("pidfd not supported"))
}

/// Go masks SIGSYS around a pidfd probe; nothing here installs a handler.
pub fn ignoreSIGSYS() {}
pub fn restoreSIGSYS() {}

/// os.Exit runs the runtime's exit hooks first. Only the runtime's own
/// packages register them (internal/runtime/exithook, which a translated
/// program cannot import), so there are none to run.
pub fn runtime_beforeExit(_exit_code: isize) {}

pub fn runtime_rand() -> u64 {
    super::rand64()
}
