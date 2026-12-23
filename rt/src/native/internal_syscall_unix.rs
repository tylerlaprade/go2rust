//! internal/syscall/unix: the functions it links from syscall.

pub fn fcntl(fd: i32, cmd: i32, arg: i32) -> (i32, i32) {
    match unsafe { libc::fcntl(fd, cmd, arg) } {
        -1 => (-1, super::errno()),
        r => (r, 0),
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

#[cfg(target_os = "macos")]
pub fn gostring(p: crate::mem::Ptr<u8>) -> crate::string::GoString {
    if p.is_nil() {
        return crate::string::GoString::lit("");
    }
    crate::string::GoString::from_vec(unsafe { std::ffi::CStr::from_ptr(p.raw() as *const std::ffi::c_char) }.to_bytes().to_vec())
}

#[cfg(target_os = "macos")]
pub use super::syscall_darwin::syscall9 as syscall_syscall9;
