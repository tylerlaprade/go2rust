use std::ffi::c_void;
use std::path::Path;
use std::process::{Command, Stdio};
use std::ptr;

const STANDARD_INPUT: u32 = (-10_i32).cast_unsigned();

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
}

pub fn command(program: &Path) -> Command {
    assert_ne!(unsafe { SetStdHandle(STANDARD_INPUT, ptr::null_mut()) }, 0);
    let mut command = Command::new(program);
    command.stdin(Stdio::inherit());
    command
}
