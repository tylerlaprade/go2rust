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

pub fn runtimeSetenv(k: GoString, v: GoString) {
    std::env::set_var(std::ffi::OsStr::from_bytes_(k.as_bytes()), std::ffi::OsStr::from_bytes_(v.as_bytes()))
}

pub fn runtimeUnsetenv(k: GoString) {
    std::env::remove_var(std::ffi::OsStr::from_bytes_(k.as_bytes()))
}

trait FromBytes {
    fn from_bytes_(b: &[u8]) -> &Self;
}
impl FromBytes for std::ffi::OsStr {
    fn from_bytes_(b: &[u8]) -> &Self {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::OsStr::from_bytes(b)
    }
}

pub fn gettimeofday<T, E>(_tv: crate::mem::Ptr<T>) -> E {
    unsupported("gettimeofday")
}

pub fn hasWaitingReaders(_rw: crate::mem::Ptr<super::sync::RWMutex>) -> bool {
    unsupported("hasWaitingReaders")
}

pub fn rawVforkSyscall<E>(_trap: usize, _a1: usize, _a2: usize, _a3: usize) -> (usize, E) {
    unsupported("rawVforkSyscall: starting processes")
}

pub fn runtime_doAllThreadsSyscall(_trap: usize, _a1: usize, _a2: usize, _a3: usize, _a4: usize, _a5: usize, _a6: usize) -> (usize, usize, usize) {
    unsupported("AllThreadsSyscall")
}

pub fn cgocaller(_f: crate::mem::UPtr, _args: crate::slice::Slice<usize>) -> usize {
    unsupported("cgocaller")
}

/// The scheduler's hooks around fork and exec; nothing to do here.
pub fn runtime_BeforeFork() {}
pub fn runtime_AfterFork() {}
pub fn runtime_AfterForkInChild() {}
pub fn runtime_BeforeExec() {}
pub fn runtime_AfterExec() {}
