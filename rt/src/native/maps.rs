//! maps's runtime hook.

use crate::iface::{Iface, Ops};

/// maps.clone: a new map with m's entries, of m's type; nil for nil.
pub fn clone(m: Iface) -> Iface {
    let Some(t) = m.t else { return m };
    let Ops::Map { clone, .. } = t.ops else {
        crate::panic::runtime_error(&format!("maps.clone of a {} value", t.name))
    };
    unsafe {
        // The new map as its Rust map type, then copied into a value of
        // m's own type, which has the same layout.
        let fresh = clone(m.value_addr());
        Iface::with_type_arc(t, (t.boxv)(crate::mem::Gc::as_ptr(&fresh) as *const u8))
    }
}

pub fn grow(m: Iface, n: isize) {
    let object = unsafe { *(m.value_addr() as *const *const u8) };
    if n != 0 && object.is_null() {
        crate::panic::nil_map_write();
    }
}
