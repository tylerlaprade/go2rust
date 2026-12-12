//! internal/reflectlite's functions declared without a body: what Go's
//! runtime gives it. The package itself is translated from its source,
//! over the abi data of the runtime's descriptors (crate::abi).

use crate::abi::AbiType;
use crate::iface::Iface;
use crate::mem::UPtr;

/// The runtime descriptor of a type, from a pointer to its abi data: the
/// translated internal/abi's Type, which has AbiType's layout.
fn abi<T>(t: crate::mem::Ptr<T>) -> &'static crate::iface::Type {
    unsafe { &*(t.raw() as *const AbiType) }.runtime()
}

/// The number of elements queued in a channel, from its object.
pub fn chanlen(c: UPtr) -> isize {
    crate::chan::len_of_object(c.p)
}

/// The number of entries in a map, from its object.
pub fn maplen(m: UPtr) -> isize {
    crate::map::len_of_object(m.p)
}

/// A new zero value of a type, on the collector's heap.
pub fn unsafe_New<T>(t: crate::mem::Ptr<T>) -> UPtr {
    let t = abi(t);
    let v = (t.zero)();
    UPtr { p: crate::mem::Gc::as_ptr(&v) as *const u8 as *mut u8 }
}

/// Stores an interface value at `dst` as a value of the interface type
/// `t`, in t's form (crate::iface::set_iface_at).
pub fn ifaceE2I<T>(t: crate::mem::Ptr<T>, src: Iface, dst: UPtr) {
    let t = abi(t);
    unsafe { crate::iface::set_iface_at(t, dst.p, src) }
}

/// Copies a value of type `t` from `src` to `dst`.
pub fn typedmemmove<T>(t: crate::mem::Ptr<T>, dst: UPtr, src: UPtr) {
    let t = abi(t);
    unsafe { (t.copy)(dst.p, src.p) }
}

pub fn resolveNameOff(_ptr_in_module: UPtr, off: i32) -> UPtr {
    UPtr { p: crate::abi::resolve_name_off(off) as *mut u8 }
}

pub fn resolveTypeOff(_rtype: UPtr, off: i32) -> UPtr {
    UPtr { p: crate::abi::resolve_type_off(off) as *mut u8 }
}
