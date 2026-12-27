//! internal/runtime/sys, as crypto/subtle uses it: data-independent
//! timing, which amd64 does not have, so it is never enabled (as Go's
//! own non-arm64 version says).

pub fn EnableDIT() -> bool {
    false
}

pub fn DITEnabled() -> bool {
    false
}

pub fn DisableDIT() {}

/// The package variable DITSupported: false on amd64.
pub fn DITSupported() -> crate::mem::Ptr<bool> {
    static V: std::sync::OnceLock<crate::mem::Ptr<bool>> = std::sync::OnceLock::new();
    V.get_or_init(|| crate::mem::Ptr::new(false)).clone()
}

/// The caller's program counter, a compiler intrinsic. reflect asks for it
/// only for the race detector, which go2rust does not have; the runtime's
/// program counters are runtime.Callers'.
pub fn GetCallerPC() -> crate::Uintptr {
    crate::panic::go_panic(crate::iface::Iface::new(crate::string::GoString::lit("go2rust: sys.GetCallerPC is not supported")))
}

pub fn TrailingZeros64(x: u64) -> isize {
    x.trailing_zeros() as isize
}

pub fn Len64(x: u64) -> isize {
    (u64::BITS - x.leading_zeros()) as isize
}

pub fn OnesCount64(x: u64) -> isize {
    x.count_ones() as isize
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct NotInHeap {}

crate::go_metadata!(struct NotInHeap ("sys.NotInHeap", "internal/runtime/sys", 0, comparable) {});
