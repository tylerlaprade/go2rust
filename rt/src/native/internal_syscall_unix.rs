//! internal/syscall/unix: the functions it links from syscall.

use super::internal_runtime_syscall::{call, nr};

pub fn fcntl(fd: i32, cmd: i32, arg: i32) -> (i32, i32) {
    match call(nr::FCNTL, &[fd as u64, cmd as u64, arg as u64]) {
        Ok(r) => (r as i32, 0),
        Err(e) => (-1, e as i32),
    }
}
