//! Package unique: canonical handles for comparable values.
//!
//! Make interns: equal values get the same handle, and handles compare
//! by their pointer, as Go's do. Go frees a value once no handle to it is
//! left; here an interned value lives as long as the program, which no Go
//! program can observe except through its memory use.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::hash::Hasher;
use std::sync::Mutex;

use crate::go::{describe_comparable, GoEq, GoType, GoValue, Parts};
use crate::iface::{Field, GoHash, Kind, Type};
use crate::mem::{Ptr, Zero};
use crate::string::GoString;

/// unique.Handle[T]: a pointer to the canonical copy of a value.
#[repr(C)]
pub struct Handle<T> {
    pub value: Ptr<T>,
}
impl<T> Copy for Handle<T> {}
impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        Handle { value: self.value.clone() }
    }
}
impl<T> Zero for Handle<T> {
    fn zero() -> Self {
        Handle { value: Zero::zero() }
    }
}
impl<T> PartialEq for Handle<T> {
    fn eq(&self, o: &Self) -> bool {
        self.value == o.value
    }
}
impl<T> GoHash for Handle<T> {
    fn go_hash(&self, h: &mut dyn Hasher) {
        h.write_usize(self.value.raw() as usize)
    }
}

impl<T: Copy + 'static> Handle<T> {
    /// A copy of the value the handle was made from.
    pub fn Value(h: Handle<T>) -> T {
        h.value.load()
    }
}

impl<T: GoType + Zero> GoType for Handle<T> {
    fn go_type() -> &'static Type {
        let name = || format!("unique.Handle[{}]", crate::go::link_name::<T>());
        describe_comparable::<Self>(name, "unique", Kind::Struct, 8, <Self as crate::native::RuntimeMethods>::value_methods, Parts::Struct(|| vec![Field::new::<Ptr<T>>("value", 0, "unique", false, "")]))
    }
    fn ptr_methods() -> Vec<crate::iface::Method> {
        <Self as crate::native::RuntimeMethods>::pointer_methods()
    }
}

/// The interned values of each type, by their Go hash.
type Table<T> = HashMap<u64, Vec<Ptr<T>>>;

static TABLES: Mutex<Option<HashMap<TypeId, Box<dyn Any + Send>>>> = Mutex::new(None);

/// Gives the strings in the value at `at`, in its fields and elements
/// too, bytes of their own, as gc's clone does: a short string cut from
/// a long one would keep the long one's bytes.
///
/// # Safety
///
/// `at` holds a value of type `t`.
unsafe fn copy_strings(t: &'static Type, at: *mut u8) {
    if t.kind == Kind::String {
        let s = at as *mut GoString;
        *s = GoString::from_bytes((*s).as_bytes());
    } else if t.kind == Kind::Struct {
        for f in t.fields {
            copy_strings((f.typ)(), at.add(f.offset));
        }
    } else if let (Kind::Array, Some(elem)) = (t.kind, t.elem) {
        for i in 0..t.len {
            copy_strings(elem(), at.add(i * elem().size()));
        }
    }
}

/// unique.Make: the handle of the value's canonical copy, made on the
/// first call with a value equal to it.
pub fn Make<T: GoValue + GoEq + Clone + 'static>(v: T) -> Handle<T> {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    v.go_hash(&mut hasher);
    let key = hasher.finish();
    let mut tables = TABLES.lock().unwrap_or_else(|e| e.into_inner());
    let table = tables
        .get_or_insert_with(HashMap::new)
        .entry(TypeId::of::<T>())
        .or_insert_with(|| Box::new(Table::<T>::new()))
        .downcast_mut::<Table<T>>()
        .expect("unique: one table per type");
    let bucket = table.entry(key).or_default();
    if let Some(p) = bucket.iter().find(|p| p.load() == v) {
        return Handle { value: p.clone() };
    }
    let p = Ptr::new(v);
    // SAFETY: the new variable, of the type described.
    unsafe { copy_strings(T::go_type(), p.raw() as *mut u8) };
    bucket.push(p.clone());
    Handle { value: p }
}
