//! syscall's runtime hooks.

use crate::slice::Slice;
use crate::string::GoString;

pub fn Getpagesize() -> i64 {
    4096
}

pub fn rawSyscallNoError(trap: u64, a1: u64, a2: u64, a3: u64) -> (u64, u64) {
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
