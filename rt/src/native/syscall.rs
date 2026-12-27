//! syscall's runtime hooks.

#[cfg(target_os = "linux")]
pub use super::syscall_linux::*;
#[cfg(target_os = "macos")]
pub use super::syscall_darwin::*;
use crate::slice::Slice;
use crate::string::GoString;

pub fn Getpagesize() -> isize {
    crate::stack::page() as isize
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

pub(super) fn unsupported(what: &str) -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(GoString::from_str(&format!("go2rust: syscall.{what} is not supported"))))
}

/// os.Exit: the program ends now, its output written.
pub fn Exit(code: isize) {
    crate::print::flush_stdout();
    std::process::exit(code as i32)
}

pub fn runtimeSetenv(k: GoString, v: GoString) {
    if k.as_bytes() == b"GODEBUG" {
        crate::godebug::environment_changed(Some(v));
    }
}

pub fn runtimeUnsetenv(k: GoString) {
    if k.as_bytes() == b"GODEBUG" {
        crate::godebug::environment_changed(None);
    }
}

pub fn runtimeClearenv(env: crate::map::Map<GoString, isize>) {
    if env.get2(&GoString::lit("GODEBUG")).1 {
        crate::godebug::environment_changed(None);
    }
}

/// Whether a goroutine waits to read-lock rw (syscall's fork lock).
pub fn hasWaitingReaders(rw: crate::mem::Ptr<super::sync::RWMutex>) -> bool {
    super::sync::has_waiting_readers(&rw)
}

pub fn cgocaller(_f: crate::mem::UPtr, _args: crate::go::Variadic<crate::Uintptr>) -> crate::Uintptr {
    unsupported("cgocaller")
}

#[cfg(unix)]
pub(super) fn fork<E: crate::go::GoUnder<Under = usize>>() -> (usize, E) {
    match crate::gc::fork_with_a_child_that_allocates() {
        Ok(pid) => (pid as usize, E::wrap(0)),
        Err(e) => (usize::MAX, E::wrap(e.raw_os_error().unwrap_or(libc::EAGAIN) as usize)),
    }
}

pub fn runtime_BeforeFork() {
    crate::print::flush_stdout();
    #[cfg(unix)]
    crate::platform::hold_signals_for_a_fork();
}

pub fn runtime_AfterFork() {
    #[cfg(unix)]
    crate::platform::take_signals_after_a_fork();
}

pub fn runtime_AfterForkInChild() {
    #[cfg(unix)]
    {
        crate::platform::reset_in_a_child();
        crate::platform::take_signals_in_a_child();
    }
}

pub fn runtime_BeforeExec() {}
pub fn runtime_AfterExec() {}

#[cfg(windows)]
pub use super::syscall_windows::{compileCallback, syscalln};
