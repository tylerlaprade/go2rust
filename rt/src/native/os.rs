//! os's runtime hooks.

use crate::slice::Slice;
use crate::string::GoString;

pub fn runtime_args() -> Slice<GoString> {
    Slice::from_vec(std::env::args_os().map(|a| GoString::from_vec(a.into_encoded_bytes())).collect())
}

#[cfg(unix)]
pub use crate::platform::sigpipe;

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

#[cfg(target_os = "macos")]
pub fn executablePath() -> GoString {
    std::env::current_exe().map(|p| GoString::from_vec(p.into_os_string().into_encoded_bytes())).unwrap_or(GoString::lit(""))
}
