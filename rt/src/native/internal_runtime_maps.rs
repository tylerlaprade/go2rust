//! internal/runtime/maps as reflect uses it: a Map that reflect knows
//! only by pointer, which is the runtime's own map object (map.rs), and
//! an Iter that ranges over one slot by slot, as reflect's MapIter and
//! MapKeys range with gc's swiss-map iterator. The map type's operations
//! (iface::Ops::Map) do the work.

use crate::abi::AbiType;
use crate::iface::{GoHash, Kind, Ops, Type};
use crate::mem::{Gc, Ptr, UPtr, Zero};

/// A map object.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Map_ {
    _opaque: [u8; 0],
}

impl Zero for Map_ {
    fn zero() -> Self {
        Map_ { _opaque: [] }
    }
}

impl crate::go::GoType for Map_ {
    fn go_type() -> &'static Type {
        crate::go::describe::<Self>("maps.Map", "internal/runtime/maps", Kind::Struct, 0, Vec::new, crate::go::Parts::Struct(Vec::new))
    }
}

/// An iteration over a map.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Iter {
    /// The entry Next found: its key and element, copied into boxes of
    /// their types; nil once the iteration has ended. gc's Iter begins
    /// with these two words too.
    pub key: UPtr,
    pub elem: UPtr,
    /// The boxes the iteration copies entries into, made at its first
    /// entry, and the iterator they were made for: a copy of the
    /// iterator makes boxes of its own, so it does not write the
    /// original's.
    pub boxes: (UPtr, UPtr),
    pub owner: usize,
    /// The map type's descriptor, once Init has run.
    pub typ: Option<&'static Type>,
    /// The map, a handle, which the map type's operations read through a
    /// pointer to it.
    pub m: UPtr,
    /// The map's slots when the iteration began, and the next to look at.
    pub slots: usize,
    pub next: usize,
    /// Whether the map's iteration, which Init began, has yet to end.
    pub ranging: bool,
}

impl Zero for Iter {
    fn zero() -> Self {
        Iter { key: UPtr::zero(), elem: UPtr::zero(), boxes: (UPtr::zero(), UPtr::zero()), owner: 0, typ: None, m: UPtr::zero(), slots: 0, next: 0, ranging: false }
    }
}

impl PartialEq for Iter {
    fn eq(&self, o: &Self) -> bool {
        let t = |i: &Iter| i.typ.map_or(std::ptr::null(), |t| t as *const Type);
        self.key == o.key && self.elem == o.elem && t(self) == t(o) && self.m == o.m && (self.slots, self.next, self.ranging) == (o.slots, o.next, o.ranging)
    }
}

impl GoHash for Iter {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.m.p as usize);
        h.write_usize(self.next);
    }
}

impl crate::go::GoType for Iter {
    fn go_type() -> &'static Type {
        crate::go::describe_comparable::<Self>("maps.Iter", "internal/runtime/maps", Kind::Struct, std::mem::size_of::<Iter>(), Vec::new, crate::go::Parts::Struct(Vec::new))
    }
}

/// The address of a boxed value's bytes.
fn bytes(v: Gc<crate::iface::Val>) -> UPtr {
    UPtr { p: Gc::as_ptr(&v) as *const u8 as *mut u8 }
}

impl Iter {
    /// Begins an iteration over `m`, of the map type whose abi data is
    /// `t` (abi.SwissMapType). A nil map has no entries.
    pub fn Init<A>(it: Ptr<Iter>, t: Ptr<A>, m: Ptr<Map_>) {
        // SAFETY: t is a map type's abi data, which the runtime made.
        let typ = unsafe { (*(t.raw() as *const AbiType)).runtime() };
        let Ops::Map { begin_range, .. } = typ.ops else { panic!("go2rust: maps.Iter.Init of a {}", typ.name) };
        it.with_mut(|i| {
            *i = Iter { typ: Some(typ), m: UPtr { p: m.raw() as *mut u8 }, ..Iter::zero() };
            if !i.m.p.is_null() {
                // SAFETY: the operation reads the handle at the pointer.
                let range = unsafe { begin_range(&i.m as *const UPtr as *const u8) };
                (i.next, i.slots) = (range.start, range.end);
                i.ranging = true;
            }
        })
    }

    /// Moves to the next entry still in the map, or ends the iteration.
    pub fn Next(it: Ptr<Iter>) {
        let at = it.raw() as usize;
        it.with_mut(|i| {
            let Some(typ) = i.typ else { panic!("go2rust: maps.Iter.Next before Init") };
            let Ops::Map { slot, end_range, .. } = typ.ops else { unreachable!() };
            let (Some(kt), Some(et)) = (typ.key, typ.elem) else { unreachable!() };
            let m = &i.m as *const UPtr as *const u8;
            while i.next < i.slots {
                let k = i.next;
                i.next += 1;
                if i.owner != at {
                    i.boxes = (bytes((kt().zero)()), bytes((et().zero)()));
                    i.owner = at;
                }
                // SAFETY: as Init; the boxes are of the key and element
                // types.
                if unsafe { slot(m, k, i.boxes.0.p, i.boxes.1.p) } {
                    (i.key, i.elem) = i.boxes;
                    return;
                }
            }
            if i.ranging {
                // SAFETY: as Init.
                unsafe { end_range(m) };
                i.ranging = false;
            }
            i.key = UPtr::zero();
            i.elem = UPtr::zero();
        })
    }

    /// The current entry's key, nil once the iteration has ended.
    pub fn Key(it: Ptr<Iter>) -> UPtr {
        it.with(|i| i.key)
    }

    /// The current entry's element.
    pub fn Elem(it: Ptr<Iter>) -> UPtr {
        it.with(|i| i.elem)
    }

    /// Whether Init has run.
    pub fn Initialized(it: Ptr<Iter>) -> bool {
        it.with(|i| i.typ.is_some())
    }

    /// The map.
    pub fn Map_(it: Ptr<Iter>) -> Ptr<Map_> {
        it.with(|i| Ptr::from_raw(i.m.p as *mut Map_))
    }
}
