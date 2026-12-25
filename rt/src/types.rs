//! Descriptors of the predeclared types.

use crate::iface::{as_val_erased, box_erased, copy_erased, eq_at, hash_at, zero_erased, Kind, Type};
use crate::mem::UPtr;
use crate::num::{C128, C64};
use crate::string::GoString;

/// A descriptor of a predeclared type whose values are the Rust type `$r`.
macro_rules! basic {
    ($id:ident, $name:expr, $kind:expr, $size:expr, $r:ty) => {
        basic!($id, $name, $name, "", $kind, $size, $r);
    };
    // A type of a package, unsafe.Pointer: its own name, and the path.
    ($id:ident, $name:expr, $named:expr, $pkg:expr, $kind:expr, $size:expr, $r:ty) => {
        pub static $id: Type = Type {
            name: $name,
            named: $named,
            pkg_path: $pkg,
            number: "",
            kind: $kind,
            given_size: $size,
            methods: &[],
            given_eq: Some(eq_at::<$r>),
            given_hash: Some(hash_at::<$r>),
            from_parts: std::sync::OnceLock::new(),
            comparable_by_parts: false,
            zero: zero_erased::<$r>,
            elem: None,
            key: None,
            len: 0,
            fields: &[],
            params: &[],
            results: &[],
            variadic: false,
            sig: None,
            itab: false,
            chan_dir: 0,
            imethods: &[],
            itypes: &[],
            rsize: std::mem::size_of::<$r>(),
            copy: copy_erased::<$r>,
            boxv: box_erased::<$r>,
            as_val: as_val_erased::<$r>,
            rust: std::any::TypeId::of::<$r>(),
            ops: crate::iface::Ops::None,
            ptr: Some(crate::iface::PtrTo { typ: <crate::mem::Ptr<$r> as crate::go::GoType>::go_type, new: crate::iface::new_erased::<$r> }),
            slice_of: None,
            direct: matches!($kind, Kind::UnsafePointer),
            abi: crate::abi::AbiSlot::new(),
        };
    };
}

basic!(BOOL, "bool", Kind::Bool, 1, bool);
basic!(INT, "int", Kind::Int, 8, isize);
basic!(INT8, "int8", Kind::Int8, 1, i8);
basic!(INT16, "int16", Kind::Int16, 2, i16);
basic!(INT32, "int32", Kind::Int32, 4, i32);
basic!(INT64, "int64", Kind::Int64, 8, i64);
basic!(UINT, "uint", Kind::Uint, 8, usize);
basic!(UINT8, "uint8", Kind::Uint8, 1, u8);
basic!(UINT16, "uint16", Kind::Uint16, 2, u16);
basic!(UINT32, "uint32", Kind::Uint32, 4, u32);
basic!(UINT64, "uint64", Kind::Uint64, 8, u64);
basic!(UINTPTR, "uintptr", Kind::Uintptr, 8, Uintptr);
basic!(FLOAT32, "float32", Kind::Float32, 4, f32);
basic!(FLOAT64, "float64", Kind::Float64, 8, f64);
basic!(COMPLEX64, "complex64", Kind::Complex64, 8, C64);
basic!(COMPLEX128, "complex128", Kind::Complex128, 16, C128);
basic!(STRING, "string", Kind::String, 16, GoString);
basic!(UNSAFE_POINTER, "unsafe.Pointer", "Pointer", "unsafe", Kind::UnsafePointer, 8, UPtr);

/// Go's uintptr: a type of its own, which usize, being uint, cannot be.
#[derive(Clone, Copy, Default)]
#[repr(transparent)]
pub struct Uintptr(pub usize);
crate::go_newtype!(Uintptr, usize, compare, order, number, integer);

/// Every descriptor the program has, registered before it starts, so the
/// runtime can find a type by name: reflect's own types, and the types
/// reflect builds (a pointer to T, a slice of T) when the program has them.
static ALL: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static Type>> = std::sync::OnceLock::new();

pub fn register(all: &'static [&'static Type]) {
    let mut m = std::collections::HashMap::new();
    for b in [&BOOL, &INT, &INT8, &INT16, &INT32, &INT64, &UINT, &UINT8, &UINT16, &UINT32, &UINT64, &UINTPTR, &FLOAT32, &FLOAT64, &COMPLEX64, &COMPLEX128, &STRING, &UNSAFE_POINTER] {
        m.insert(b.name, b);
    }
    for &t in all {
        m.entry(t.name).or_insert(t);
    }
    let _ = ALL.set(m);
}

/// The descriptor of the type `%T` prints as `name`.
pub fn find(name: &str) -> Option<&'static Type> {
    ALL.get().and_then(|m| m.get(name).copied())
}
