//! internal/abi, by hand: the Go runtime's layouts, which the Rust here
//! does not share. Only what packages outside the runtime use is here.

use crate::mem::UPtr;

/// A Go runtime type descriptor; opaque here.
#[derive(Clone, Copy)]
pub struct Type {}

/// Hides a pointer from escape analysis; here, the pointer itself.
pub fn NoEscape(p: UPtr) -> UPtr {
    p
}

pub fn Escape<T>(x: T) -> T {
    x
}

/// A function's entry address in Go's calling conventions, which the
/// Rust here does not have.
pub fn FuncPCABI0<F>(_f: F) -> usize {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::lit("go2rust: abi.FuncPCABI0 is not supported")))
}

pub fn FuncPCABIInternal<F>(_f: F) -> usize {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::lit("go2rust: abi.FuncPCABIInternal is not supported")))
}
