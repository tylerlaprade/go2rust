//! internal/syscall/unix: the functions it links from syscall.

use super::internal_runtime_syscall::{call, nr};

pub fn fcntl(fd: i32, cmd: i32, arg: i32) -> (i32, i32) {
    match call(nr::FCNTL, &[fd as usize, cmd as usize, arg as usize]) {
        Ok(r) => (r as i32, 0),
        Err(e) => (-1, e as i32),
    }
}

/// The vDSO getrandom is not used: the system call is.
pub fn vgetrandom(_p: crate::slice::Slice<u8>, _flags: u32) -> (isize, bool) {
    (-1, false)
}

fn unsupported(what: &str) -> ! {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::from_str(&format!("go2rust: {what} is not supported yet"))))
}

macro_rules! net_unsupported {
    ($($name:ident),*) => {
        $(pub fn $name<A, B, C, D, R>(_a: A, _b: B, _c: C, _d: D) -> R {
            unsupported(stringify!($name))
        })*
    };
}
net_unsupported!(RecvfromInet4, RecvfromInet6, SendtoInet4, SendtoInet6);

pub fn SendmsgNInet4<A, B, C, D, E, R>(_a: A, _b: B, _c: C, _d: D, _e: E) -> R {
    unsupported("SendmsgNInet4")
}
pub fn SendmsgNInet6<A, B, C, D, E, R>(_a: A, _b: B, _c: C, _d: D, _e: E) -> R {
    unsupported("SendmsgNInet6")
}
pub fn RecvmsgInet4<A, B, C, D, E, R>(_a: A, _b: B, _c: C, _d: D, _e: E) -> R {
    unsupported("RecvmsgInet4")
}
pub fn RecvmsgInet6<A, B, C, D, E, R>(_a: A, _b: B, _c: C, _d: D, _e: E) -> R {
    unsupported("RecvmsgInet6")
}
