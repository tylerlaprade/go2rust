//! internal/abi's functions declared without a body: the compiler's
//! intrinsics. The rest of the package is translated from its source.

use crate::iface::Iface;

/// A function's entry address in Go's calling conventions, which the
/// Rust here does not have.
pub fn FuncPCABI0(_f: Iface) -> usize {
    crate::panic::go_panic(Iface::new(crate::string::GoString::lit("go2rust: abi.FuncPCABI0 is not supported")))
}

pub fn FuncPCABIInternal(_f: Iface) -> usize {
    crate::panic::go_panic(Iface::new(crate::string::GoString::lit("go2rust: abi.FuncPCABIInternal is not supported")))
}
