//! reflect, by hand: Go's reflection over the runtime's type descriptors,
//! in the shapes the rule emitter gives Go's declarations. Value,
//! StructField and MapIter are structs whose methods are associated
//! functions (`Value::Kind(v)`), Type is an interface (a Rust trait on
//! Iface), Kind and ChanDir are newtypes.
//!
//! A Value is a descriptor, the address of a value of that type, and
//! flags. A Type is an
//! interface value whose dynamic type is *rtype: one word, the address
//! of a descriptor.
//!
//! What is not here yet (Value.Call, function signatures, the types
//! reflect makes at run time: SliceOf, MapOf, StructOf) panics loudly,
//! or does not exist and fails to compile.

#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]

pub use super::reflect_hooks::*;
use std::collections::HashSet;
use std::sync::Arc;

use crate::func::Func;
use crate::iface::same;
use crate::go::{describe, describe_comparable, GoType, Parts};
use crate::iface::{Field as DescField, GoHash, Iface, Kind as K, Method as DescMethod, Ops, PtrTo, Type as Desc, Val};
use crate::mem::{Gc, Ptr, UPtr, Zero};
use crate::num::{C128, C64};
use crate::slice::Slice;
use crate::string::GoString;


fn panic_str(msg: String) -> ! {
    crate::panic::go_panic(Iface::new(GoString::from_vec(msg.into_bytes())))
}

fn same_opt(a: Option<&'static Desc>, b: Option<&'static Desc>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => crate::iface::same(a, b),
        (None, None) => true,
        _ => false,
    }
}

// ---- Kind.

#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct Kind(pub usize);
crate::go_newtype!(Kind, usize, compare, order, number, integer);

pub const Invalid: Kind = Kind(0);
pub const Bool: Kind = Kind(1);
pub const Int: Kind = Kind(2);
pub const Int8: Kind = Kind(3);
pub const Int16: Kind = Kind(4);
pub const Int32: Kind = Kind(5);
pub const Int64: Kind = Kind(6);
pub const Uint: Kind = Kind(7);
pub const Uint8: Kind = Kind(8);
pub const Uint16: Kind = Kind(9);
pub const Uint32: Kind = Kind(10);
pub const Uint64: Kind = Kind(11);
pub const Uintptr: Kind = Kind(12);
pub const Float32: Kind = Kind(13);
pub const Float64: Kind = Kind(14);
pub const Complex64: Kind = Kind(15);
pub const Complex128: Kind = Kind(16);
pub const Array: Kind = Kind(17);
pub const Chan_: Kind = Kind(18);
pub const Func_: Kind = Kind(19);
pub const Interface: Kind = Kind(20);
pub const Map_: Kind = Kind(21);
pub const Pointer: Kind = Kind(22);
pub const Ptr_: Kind = Kind(22);
pub const Slice_: Kind = Kind(23);
pub const String_: Kind = Kind(24);
pub const Struct: Kind = Kind(25);
pub const UnsafePointer: Kind = Kind(26);

const KIND_NAMES: [&str; 27] = [
    "invalid", "bool", "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32", "uint64", "uintptr", "float32", "float64", "complex64", "complex128", "array",
    "chan", "func", "interface", "map", "ptr", "slice", "string", "struct", "unsafe.Pointer",
];

impl Kind {
    pub fn String_(self) -> GoString {
        match KIND_NAMES.get(self.0 as usize) {
            Some(n) => GoString::lit(n),
            None => GoString::from_str(&format!("kind{}", self.0)),
        }
    }
}

fn kind_name(t: &'static Desc) -> &'static str {
    KIND_NAMES[t.kind as usize]
}

fn kind_of(t: &'static Desc) -> Kind {
    Kind(t.kind as usize)
}

impl GoType for Kind {
    fn go_type() -> &'static Desc {
        fn string(v: &Val) -> GoString {
            v.downcast_ref::<Kind>().unwrap().clone().String_()
        }
        describe_comparable::<Self>("reflect.Kind", "reflect", K::Uint, 8, || vec![DescMethod::new("String() string", string as fn(&Val) -> GoString)], Parts::None)
    }
}

// ---- ChanDir.

#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct ChanDir(pub isize);
crate::go_newtype!(ChanDir, isize, compare, order, number, integer);

pub const RecvDir: ChanDir = ChanDir(1);
pub const SendDir: ChanDir = ChanDir(2);
pub const BothDir: ChanDir = ChanDir(3);

impl ChanDir {
    pub fn String_(self) -> GoString {
        GoString::lit(match self.0 {
            1 => "<-chan",
            2 => "chan<-",
            3 => "chan",
            _ => return GoString::from_str(&format!("ChanDir{}", self.0)),
        })
    }
}

impl GoType for ChanDir {
    fn go_type() -> &'static Desc {
        fn string(v: &Val) -> GoString {
            v.downcast_ref::<ChanDir>().unwrap().clone().String_()
        }
        describe_comparable::<Self>("reflect.ChanDir", "reflect", K::Int, 8, || vec![DescMethod::new("String() string", string as fn(&Val) -> GoString)], Parts::None)
    }
}

// ---- Type: an interface value whose dynamic type is *rtype.

/// What a reflect.Type holds: one descriptor.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct rtype {
    pub t: Option<&'static Desc>,
}

impl Zero for rtype {
    fn zero() -> Self {
        rtype { t: None }
    }
}
impl PartialEq for rtype {
    fn eq(&self, o: &Self) -> bool {
        same_opt(self.t, o.t)
    }
}
impl GoHash for rtype {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write(self.t.map(|t| t.name).unwrap_or("").as_bytes())
    }
}

/// The descriptor a Type value holds.
pub fn type_of(t: &Iface) -> &'static Desc {
    match t.val_opt().and_then(|v| v.downcast_ref::<rtype>()) {
        Some(r) => r.t.expect("reflect: nil *rtype"),
        None => crate::panic::nil_deref(),
    }
}

/// A function type's descriptor, or Go's panic for another kind. A named
/// function type's descriptor does not list its signature yet.
fn func_of(t: &'static Desc, method: &str) -> &'static Desc {
    if t.kind != K::Func {
        panic_str(format!("reflect: {method} of non-func type {}", t.name));
    }
    t.sig()
}

fn to_type(t: Option<&'static Desc>) -> Type {
    match t {
        None => Type::zero(),
        Some(t) => Type(Iface::new(rtype { t: Some(t) })),
    }
}

/// Go's alignment of a type, for Align and StructField.Offset.
fn go_align(t: &'static Desc) -> usize {
    match t.kind {
        K::Bool | K::Int8 | K::Uint8 => 1,
        K::Int16 | K::Uint16 => 2,
        K::Int32 | K::Uint32 | K::Float32 | K::Complex64 => 4,
        K::Array => go_align((t.elem.expect("array descriptor without element"))()),
        K::Struct => t.fields.iter().map(|f| go_align((f.typ)())).max().unwrap_or(1),
        _ => 8,
    }
}

/// Go's offsets of a struct's fields.
fn go_offsets(t: &'static Desc) -> Vec<usize> {
    let mut off = 0;
    t.fields
        .iter()
        .map(|f| {
            let ft = (f.typ)();
            let a = go_align(ft);
            off = (off + a - 1) / a * a;
            let here = off;
            off += ft.size;
            here
        })
        .collect()
}

fn is_exported(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_uppercase())
}

/// A type's method keys in reflect's order, by name: an interface
/// type's methods, unexported ones too, as Go numbers them, or the
/// exported ones of the method set.
fn exported_method_keys(t: &'static Desc) -> Vec<&'static str> {
    let mut ks: Vec<&'static str> = if t.kind == K::Interface { t.imethods.to_vec() } else { t.mnames.iter().copied().filter(|k| is_exported(k)).collect() };
    ks.sort_by_key(|k| crate::iface::bare_method_name(k));
    ks
}

fn struct_field(t: &'static Desc, i: isize) -> StructField {
    if t.kind != K::Struct {
        panic_str(format!("reflect: Field of non-struct type {}", t.name));
    }
    let Some(f) = t.fields.get(i as usize) else { panic_str("reflect: Field index out of bounds".to_string()) };
    StructField {
        Name: GoString::lit(f.name),
        PkgPath: if f.exported { GoString::new() } else { GoString::lit(t.pkg_path) },
        Type: to_type(Some((f.typ)())),
        Tag: StructTag(GoString::lit(f.tag)),
        Offset: go_offsets(t)[i as usize] as usize,
        Index: Slice::from_vec(vec![i]),
        Anonymous: f.embedded,
    }
}

/// The field named `name`, directly or promoted through embedded
/// structs, with its index path.
fn field_by_name(t: &'static Desc, name: &str) -> Option<Vec<usize>> {
    if t.kind != K::Struct {
        return None;
    }
    if let Some(i) = t.fields.iter().position(|f| f.name == name) {
        return Some(vec![i]);
    }
    for (i, f) in t.fields.iter().enumerate() {
        if f.embedded {
            let ft = (f.typ)();
            if let Some(mut path) = field_by_name(ft, name) {
                path.insert(0, i);
                return Some(path);
            }
        }
    }
    None
}

fn unsupported(what: &str) -> ! {
    panic_str(format!("go2rust: reflect {what} is not supported yet"))
}

/// The operations of reflect.Type on an interface value of it.
pub trait TypeMethods {
    fn Align(&self) -> isize;
    fn FieldAlign(&self) -> isize;
    fn NumMethod(&self) -> isize;
    fn Name(&self) -> GoString;
    fn PkgPath(&self) -> GoString;
    fn Size(&self) -> usize;
    fn String_(&self) -> GoString;
    fn Kind(&self) -> Kind;
    fn Implements(&self, u: Type) -> bool;
    fn AssignableTo(&self, u: Type) -> bool;
    fn ConvertibleTo(&self, u: Type) -> bool;
    fn Comparable(&self) -> bool;
    fn Bits(&self) -> isize;
    fn ChanDir(&self) -> ChanDir;
    fn IsVariadic(&self) -> bool;
    fn Elem(&self) -> Type;
    fn Field(&self, i: isize) -> StructField;
    fn FieldByName(&self, name: GoString) -> (StructField, bool);
    fn Method(&self, i: isize) -> Method;
    fn MethodByName(&self, name: GoString) -> (Method, bool);
    fn In(&self, i: isize) -> Type;
    fn Key(&self) -> Type;
    fn Len(&self) -> isize;
    fn NumField(&self) -> isize;
    fn NumIn(&self) -> isize;
    fn NumOut(&self) -> isize;
    fn Out(&self, i: isize) -> Type;
    fn CanSeq(&self) -> bool;
    fn CanSeq2(&self) -> bool;
    fn FieldByIndex(&self, index: Slice<isize>) -> StructField;
    fn FieldByNameFunc(&self, m: Func<dyn Fn(GoString) -> bool + Send + Sync>) -> (StructField, bool);
    fn OverflowComplex(&self, x: C128) -> bool;
    fn OverflowFloat(&self, x: f64) -> bool;
    fn OverflowInt(&self, x: i64) -> bool;
    fn OverflowUint(&self, x: u64) -> bool;
}

impl TypeMethods for Iface {
    fn Align(&self) -> isize {
        go_align(type_of(self)) as isize
    }
    fn FieldAlign(&self) -> isize {
        go_align(type_of(self)) as isize
    }
    fn NumMethod(&self) -> isize {
        let t = type_of(self);
        if t.kind == K::Interface {
            return t.imethods.len() as isize;
        }
        t.mnames.iter().filter(|m| is_exported(m)).count() as isize
    }
    fn Name(&self) -> GoString {
        GoString::lit(type_of(self).named)
    }
    fn PkgPath(&self) -> GoString {
        let t = type_of(self);
        if t.named.is_empty() {
            return GoString::new();
        }
        GoString::lit(t.pkg_path)
    }
    fn Size(&self) -> usize {
        type_of(self).size as usize
    }
    fn String_(&self) -> GoString {
        GoString::lit(type_of(self).name)
    }
    fn Kind(&self) -> Kind {
        kind_of(type_of(self))
    }
    fn Implements(&self, u: Type) -> bool {
        if u.is_nil() {
            panic_str("reflect: nil type passed to Type.Implements".to_string());
        }
        implements(type_of(self), type_of(&u))
    }
    fn AssignableTo(&self, u: Type) -> bool {
        if u.is_nil() {
            panic_str("reflect: nil type passed to Type.AssignableTo".to_string());
        }
        assignable_to(type_of(self), type_of(&u))
    }
    fn ConvertibleTo(&self, u: Type) -> bool {
        if u.is_nil() {
            panic_str("reflect: nil type passed to Type.ConvertibleTo".to_string());
        }
        convert_op(type_of(self), type_of(&u)).is_some()
    }
    fn Comparable(&self) -> bool {
        type_of(self).eq.is_some()
    }
    fn Bits(&self) -> isize {
        let t = type_of(self);
        match t.kind {
            K::Int | K::Int8 | K::Int16 | K::Int32 | K::Int64 | K::Uint | K::Uint8 | K::Uint16 | K::Uint32 | K::Uint64 | K::Uintptr | K::Float32 | K::Float64 | K::Complex64 | K::Complex128 => (t.size * 8) as isize,
            _ => panic_str(format!("reflect: Bits of non-arithmetic Type {}", t.name)),
        }
    }
    fn ChanDir(&self) -> ChanDir {
        let t = type_of(self);
        if t.kind != K::Chan {
            panic_str(format!("reflect: ChanDir of non-chan type {}", t.name));
        }
        ChanDir(t.chan_dir as isize)
    }
    fn IsVariadic(&self) -> bool {
        let t = type_of(self);
        if t.kind != K::Func {
            panic_str(format!("reflect: IsVariadic of non-func type {}", t.name));
        }
        t.sig().variadic
    }
    fn Elem(&self) -> Type {
        let t = type_of(self);
        match t.kind {
            K::Array | K::Chan | K::Map | K::Pointer | K::Slice => to_type(Some((t.elem.expect("descriptor without element"))())),
            _ => panic_str(format!("reflect: Elem of invalid type {}", t.name)),
        }
    }
    fn Field(&self, i: isize) -> StructField {
        struct_field(type_of(self), i)
    }
    fn Method(&self, i: isize) -> Method {
        let t = type_of(self);
        let keys = exported_method_keys(t);
        if i < 0 || i as usize >= keys.len() {
            panic_str("reflect: Method index out of range".to_string());
        }
        type_method(t, keys[i as usize], i)
    }
    fn MethodByName(&self, name: GoString) -> (Method, bool) {
        let t = type_of(self);
        let name = name.to_rust_lossy();
        match exported_method_keys(t).into_iter().enumerate().find(|(_, k)| crate::iface::bare_method_name(k) == name) {
            Some((i, k)) => (type_method(t, k, i as isize), true),
            None => (Method::zero(), false),
        }
    }
    fn FieldByName(&self, name: GoString) -> (StructField, bool) {
        let t = type_of(self);
        match field_by_name(t, &name.to_rust_lossy()) {
            None => (StructField::zero(), false),
            Some(path) => {
                let mut ft = t;
                let mut f = StructField::zero();
                for (n, i) in path.iter().enumerate() {
                    f = struct_field(ft, *i as isize);
                    if n + 1 < path.len() {
                        ft = (ft.fields[*i].typ)();
                    }
                }
                f.Index = Slice::from_vec(path.iter().map(|i| *i as isize).collect());
                (f, true)
            }
        }
    }
    fn In(&self, i: isize) -> Type {
        let t = func_of(type_of(self), "In");
        match t.params.get(i as usize) {
            Some(p) if i >= 0 => to_type(Some(p)),
            _ => panic_str("reflect: Function index out of range".to_string()),
        }
    }
    fn Key(&self) -> Type {
        let t = type_of(self);
        match t.key {
            Some(k) if t.kind == K::Map => to_type(Some(k())),
            _ => panic_str(format!("reflect: Key of non-map type {}", t.name)),
        }
    }
    fn Len(&self) -> isize {
        let t = type_of(self);
        if t.kind != K::Array {
            panic_str(format!("reflect: Len of non-array type {}", t.name));
        }
        t.len as isize
    }
    fn NumField(&self) -> isize {
        let t = type_of(self);
        if t.kind != K::Struct {
            panic_str(format!("reflect: NumField of non-struct type {}", t.name));
        }
        t.fields.len() as isize
    }
    fn NumIn(&self) -> isize {
        func_of(type_of(self), "NumIn").params.len() as isize
    }
    fn NumOut(&self) -> isize {
        func_of(type_of(self), "NumOut").results.len() as isize
    }
    fn Out(&self, i: isize) -> Type {
        let t = func_of(type_of(self), "Out");
        match t.results.get(i as usize) {
            Some(r) if i >= 0 => to_type(Some(r)),
            _ => panic_str("reflect: Function index out of range".to_string()),
        }
    }
    fn CanSeq(&self) -> bool {
        unsupported("Type.CanSeq")
    }
    fn CanSeq2(&self) -> bool {
        unsupported("Type.CanSeq2")
    }
    fn FieldByIndex(&self, index: Slice<isize>) -> StructField {
        let mut t = type_of(self);
        let mut f = StructField::zero();
        for (n, i) in index.to_vec().into_iter().enumerate() {
            if n > 0 {
                t = (f.Type.t.is_some()).then(|| type_of(&f.Type)).unwrap_or(t);
                if t.kind == K::Pointer {
                    t = (t.elem.unwrap())();
                }
            }
            f = struct_field(t, i);
        }
        f.Index = index;
        f
    }
    fn FieldByNameFunc(&self, _m: Func<dyn Fn(GoString) -> bool + Send + Sync>) -> (StructField, bool) {
        unsupported("Type.FieldByNameFunc")
    }
    fn OverflowComplex(&self, x: C128) -> bool {
        let t = type_of(self);
        match t.kind {
            K::Complex64 => overflow_f32(x.re) || overflow_f32(x.im),
            K::Complex128 => false,
            _ => panic_str(format!("reflect: OverflowComplex of non-complex type {}", t.name)),
        }
    }
    fn OverflowFloat(&self, x: f64) -> bool {
        let t = type_of(self);
        match t.kind {
            K::Float32 => overflow_f32(x),
            K::Float64 => false,
            _ => panic_str(format!("reflect: OverflowFloat of non-float type {}", t.name)),
        }
    }
    fn OverflowInt(&self, x: i64) -> bool {
        let t = type_of(self);
        match t.kind {
            K::Int | K::Int8 | K::Int16 | K::Int32 | K::Int64 => {
                let bits = t.size * 8;
                let trunc = (x << (64 - bits)) >> (64 - bits);
                x != trunc
            }
            _ => panic_str(format!("reflect: OverflowInt of non-int type {}", t.name)),
        }
    }
    fn OverflowUint(&self, x: u64) -> bool {
        let t = type_of(self);
        match t.kind {
            K::Uint | K::Uintptr | K::Uint8 | K::Uint16 | K::Uint32 | K::Uint64 => {
                let bits = t.size * 8;
                let trunc = (x << (64 - bits)) >> (64 - bits);
                x != trunc
            }
            _ => panic_str(format!("reflect: OverflowUint of non-uint type {}", t.name)),
        }
    }
}

/// Whether a float64 is out of float32's range, as reflect decides.
fn overflow_f32(x: f64) -> bool {
    let x = x.abs();
    x > f32::MAX as f64 && x != f64::INFINITY
}

/// reflect.Type: an interface value whose dynamic type is *rtype.
#[repr(transparent)]
pub struct Type(pub Iface);
crate::go_interface!(Type);

impl GoType for Type {
    fn go_type() -> &'static Desc {
        crate::go::describe_interface::<Self>(
            "reflect.Type",
            "reflect",
            &[
                "Align() int",
                "AssignableTo(reflect.Type) bool",
                "Bits() int",
                "CanSeq() bool",
                "CanSeq2() bool",
                "ChanDir() reflect.ChanDir",
                "Comparable() bool",
                "ConvertibleTo(reflect.Type) bool",
                "Elem() reflect.Type",
                "Field(int) reflect.StructField",
                "FieldAlign() int",
                "FieldByIndex([]int) reflect.StructField",
                "FieldByName(string) (reflect.StructField, bool)",
                "FieldByNameFunc(func(string) bool) (reflect.StructField, bool)",
                "Implements(reflect.Type) bool",
                "In(int) reflect.Type",
                "IsVariadic() bool",
                "Key() reflect.Type",
                "Kind() reflect.Kind",
                "Len() int",
                "Name() string",
                "NumField() int",
                "NumIn() int",
                "NumMethod() int",
                "NumOut() int",
                "Out(int) reflect.Type",
                "OverflowComplex(complex128) bool",
                "OverflowFloat(float64) bool",
                "OverflowInt(int64) bool",
                "OverflowUint(uint64) bool",
                "PkgPath() string",
                "Size() uintptr",
                "String() string",
                "reflect.common() *internal/abi.Type",
                "reflect.uncommon() *internal/abi.UncommonType",
            ],
            Vec::new,
        )
    }
}

impl Type {
    pub fn Align(this: &Iface) -> isize {
        TypeMethods::Align(this)
    }
    pub fn FieldAlign(this: &Iface) -> isize {
        TypeMethods::FieldAlign(this)
    }
    pub fn NumMethod(this: &Iface) -> isize {
        TypeMethods::NumMethod(this)
    }
    pub fn Name(this: &Iface) -> GoString {
        TypeMethods::Name(this)
    }
    pub fn PkgPath(this: &Iface) -> GoString {
        TypeMethods::PkgPath(this)
    }
    pub fn Size(this: &Iface) -> usize {
        TypeMethods::Size(this)
    }
    pub fn String_(this: &Iface) -> GoString {
        TypeMethods::String_(this)
    }
    pub fn Kind(this: &Iface) -> Kind {
        TypeMethods::Kind(this)
    }
    pub fn Implements(this: &Iface, u: Type) -> bool {
        TypeMethods::Implements(this, u)
    }
    pub fn AssignableTo(this: &Iface, u: Type) -> bool {
        TypeMethods::AssignableTo(this, u)
    }
    pub fn ConvertibleTo(this: &Iface, u: Type) -> bool {
        TypeMethods::ConvertibleTo(this, u)
    }
    pub fn Comparable(this: &Iface) -> bool {
        TypeMethods::Comparable(this)
    }
    pub fn Bits(this: &Iface) -> isize {
        TypeMethods::Bits(this)
    }
    pub fn ChanDir(this: &Iface) -> ChanDir {
        TypeMethods::ChanDir(this)
    }
    pub fn IsVariadic(this: &Iface) -> bool {
        TypeMethods::IsVariadic(this)
    }
    pub fn Elem(this: &Iface) -> Type {
        TypeMethods::Elem(this)
    }
    pub fn Field(this: &Iface, i: isize) -> StructField {
        TypeMethods::Field(this, i)
    }
    pub fn FieldByName(this: &Iface, name: GoString) -> (StructField, bool) {
        TypeMethods::FieldByName(this, name)
    }
    pub fn Method(this: &Iface, i: isize) -> Method {
        TypeMethods::Method(this, i)
    }
    pub fn MethodByName(this: &Iface, name: GoString) -> (Method, bool) {
        TypeMethods::MethodByName(this, name)
    }
    pub fn In(this: &Iface, i: isize) -> Type {
        TypeMethods::In(this, i)
    }
    pub fn Key(this: &Iface) -> Type {
        TypeMethods::Key(this)
    }
    pub fn Len(this: &Iface) -> isize {
        TypeMethods::Len(this)
    }
    pub fn NumField(this: &Iface) -> isize {
        TypeMethods::NumField(this)
    }
    pub fn NumIn(this: &Iface) -> isize {
        TypeMethods::NumIn(this)
    }
    pub fn NumOut(this: &Iface) -> isize {
        TypeMethods::NumOut(this)
    }
    pub fn Out(this: &Iface, i: isize) -> Type {
        TypeMethods::Out(this, i)
    }
    pub fn CanSeq(this: &Iface) -> bool {
        TypeMethods::CanSeq(this)
    }
    pub fn CanSeq2(this: &Iface) -> bool {
        TypeMethods::CanSeq2(this)
    }
    pub fn FieldByIndex(this: &Iface, index: Slice<isize>) -> StructField {
        TypeMethods::FieldByIndex(this, index)
    }
    pub fn FieldByNameFunc(this: &Iface, m: Func<dyn Fn(GoString) -> bool + Send + Sync>) -> (StructField, bool) {
        TypeMethods::FieldByNameFunc(this, m)
    }
    pub fn OverflowComplex(this: &Iface, x: C128) -> bool {
        TypeMethods::OverflowComplex(this, x)
    }
    pub fn OverflowFloat(this: &Iface, x: f64) -> bool {
        TypeMethods::OverflowFloat(this, x)
    }
    pub fn OverflowInt(this: &Iface, x: i64) -> bool {
        TypeMethods::OverflowInt(this, x)
    }
    pub fn OverflowUint(this: &Iface, x: u64) -> bool {
        TypeMethods::OverflowUint(this, x)
    }
}

// *rtype as an interface value: its descriptor, with the methods of
// reflect.Type for other interfaces (fmt.Stringer) to call.
macro_rules! rtype_methods {
    ($($go:literal => $m:ident: fn(&Val $(, $a:ty)*) -> $r:ty),*) => {
        vec![$(DescMethod::new($go, {
            fn w(r: &Val $(, a: $a)*) -> $r {
                let i = Iface::new(r.downcast_ref::<rtype>().unwrap().clone());
                TypeMethods::$m(&i $(, a as $a)*)
            }
            w as fn(&Val $(, $a)*) -> $r
        })),*]
    };
}

impl GoType for rtype {
    fn go_type() -> &'static Desc {
        fn unexported(_r: &Val) {
            unsupported("reflect.Type's unexported methods")
        }
        describe_comparable::<Self>(
            "*reflect.rtype",
            "reflect",
            K::Pointer,
            8,
            || {
                let mut ms = rtype_methods!(
                    "Align() int" => Align: fn(&Val) -> isize,
                    "AssignableTo(reflect.Type) bool" => AssignableTo: fn(&Val, Type) -> bool,
                    "Bits() int" => Bits: fn(&Val) -> isize,
                    "CanSeq() bool" => CanSeq: fn(&Val) -> bool,
                    "CanSeq2() bool" => CanSeq2: fn(&Val) -> bool,
                    "ChanDir() reflect.ChanDir" => ChanDir: fn(&Val) -> ChanDir,
                    "Comparable() bool" => Comparable: fn(&Val) -> bool,
                    "ConvertibleTo(reflect.Type) bool" => ConvertibleTo: fn(&Val, Type) -> bool,
                    "Elem() reflect.Type" => Elem: fn(&Val) -> Type,
                    "Field(int) reflect.StructField" => Field: fn(&Val, isize) -> StructField,
                    "FieldAlign() int" => FieldAlign: fn(&Val) -> isize,
                    "FieldByIndex([]int) reflect.StructField" => FieldByIndex: fn(&Val, Slice<isize>) -> StructField,
                    "FieldByName(string) (reflect.StructField, bool)" => FieldByName: fn(&Val, GoString) -> (StructField, bool),
                    "FieldByNameFunc(func(string) bool) (reflect.StructField, bool)" => FieldByNameFunc: fn(&Val, Func<dyn Fn(GoString) -> bool + Send + Sync>) -> (StructField, bool),
                    "Method(int) reflect.Method" => Method: fn(&Val, isize) -> Method,
                    "MethodByName(string) (reflect.Method, bool)" => MethodByName: fn(&Val, GoString) -> (Method, bool),
                    "Implements(reflect.Type) bool" => Implements: fn(&Val, Type) -> bool,
                    "In(int) reflect.Type" => In: fn(&Val, isize) -> Type,
                    "IsVariadic() bool" => IsVariadic: fn(&Val) -> bool,
                    "Key() reflect.Type" => Key: fn(&Val) -> Type,
                    "Kind() reflect.Kind" => Kind: fn(&Val) -> Kind,
                    "Len() int" => Len: fn(&Val) -> isize,
                    "Name() string" => Name: fn(&Val) -> GoString,
                    "NumField() int" => NumField: fn(&Val) -> isize,
                    "NumIn() int" => NumIn: fn(&Val) -> isize,
                    "NumMethod() int" => NumMethod: fn(&Val) -> isize,
                    "NumOut() int" => NumOut: fn(&Val) -> isize,
                    "Out(int) reflect.Type" => Out: fn(&Val, isize) -> Type,
                    "OverflowComplex(complex128) bool" => OverflowComplex: fn(&Val, C128) -> bool,
                    "OverflowFloat(float64) bool" => OverflowFloat: fn(&Val, f64) -> bool,
                    "OverflowInt(int64) bool" => OverflowInt: fn(&Val, i64) -> bool,
                    "OverflowUint(uint64) bool" => OverflowUint: fn(&Val, u64) -> bool,
                    "PkgPath() string" => PkgPath: fn(&Val) -> GoString,
                    "Size() uintptr" => Size: fn(&Val) -> usize,
                    "String() string" => String_: fn(&Val) -> GoString
                );
                // reflect.Type's unexported methods, so that an assertion
                // to it holds; Method and MethodByName are not here yet.
                ms.push(DescMethod::new("reflect.common() *internal/abi.Type", unexported as fn(&Val)));
                ms.push(DescMethod::new("reflect.uncommon() *internal/abi.UncommonType", unexported as fn(&Val)));
                ms
            },
            Parts::None,
        )
    }
}

pub fn TypeOf(i: Iface) -> Type {
    to_type(i.ty())
}

pub fn TypeFor<T: GoType>() -> Type {
    to_type(Some(T::go_type()))
}

pub fn PointerTo(t: Type) -> Type {
    to_type(Some((ptr_to(type_of(&t)).typ)()))
}

pub fn PtrTo(t: Type) -> Type {
    PointerTo(t)
}

// ---- StringHeader and SliceHeader.

/// The first words of a string, which GoString's layout begins with.
#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct StringHeader {
    pub Data: usize,
    pub Len: isize,
}

impl Zero for StringHeader {
    fn zero() -> Self {
        StringHeader { Data: 0, Len: 0 }
    }
}
impl GoHash for StringHeader {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.Data);
        h.write_isize(self.Len);
    }
}
impl GoType for StringHeader {
    fn go_type() -> &'static Desc {
        describe_comparable::<Self>(
            "reflect.StringHeader",
            "reflect",
            K::Struct,
            16,
            || vec![],
            Parts::Struct(|| {
                vec![
                    DescField::new::<usize>("Data", std::mem::offset_of!(StringHeader, Data), true, false, ""),
                    DescField::new::<isize>("Len", std::mem::offset_of!(StringHeader, Len), true, false, ""),
                ]
            }),
        )
    }
}

/// The first words of a slice, which Slice's layout begins with.
#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct SliceHeader {
    pub Data: usize,
    pub Len: isize,
    pub Cap: isize,
}

impl Zero for SliceHeader {
    fn zero() -> Self {
        SliceHeader { Data: 0, Len: 0, Cap: 0 }
    }
}
impl GoHash for SliceHeader {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.Data);
        h.write_isize(self.Len);
        h.write_isize(self.Cap);
    }
}
impl GoType for SliceHeader {
    fn go_type() -> &'static Desc {
        describe_comparable::<Self>(
            "reflect.SliceHeader",
            "reflect",
            K::Struct,
            24,
            || vec![],
            Parts::Struct(|| {
                vec![
                    DescField::new::<usize>("Data", std::mem::offset_of!(SliceHeader, Data), true, false, ""),
                    DescField::new::<isize>("Len", std::mem::offset_of!(SliceHeader, Len), true, false, ""),
                    DescField::new::<isize>("Cap", std::mem::offset_of!(SliceHeader, Cap), true, false, ""),
                ]
            }),
        )
    }
}

// ---- Method.

/// A method of a type, as reflect.Type.Method gives it: for a type that
/// is not an interface, Type is the method expression's, receiver first,
/// and Func the method expression.
#[derive(Clone, Copy)]
pub struct Method {
    pub Name: GoString,
    pub PkgPath: GoString,
    pub Type: Type,
    /// Go's Func: the emitter spells a field named Func so.
    pub Func_: Value,
    pub Index: isize,
}

impl Zero for Method {
    fn zero() -> Self {
        Method { Name: GoString::new(), PkgPath: GoString::new(), Type: Type::zero(), Func_: Value::zero(), Index: 0 }
    }
}

impl Method {
    pub fn IsExported(self) -> bool {
        self.PkgPath.len() == 0
    }
}

impl GoType for Method {
    fn go_type() -> &'static Desc {
        describe::<Self>(
            "reflect.Method",
            "reflect",
            K::Struct,
            80,
            || vec![],
            Parts::Struct(|| {
                vec![
                    DescField::new::<GoString>("Name", std::mem::offset_of!(Method, Name), true, false, ""),
                    DescField::new::<GoString>("PkgPath", std::mem::offset_of!(Method, PkgPath), true, false, ""),
                    DescField::new::<Type>("Type", std::mem::offset_of!(Method, Type), true, false, ""),
                    DescField::new::<Value>("Func", std::mem::offset_of!(Method, Func_), true, false, ""),
                    DescField::new::<isize>("Index", std::mem::offset_of!(Method, Index), true, false, ""),
                ]
            }),
        )
    }
}

/// Type.Method's answer for the method `key` of t, the i'th.
fn type_method(t: &'static Desc, key: &str, i: isize) -> Method {
    let qualified = crate::iface::method_name(key);
    let name = GoString::from_str(crate::iface::bare_method_name(key));
    if t.kind == K::Interface {
        // An interface's method has its function type, and no Func.
        let Some(pos) = t.imethods.iter().position(|k| *k == key) else { panic_str(format!("reflect: {} has no method {}", t.name, key)) };
        let Some(ft) = t.itypes.get(pos) else { unsupported(&format!("Type.Method of the runtime's interface {}", t.name)) };
        let pkg = qualified.strip_suffix(&format!(".{}", name.to_rust_lossy())).unwrap_or("");
        return Method { Name: name, PkgPath: GoString::from_str(pkg), Type: to_type(Some(ft())), Func_: Value::zero(), Index: i };
    }
    let Some(m) = t.method_entry(key) else { panic_str(format!("reflect: {} has no method {}", t.name, key)) };
    let Some((typ, expr)) = m.expr else { unsupported(&format!("Type.Method of the runtime's type {}", t.name)) };
    let ft = typ();
    Method { Name: name, PkgPath: GoString::new(), Type: to_type(Some(ft)), Func_: boxed(ft, expr(m.f), 0), Index: i }
}

// ---- StructField and StructTag.

#[derive(Clone, Copy)]
pub struct StructField {
    pub Name: GoString,
    pub PkgPath: GoString,
    pub Type: Type,
    pub Tag: StructTag,
    pub Offset: usize,
    pub Index: Slice<isize>,
    pub Anonymous: bool,
}

impl Zero for StructField {
    fn zero() -> Self {
        StructField { Name: GoString::new(), PkgPath: GoString::new(), Type: Type::zero(), Tag: StructTag::zero(), Offset: 0, Index: Slice::zero(), Anonymous: false }
    }
}

impl StructField {
    pub fn IsExported(self) -> bool {
        self.PkgPath.len() == 0
    }
}

impl GoType for StructField {
    fn go_type() -> &'static Desc {
        describe::<Self>(
            "reflect.StructField",
            "reflect",
            K::Struct,
            104,
            || vec![],
            Parts::Struct(|| {
                vec![
                    DescField::new::<GoString>("Name", std::mem::offset_of!(StructField, Name), true, false, ""),
                    DescField::new::<GoString>("PkgPath", std::mem::offset_of!(StructField, PkgPath), true, false, ""),
                    DescField::new::<Type>("Type", std::mem::offset_of!(StructField, Type), true, false, ""),
                    DescField::new::<StructTag>("Tag", std::mem::offset_of!(StructField, Tag), true, false, ""),
                    DescField::new::<usize>("Offset", std::mem::offset_of!(StructField, Offset), true, false, ""),
                    DescField::new::<Slice<isize>>("Index", std::mem::offset_of!(StructField, Index), true, false, ""),
                    DescField::new::<bool>("Anonymous", std::mem::offset_of!(StructField, Anonymous), true, false, ""),
                ]
            }),
        )
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct StructTag(pub GoString);
crate::go_newtype!(StructTag, GoString, compare, order);

impl StructTag {
    pub fn Get(self, key: GoString) -> GoString {
        self.Lookup(key).0
    }

    /// The value of `key` in a conventional tag: `key:"value" key2:"v2"`.
    pub fn Lookup(self, key: GoString) -> (GoString, bool) {
        let mut tag = self.0.as_bytes();
        let key = key.as_bytes();
        while !tag.is_empty() {
            let mut i = 0;
            while i < tag.len() && tag[i] == b' ' {
                i += 1;
            }
            tag = &tag[i..];
            if tag.is_empty() {
                break;
            }
            i = 0;
            while i < tag.len() && tag[i] > b' ' && tag[i] != b':' && tag[i] != b'"' && tag[i] != 0x7f {
                i += 1;
            }
            if i == 0 || i + 1 >= tag.len() || tag[i] != b':' || tag[i + 1] != b'"' {
                break;
            }
            let name = &tag[..i];
            tag = &tag[i + 1..];
            i = 1;
            while i < tag.len() && tag[i] != b'"' {
                if tag[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            if i >= tag.len() {
                break;
            }
            let qvalue = &tag[..i + 1];
            tag = &tag[i + 1..];
            if name == key {
                return match unquote(qvalue) {
                    Some(v) => (GoString::from_vec(v), true),
                    None => break,
                };
            }
        }
        (GoString::new(), false)
    }
}

/// strconv.Unquote of a double-quoted tag value.
fn unquote(q: &[u8]) -> Option<Vec<u8>> {
    let s = &q[1..q.len() - 1];
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if s[i] != b'\\' {
            out.push(s[i]);
            i += 1;
            continue;
        }
        i += 1;
        let c = *s.get(i)?;
        i += 1;
        match c {
            b'a' => out.push(7),
            b'b' => out.push(8),
            b'f' => out.push(12),
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'v' => out.push(11),
            b'\\' | b'"' | b'\'' => out.push(c),
            b'x' => {
                let h = std::str::from_utf8(s.get(i..i + 2)?).ok()?;
                out.push(u8::from_str_radix(h, 16).ok()?);
                i += 2;
            }
            b'u' | b'U' => {
                let n = if c == b'u' { 4 } else { 8 };
                let h = std::str::from_utf8(s.get(i..i + n)?).ok()?;
                let r = char::from_u32(u32::from_str_radix(h, 16).ok()?)?;
                out.extend_from_slice(r.encode_utf8(&mut [0; 4]).as_bytes());
                i += n;
            }
            b'0'..=b'7' => {
                let h = std::str::from_utf8(s.get(i - 1..i + 2)?).ok()?;
                out.push(u8::from_str_radix(h, 8).ok()?);
                i += 2;
            }
            _ => return None,
        }
    }
    Some(out)
}

impl GoType for StructTag {
    fn go_type() -> &'static Desc {
        fn get(v: &Val, key: GoString) -> GoString {
            v.downcast_ref::<StructTag>().unwrap().clone().Get(key)
        }
        fn lookup(v: &Val, key: GoString) -> (GoString, bool) {
            v.downcast_ref::<StructTag>().unwrap().clone().Lookup(key)
        }
        describe_comparable::<Self>(
            "reflect.StructTag",
            "reflect",
            K::String,
            16,
            || vec![DescMethod::new("Get(string) string", get as fn(&Val, GoString) -> GoString), DescMethod::new("Lookup(string) (string, bool)", lookup as fn(&Val, GoString) -> (GoString, bool))],
            Parts::None,
        )
    }
}

// ---- Value.

/// The value is addressable: it is reached through a pointer, a slice
/// or an addressable array or struct. (Go's flagAddr: packages that read
/// a Value's flag field through unsafe, as go-spew does, check its bits.)
const ADDR: usize = 1 << 8;
/// The value was reached through an unexported struct field (Go's
/// flagStickyRO | flagEmbedRO).
const RO: usize = 1 << 5 | 1 << 6;

/// Laid out as Go's reflect.Value, typ_, ptr and flag first, so that the
/// offsets reflect reports for them are where they are.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Value {
    pub typ_: Option<&'static Desc>,
    /// The value's address.
    pub ptr: *mut u8,
    pub flag: usize,
}

unsafe impl Send for Value {}
unsafe impl Sync for Value {}

impl Zero for Value {
    fn zero() -> Self {
        Value { typ_: None, ptr: std::ptr::null_mut(), flag: 0 }
    }
}
impl PartialEq for Value {
    fn eq(&self, o: &Self) -> bool {
        same_opt(self.typ_, o.typ_) && self.ptr == o.ptr && self.flag == o.flag
    }
}
impl GoHash for Value {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.ptr as usize)
    }
}

impl GoType for Value {
    fn go_type() -> &'static Desc {
        fn string(v: &Val) -> GoString {
            v.downcast_ref::<Value>().unwrap().clone().String_()
        }
        // Go's fields, which packages that read a Value through unsafe
        // look up by name.
        fn fields() -> Vec<DescField> {
            vec![
                DescField { name: "typ_", typ: || &crate::types::UNSAFE_POINTER, offset: std::mem::offset_of!(Value, typ_), embedded: false, exported: false, tag: "" },
                DescField { name: "ptr", typ: || &crate::types::UNSAFE_POINTER, offset: std::mem::offset_of!(Value, ptr), embedded: false, exported: false, tag: "" },
                DescField { name: "flag", typ: || &crate::types::UINTPTR, offset: std::mem::offset_of!(Value, flag), embedded: false, exported: false, tag: "" },
            ]
        }
        describe_comparable::<Self>("reflect.Value", "reflect", K::Struct, 24, || vec![DescMethod::new("String() string", string as fn(&Val) -> GoString)], Parts::Struct(fields))
    }
}

/// A slice's words, whatever its element type.
#[repr(C)]
struct RawSlice {
    p: *mut u8,
    len: usize,
    cap: usize,
}

/// A value boxed for an interface, as a Value.
fn boxed(t: &'static Desc, v: Gc<Val>, flag: usize) -> Value {
    let ptr = Gc::as_ptr(&v) as *const u8 as *mut u8;
    Value { typ_: Some(t), ptr, flag }
}

/// A value of type t from an interface: the interface itself when t is
/// an interface type, as a call's argument or result of that type is.
fn value_as(t: &'static Desc, i: Iface) -> Value {
    if t.kind == K::Interface {
        boxed(t, box_iface(t, i), 0)
    } else {
        ValueOf(i)
    }
}

/// A function of type typ whose calls call f with their arguments
/// (reflect.MakeFunc).
pub fn MakeFunc(typ: Type, f: Func<dyn Fn(Slice<Value>) -> Slice<Value> + Send + Sync>) -> Value {
    if typ.is_nil() {
        panic_str("reflect: call of MakeFunc with nil type".to_string());
    }
    let t = type_of(&typ);
    let s = t.sig();
    let Ops::Func { make, .. } = s.ops else { panic_str("reflect: call of MakeFunc with non-Func type".to_string()) };
    let (params, results) = (s.params, s.results);
    // Its calls reach f's function first, as Go's recover sees them.
    let frame = f.frame().unwrap_or(crate::func::Frame::First);
    let imp = Arc::new(move |args: Vec<Iface>| -> Vec<Iface> {
        let ins: Vec<Value> = args.into_iter().zip(params.iter()).map(|(a, pt)| value_as(pt, a)).collect();
        let outs = (f.get())(Slice::from(ins));
        let outs = outs.as_slice();
        if outs.len() != results.len() {
            panic_str("reflect: wrong return count from function created by MakeFunc".to_string());
        }
        outs.iter().map(|v| v.clone().Interface()).collect()
    });
    boxed(t, make(imp, frame), 0)
}

/// The value an interface holds, readable but not settable.
pub fn ValueOf(i: Iface) -> Value {
    match i.t {
        Some(t) => Value { typ_: Some(t), ptr: i.value_box(), flag: 0 },
        None => Value::zero(),
    }
}

/// The value v points to, or v itself when it is not a pointer.
pub fn Indirect(v: Value) -> Value {
    if v.typ_.map(|t| t.kind) != Some(K::Pointer) {
        return v;
    }
    v.Elem()
}

/// The zero value of a type, not addressable. (Zero_: the rules' name for
/// a Go name that is also the runtime's Zero trait.)
pub fn Zero_(typ: Type) -> Value {
    if typ.is_nil() {
        panic_str("reflect: Zero(nil)".to_string());
    }
    let t = type_of(&typ);
    boxed(t, (t.zero)(), 0)
}

/// The descriptor of `*T`.
fn ptr_to(t: &'static Desc) -> PtrTo {
    match t.ptr {
        Some(p) => p,
        None => unsupported(&format!("the pointer type of {}", t.name)),
    }
}

/// A pointer to a new zero value of a type.
pub fn New(typ: Type) -> Value {
    if typ.is_nil() {
        panic_str("reflect: New(nil)".to_string());
    }
    let p = ptr_to(type_of(&typ));
    boxed((p.typ)(), (p.new)(), 0)
}

/// A new map of a type.
pub fn MakeMap(typ: Type) -> Value {
    MakeMapWithSize(typ, 0)
}

/// A new map of a type, with room for about n entries.
pub fn MakeMapWithSize(typ: Type, n: isize) -> Value {
    let t = type_of(&typ);
    match t.ops {
        Ops::Map { make, .. } if t.kind == K::Map => boxed(t, make(n), 0),
        _ => panic_str("reflect.MakeMapWithSize of non-map type".to_string()),
    }
}

pub fn MakeSlice(typ: Type, len: isize, cap: isize) -> Value {
    let t = type_of(&typ);
    match t.ops {
        Ops::Slice { make } if t.kind == K::Slice => {
            if len < 0 {
                panic_str("reflect.MakeSlice: negative len".to_string());
            }
            if cap < 0 {
                panic_str("reflect.MakeSlice: negative cap".to_string());
            }
            if len > cap {
                panic_str("reflect.MakeSlice: len > cap".to_string());
            }
            boxed(t, make(len, cap), 0)
        }
        _ => panic_str("reflect.MakeSlice of non-slice type".to_string()),
    }
}

/// reflect.Copy, spelled Copy_ as the translator spells a Go name that is
/// a Rust trait's: copies elements from src into dst, a slice or an
/// addressable array, as the built-in copy does.
pub fn Copy_(dst: Value, src: Value) -> isize {
    let dt = dst.must("reflect.Copy");
    let st = src.must("reflect.Copy");
    let (dp, dn) = match dt.kind {
        K::Slice => unsafe {
            let s = &*(dst.ptr as *const RawSlice);
            (s.p, s.len)
        },
        K::Array if dst.flag & ADDR != 0 => (dst.ptr, dt.len),
        _ => panic_str("reflect.Copy: destination is not a slice or an addressable array".to_string()),
    };
    if dst.flag & RO != 0 {
        panic_str("reflect.Copy: destination obtained using unexported field".to_string());
    }
    let (sp, sn) = match st.kind {
        K::Slice => unsafe {
            let s = &*(src.ptr as *const RawSlice);
            (s.p, s.len)
        },
        K::Array => (src.ptr, st.len),
        K::String => unsafe {
            let s = &*(src.ptr as *const GoString);
            (s.as_bytes().as_ptr() as *mut u8, s.len() as usize)
        },
        _ => panic_str("reflect.Copy: source is not a slice, array or string".to_string()),
    };
    let de = (dt.elem.unwrap())();
    let n = dn.min(sn);
    // Through a temporary: the two may overlap.
    let vals: Vec<Gc<Val>> = (0..n).map(|i| unsafe { (de.boxv)(sp.add(i * de.rsize)) }).collect();
    for (i, v) in vals.iter().enumerate() {
        unsafe { (de.copy)(dp.add(i * de.rsize), Gc::as_ptr(v) as *const u8) }
    }
    n as isize
}

/// A function that swaps the elements i and j of a slice.
pub fn Swapper(slice: Iface) -> Func<dyn Fn(isize, isize) + Send + Sync> {
    let v = ValueOf(slice);
    let t = match v.typ_ {
        Some(t) if t.kind == K::Slice => t,
        _ => panic_str("reflect: call of Swapper on non-slice value".to_string()),
    };
    let size = (t.elem.unwrap())().rsize;
    let s = unsafe { &*(v.ptr as *const RawSlice) };
    let (p, len) = (s.p as usize, s.len);
    Func::from(move |i: isize, j: isize| {
        if i < 0 || j < 0 || i as usize >= len || j as usize >= len {
            panic_str("reflect: slice index out of range".to_string());
        }
        if i != j {
            unsafe { std::ptr::swap_nonoverlapping((p as *mut u8).add(i as usize * size), (p as *mut u8).add(j as usize * size), size) }
        }
    })
}

impl Value {
    /// Calls the function v with the arguments in args (Go's Call).
    pub fn Call(self, args: Slice<Value>) -> Slice<Value> {
        self.call("Call", args.as_slice().to_vec())
    }

    /// A call of a variadic function whose last argument is the slice of
    /// the variadic ones, as f(xs...).
    pub fn CallSlice(self, args: Slice<Value>) -> Slice<Value> {
        self.call("CallSlice", args.as_slice().to_vec())
    }

    /// Call and CallSlice, with reflect's checks: a variadic function's
    /// arguments past its other parameters go in a slice (Call), or are
    /// one (CallSlice).
    fn call(self, op: &str, mut args: Vec<Value>) -> Slice<Value> {
        let t = self.must(&format!("reflect.Value.{op}"));
        if t.kind != K::Func {
            panic_str(format!("reflect: call of reflect.Value.{op} on {} Value", kind_name(t)));
        }
        let t = t.sig();
        let Ops::Func { call, .. } = t.ops else { unsupported(&format!("{op} of {}", t.name)) };
        let mut n = t.params.len();
        if op == "CallSlice" {
            if !t.variadic {
                panic_str("reflect: CallSlice of non-variadic function".to_string());
            }
            if args.len() < n {
                panic_str("reflect: CallSlice with too few input arguments".to_string());
            }
            if args.len() > n {
                panic_str("reflect: CallSlice with too many input arguments".to_string());
            }
        } else {
            if t.variadic {
                n -= 1;
            }
            if args.len() < n {
                panic_str(format!("reflect: {op} with too few input arguments"));
            }
            if !t.variadic && args.len() > n {
                panic_str(format!("reflect: {op} with too many input arguments"));
            }
        }
        if op != "CallSlice" && t.variadic {
            let st = t.params[n];
            let m = (args.len() - n) as isize;
            let slice = MakeSlice(to_type(Some(st)), m, m);
            for (i, x) in args.drain(n..).enumerate() {
                slice.clone().Index(i as isize).Set(x);
            }
            args.push(slice);
        }
        let ins = args.into_iter().map(|a| a.Interface()).collect();
        let outs: Vec<Value> = unsafe { call(self.ptr, ins) }.into_iter().zip(t.results.iter()).map(|(o, rt)| value_as(rt, o)).collect();
        Slice::from(outs)
    }

    fn must(&self, method: &str) -> &'static Desc {
        match self.typ_ {
            Some(t) => t,
            None => panic_str(format!("reflect: call of {method} on zero Value")),
        }
    }

    fn bad(t: &'static Desc, method: &str) -> ! {
        panic_str(format!("reflect: call of reflect.Value.{method} on {} Value", kind_name(t)))
    }

    fn must_set(&self, method: &str) -> &'static Desc {
        let t = self.must(&format!("reflect.Value.{method}"));
        if self.flag & RO != 0 {
            panic_str(format!("reflect: reflect.Value.{method} using value obtained using unexported field"));
        }
        if self.flag & ADDR == 0 {
            panic_str(format!("reflect: reflect.Value.{method} using unaddressable value"));
        }
        t
    }

    fn at(&self, t: &'static Desc, p: *mut u8, flag: usize) -> Value {
        Value { typ_: Some(t), ptr: p, flag }
    }

    pub fn IsValid(self) -> bool {
        self.typ_.is_some()
    }

    pub fn Kind(self) -> Kind {
        self.typ_.map(kind_of).unwrap_or(Invalid)
    }

    pub fn Type(self) -> Type {
        to_type(Some(self.must("reflect.Value.Type")))
    }

    pub fn CanAddr(self) -> bool {
        self.flag & ADDR != 0
    }

    pub fn CanSet(self) -> bool {
        self.flag & (ADDR | RO) == ADDR
    }

    pub fn CanInterface(self) -> bool {
        self.must("reflect.Value.CanInterface");
        self.flag & RO == 0
    }

    pub fn Bool(self) -> bool {
        let t = self.must("reflect.Value.Bool");
        match t.kind {
            K::Bool => unsafe { *(self.ptr as *const bool) },
            _ => Self::bad(t, "Bool"),
        }
    }

    pub fn Int(self) -> i64 {
        let t = self.must("reflect.Value.Int");
        unsafe {
            match t.kind {
                K::Int | K::Int64 => *(self.ptr as *const i64),
                K::Int8 => *(self.ptr as *const i8) as i64,
                K::Int16 => *(self.ptr as *const i16) as i64,
                K::Int32 => *(self.ptr as *const i32) as i64,
                _ => Self::bad(t, "Int"),
            }
        }
    }

    pub fn Uint(self) -> u64 {
        let t = self.must("reflect.Value.Uint");
        unsafe {
            match t.kind {
                K::Uint | K::Uint64 | K::Uintptr => *(self.ptr as *const u64),
                K::Uint8 => *(self.ptr as *const u8) as u64,
                K::Uint16 => *(self.ptr as *const u16) as u64,
                K::Uint32 => *(self.ptr as *const u32) as u64,
                _ => Self::bad(t, "Uint"),
            }
        }
    }

    pub fn Float(self) -> f64 {
        let t = self.must("reflect.Value.Float");
        unsafe {
            match t.kind {
                K::Float32 => *(self.ptr as *const f32) as f64,
                K::Float64 => *(self.ptr as *const f64),
                _ => Self::bad(t, "Float"),
            }
        }
    }

    pub fn Complex(self) -> C128 {
        let t = self.must("reflect.Value.Complex");
        unsafe {
            match t.kind {
                K::Complex64 => {
                    let c = &*(self.ptr as *const C64);
                    C128 { re: c.re as f64, im: c.im as f64 }
                }
                K::Complex128 => {
                    let c = &*(self.ptr as *const C128);
                    C128 { re: c.re, im: c.im }
                }
                _ => Self::bad(t, "Complex"),
            }
        }
    }

    /// A string's value; for other kinds, "<T Value>", as Go gives.
    pub fn String_(self) -> GoString {
        match self.typ_ {
            None => GoString::lit("<invalid Value>"),
            Some(t) if t.kind == K::String => unsafe { (*(self.ptr as *const GoString)).clone() },
            Some(t) => GoString::from_str(&format!("<{} Value>", t.name)),
        }
    }

    pub fn Len(self) -> isize {
        let t = self.must("reflect.Value.Len");
        unsafe {
            match (t.kind, t.ops) {
                (K::Slice, _) => (*(self.ptr as *const RawSlice)).len as isize,
                (K::Array, _) => t.len as isize,
                (K::String, _) => (*(self.ptr as *const GoString)).len(),
                (K::Map, Ops::Map { len, .. }) => len(self.ptr),
                (K::Chan, Ops::Chan { len, .. }) => len(self.ptr),
                (K::Pointer, _) if (t.elem.unwrap())().kind == K::Array => (t.elem.unwrap())().len as isize,
                _ => Self::bad(t, "Len"),
            }
        }
    }

    pub fn Cap(self) -> isize {
        let t = self.must("reflect.Value.Cap");
        unsafe {
            match (t.kind, t.ops) {
                (K::Slice, _) => (*(self.ptr as *const RawSlice)).cap as isize,
                (K::Array, _) => t.len as isize,
                (K::Chan, Ops::Chan { cap, .. }) => cap(self.ptr),
                (K::Pointer, _) if (t.elem.unwrap())().kind == K::Array => (t.elem.unwrap())().len as isize,
                _ => Self::bad(t, "Cap"),
            }
        }
    }

    pub fn Index(self, i: isize) -> Value {
        let t = self.must("reflect.Value.Index");
        match t.kind {
            K::Slice => {
                let s = unsafe { &*(self.ptr as *const RawSlice) };
                if i < 0 || i as usize >= s.len {
                    panic_str("reflect: slice index out of range".to_string());
                }
                let e = (t.elem.unwrap())();
                Value { typ_: Some(e), ptr: unsafe { s.p.add(i as usize * e.rsize) }, flag: ADDR | (self.flag & RO) }
            }
            K::Array => {
                if i < 0 || i as usize >= t.len {
                    panic_str("reflect: array index out of range".to_string());
                }
                let e = (t.elem.unwrap())();
                self.at(e, unsafe { self.ptr.add(i as usize * e.rsize) }, self.flag)
            }
            K::String => {
                let s = unsafe { &*(self.ptr as *const GoString) };
                if i < 0 || i >= s.len() {
                    panic_str("reflect: string index out of range".to_string());
                }
                boxed(&crate::types::UINT8, crate::mem::boxed(s.as_bytes()[i as usize]), self.flag & RO)
            }
            _ => Self::bad(t, "Index"),
        }
    }

    pub fn NumField(self) -> isize {
        let t = self.must("reflect.Value.NumField");
        if t.kind != K::Struct {
            Self::bad(t, "NumField");
        }
        t.fields.len() as isize
    }

    pub fn Field(self, i: isize) -> Value {
        let t = self.must("reflect.Value.Field");
        if t.kind != K::Struct {
            Self::bad(t, "Field");
        }
        let Some(f) = t.fields.get(i as usize) else { panic_str("reflect: Field index out of range".to_string()) };
        let ro = if f.exported { 0 } else { RO };
        self.at((f.typ)(), unsafe { self.ptr.add(f.offset) }, (self.flag & (ADDR | RO)) | ro)
    }

    pub fn FieldByName(self, name: GoString) -> Value {
        let t = self.must("reflect.Value.FieldByName");
        if t.kind != K::Struct {
            Self::bad(t, "FieldByName");
        }
        match field_by_name(t, &name.to_rust_lossy()) {
            None => Value::zero(),
            Some(path) => {
                let mut v = self;
                for i in path {
                    v = v.Field(i as isize);
                }
                v
            }
        }
    }

    /// The value a pointer points to, addressable; the value an
    /// interface holds.
    pub fn Elem(self) -> Value {
        let t = self.must("reflect.Value.Elem");
        match t.kind {
            K::Pointer => {
                let up = unsafe { (*(self.ptr as *const UPtr)).clone() };
                if up.p.is_null() {
                    return Value::zero();
                }
                Value { typ_: Some((t.elem.unwrap())()), ptr: up.p, flag: ADDR | (self.flag & RO) }
            }
            K::Interface => {
                let i = unsafe { crate::iface::iface_at(t, self.ptr) };
                match i.t {
                    Some(it) => Value { typ_: Some(it), ptr: i.value_box(), flag: self.flag & RO },
                    None => Value::zero(),
                }
            }
            _ => Self::bad(t, "Elem"),
        }
    }

    /// The first word of a pointer, map, channel, function or slice: null
    /// when it is nil.
    fn word(&self) -> usize {
        unsafe { *(self.ptr as *const usize) }
    }

    /// A function value's code pointer, the first word of its object: 0
    /// for nil.
    fn code(&self) -> usize {
        let a = match self.word() {
            0 => 0,
            w => unsafe { *(w as *const usize) },
        };
        crate::func::note_code(a);
        a
    }

    pub fn IsNil(self) -> bool {
        let t = self.must("reflect.Value.IsNil");
        match t.kind {
            K::Pointer | K::UnsafePointer | K::Map | K::Chan | K::Func | K::Interface | K::Slice => self.word() == 0,
            _ => Self::bad(t, "IsNil"),
        }
    }

    pub fn IsZero(self) -> bool {
        let t = self.must("reflect.Value.IsZero");
        unsafe {
            match t.kind {
                K::Bool => !*(self.ptr as *const bool),
                K::Int | K::Int8 | K::Int16 | K::Int32 | K::Int64 => self.Int() == 0,
                K::Uint | K::Uint8 | K::Uint16 | K::Uint32 | K::Uint64 | K::Uintptr => self.Uint() == 0,
                K::Float32 | K::Float64 => self.Float().to_bits() == 0,
                K::Complex64 | K::Complex128 => {
                    let c = self.Complex();
                    c.re.to_bits() == 0 && c.im.to_bits() == 0
                }
                K::String => (*(self.ptr as *const GoString)).len() == 0,
                K::Pointer | K::UnsafePointer | K::Map | K::Chan | K::Func | K::Interface | K::Slice => self.word() == 0,
                K::Array => (0..t.len as isize).all(|i| self.clone().Index(i).IsZero()),
                K::Struct => (0..t.fields.len() as isize).all(|i| self.clone().Field(i).IsZero()),
                K::Invalid => Self::bad(t, "IsZero"),
            }
        }
    }

    pub fn Pointer(self) -> usize {
        let t = self.must("reflect.Value.Pointer");
        match t.kind {
            K::Pointer | K::UnsafePointer | K::Map | K::Chan | K::Slice => self.word() as usize,
            // The code pointer, a function value's first word.
            K::Func => self.code(),
            _ => Self::bad(t, "Pointer"),
        }
    }

    pub fn UnsafePointer(self) -> UPtr {
        let t = self.must("reflect.Value.UnsafePointer");
        match t.kind {
            K::Pointer | K::UnsafePointer => unsafe { (*(self.ptr as *const UPtr)).clone() },
            K::Map | K::Chan | K::Slice => UPtr { p: self.word() as *mut u8 },
            K::Func => UPtr { p: self.code() as *mut u8 },
            _ => Self::bad(t, "UnsafePointer"),
        }
    }

    /// The value as an interface again.
    pub fn Interface(self) -> Iface {
        let t = self.must("reflect.Value.Interface");
        if self.flag & RO != 0 {
            panic_str("reflect.Value.Interface: cannot return value obtained from unexported field or method".to_string());
        }
        if t.kind == K::Interface {
            return unsafe { crate::iface::iface_at(t, self.ptr) };
        }
        Iface::with_type_arc(t, unsafe { (t.boxv)(self.ptr) })
    }

    pub fn Bytes(self) -> Slice<u8> {
        let t = self.must("reflect.Value.Bytes");
        let e = t.elem.map(|e| e().kind);
        match (t.kind, e) {
            (K::Slice, Some(K::Uint8)) => unsafe { (*(self.ptr as *const Slice<u8>)).clone() },
            (K::Array, Some(K::Uint8)) => {
                if self.flag & ADDR == 0 {
                    panic_str("reflect.Value.Bytes of unaddressable byte array".to_string());
                }
                Slice::from_raw(self.ptr, t.len, t.len)
            }
            _ => panic_str("reflect.Value.Bytes of non-byte slice".to_string()),
        }
    }

    /// v[i:j:k] of a slice.
    pub fn Slice3(self, i: isize, j: isize, k: isize) -> Value {
        let t = self.must("reflect.Value.Slice3");
        if t.kind != K::Slice {
            unsupported("Value.Slice3 of a non-slice");
        }
        let cap = unsafe { (*(self.ptr as *const RawSlice)).cap };
        if i < 0 || j < i || k < j || k as usize > cap {
            panic_str("reflect.Value.Slice3: slice index out of bounds".to_string());
        }
        let v = self.Slice_(i, j);
        unsafe { (*(v.ptr as *mut RawSlice)).cap = (k - i) as usize };
        v
    }

    /// v[i:j] of a slice or a string.
    pub fn Slice_(self, i: isize, j: isize) -> Value {
        let t = self.must("reflect.Value.Slice");
        if t.kind == K::String {
            let s = unsafe { &*(self.ptr as *const GoString) };
            if i < 0 || j < i || j > s.len() {
                panic_str("reflect.Value.Slice: string slice index out of bounds".to_string());
            }
            let sub = crate::go::GoBytes::slice(s, Some(i), Some(j), None);
            let v: Gc<Val> = unsafe { (t.boxv)(&sub as *const GoString as *const u8) };
            return boxed(t, v, self.flag & RO);
        }
        if t.kind != K::Slice {
            unsupported("Value.Slice of an array");
        }
        let s = unsafe { &*(self.ptr as *const RawSlice) };
        if i < 0 || j < i || j as usize > s.cap {
            panic_str("reflect.Value.Slice: slice index out of bounds".to_string());
        }
        let e = (t.elem.unwrap())();
        let v = unsafe { (t.boxv)(self.ptr) };
        let r = Gc::as_ptr(&v) as *const u8 as *mut RawSlice;
        unsafe {
            if (*r).len > 0 || i > 0 {
                (*r).p = (*r).p.add(i as usize * e.rsize);
            }
            (*r).len = (j - i) as usize;
            (*r).cap -= i as usize;
        }
        boxed(t, v, self.flag & RO)
    }

    /// Stores x, as Go's assignment does: into an interface, x boxed.
    pub fn Set(self, x: Value) {
        let t = self.must_set("Set");
        let xt = x.must("reflect.Value.Set");
        if x.flag & RO != 0 {
            panic_str("reflect: reflect.Value.Set using value obtained using unexported field".to_string());
        }
        if t.kind == K::Interface && xt.kind != K::Interface {
            if !implements(xt, t) {
                panic_str(format!("reflect.Set: value of type {} is not assignable to type {}", xt.name, t.name));
            }
            let b = Iface::with_type_arc(xt, unsafe { (xt.boxv)(x.ptr) });
            unsafe { crate::iface::set_iface_at(t, self.ptr, b) };
            return;
        }
        if !crate::iface::same(t, xt) && !(t.kind == K::Interface && xt.kind == K::Interface) {
            panic_str(format!("reflect.Set: value of type {} is not assignable to type {}", xt.name, t.name));
        }
        if t.kind == K::Interface && !crate::iface::same(t, xt) {
            // From one interface type to another: each has its own form.
            unsafe { crate::iface::set_iface_at(t, self.ptr, crate::iface::iface_at(xt, x.ptr)) };
            return;
        }
        unsafe { (t.copy)(self.ptr, x.ptr) }
    }

    pub fn SetBool(self, x: bool) {
        let t = self.must_set("SetBool");
        match t.kind {
            K::Bool => unsafe { *(self.ptr as *mut bool) = x },
            _ => Self::bad(t, "SetBool"),
        }
    }

    pub fn SetInt(self, x: i64) {
        let t = self.must_set("SetInt");
        unsafe {
            match t.kind {
                K::Int | K::Int64 => *(self.ptr as *mut i64) = x,
                K::Int8 => *(self.ptr as *mut i8) = x as i8,
                K::Int16 => *(self.ptr as *mut i16) = x as i16,
                K::Int32 => *(self.ptr as *mut i32) = x as i32,
                _ => Self::bad(t, "SetInt"),
            }
        }
    }

    pub fn SetUint(self, x: u64) {
        let t = self.must_set("SetUint");
        unsafe {
            match t.kind {
                K::Uint | K::Uint64 | K::Uintptr => *(self.ptr as *mut u64) = x,
                K::Uint8 => *self.ptr = x as u8,
                K::Uint16 => *(self.ptr as *mut u16) = x as u16,
                K::Uint32 => *(self.ptr as *mut u32) = x as u32,
                _ => Self::bad(t, "SetUint"),
            }
        }
    }

    pub fn SetFloat(self, x: f64) {
        let t = self.must_set("SetFloat");
        unsafe {
            match t.kind {
                K::Float32 => *(self.ptr as *mut f32) = x as f32,
                K::Float64 => *(self.ptr as *mut f64) = x,
                _ => Self::bad(t, "SetFloat"),
            }
        }
    }

    pub fn SetComplex(self, x: C128) {
        let t = self.must_set("SetComplex");
        unsafe {
            match t.kind {
                K::Complex64 => *(self.ptr as *mut C64) = C64 { re: x.re as f32, im: x.im as f32 },
                K::Complex128 => *(self.ptr as *mut C128) = x,
                _ => Self::bad(t, "SetComplex"),
            }
        }
    }

    pub fn SetString(self, x: GoString) {
        let t = self.must_set("SetString");
        match t.kind {
            K::String => unsafe { *(self.ptr as *mut GoString) = x },
            _ => Self::bad(t, "SetString"),
        }
    }

    pub fn SetLen(self, n: isize) {
        let t = self.must_set("SetLen");
        if t.kind != K::Slice {
            Self::bad(t, "SetLen");
        }
        let s = unsafe { &mut *(self.ptr as *mut RawSlice) };
        if n < 0 || n as usize > s.cap {
            panic_str("reflect: slice length out of range in SetLen".to_string());
        }
        s.len = n as usize;
    }

    pub fn NumMethod(self) -> isize {
        let t = self.must("reflect.Value.NumMethod");
        Type::NumMethod(&to_type(Some(t)))
    }

    /// The nested field the index path names, through embedded pointers.
    pub fn FieldByIndex(self, index: Slice<isize>) -> Value {
        match self.FieldByIndexErr(index) {
            (v, e) if e.0.is_nil() => v,
            (_, _) => panic_str("reflect: indirection through nil pointer to embedded struct".to_string()),
        }
    }

    /// FieldByIndex, with an error for a nil embedded pointer on the way.
    pub fn FieldByIndexErr(self, index: Slice<isize>) -> (Value, crate::go::error) {
        let mut v = self;
        for (i, &x) in index.as_slice().iter().enumerate() {
            if i > 0 {
                let t = v.must("reflect.Value.FieldByIndexErr");
                if t.kind == K::Pointer && (t.elem.unwrap())().kind == K::Struct {
                    if v.clone().IsNil() {
                        let st = (t.elem.unwrap())();
                        let msg = format!("reflect: indirection through nil pointer to embedded struct field {}", st.named);
                        return (Value::zero(), crate::panic::error_value(&msg).to::<crate::go::error>());
                    }
                    v = v.Elem();
                }
            }
            v = v.Field(x);
        }
        (v, Zero::zero())
    }

    /// A receive from a channel, blocking: the value and whether it was
    /// sent, not the zero value of a closed channel.
    pub fn Recv(self) -> (Value, bool) {
        let t = self.must("reflect.Value.Recv");
        let Ops::Chan { recv, .. } = t.ops else { Self::bad(t, "Recv") };
        if t.chan_dir & 1 == 0 {
            panic_str("reflect: recv on send-only channel".to_string());
        }
        let (v, ok) = unsafe { recv(self.ptr) };
        (boxed((t.elem.unwrap())(), v, 0), ok)
    }

    /// A send on a channel, blocking.
    pub fn Send_(self, x: Value) {
        let t = self.must("reflect.Value.Send");
        let Ops::Chan { send, .. } = t.ops else { Self::bad(t, "Send") };
        if t.chan_dir & 2 == 0 {
            panic_str("reflect: send on recv-only channel".to_string());
        }
        // As Set assigns: the element's own type, or an interface type
        // the value's implements.
        let et = (t.elem.unwrap())();
        let xt = x.must("reflect.Value.Send");
        let b: Gc<Val> = if et.kind == K::Interface && xt.kind != K::Interface {
            if !implements(xt, et) {
                panic_str(format!("reflect.Value.Send: value of type {} is not assignable to type {}", xt.name, et.name));
            }
            box_iface(et, Iface::with_type_arc(xt, unsafe { (xt.boxv)(x.ptr) }))
        } else if et.kind == K::Interface && xt.kind == K::Interface {
            box_iface(et, unsafe { crate::iface::iface_at(xt, x.ptr) })
        } else if crate::iface::same(et, xt) {
            unsafe { (xt.boxv)(x.ptr) }
        } else {
            panic_str(format!("reflect.Value.Send: value of type {} is not assignable to type {}", xt.name, et.name))
        };
        unsafe { send(self.ptr, &*b) }
    }

    pub fn Close(self) {
        let t = self.must("reflect.Value.Close");
        let Ops::Chan { close, .. } = t.ops else { Self::bad(t, "Close") };
        unsafe { close(self.ptr) }
    }

    /// The values a range over this value gives, as reflect.Value.Seq.
    pub fn Seq(self) -> crate::native::iter::Seq<Value> {
        let t = self.must("reflect.Value.Seq");
        let v = self;
        let f = move |yield_: Func<dyn Fn(Value) -> bool + Send + Sync>| {
            let y = |x: Value| (yield_.get())(x);
            match t.kind {
                K::Int | K::Int8 | K::Int16 | K::Int32 | K::Int64 => {
                    let n = v.clone().Int();
                    let mut i = 0i64;
                    while i < n && y(ValueOf(Iface::new(i)).Convert(to_type(Some(t)))) {
                        i += 1;
                    }
                }
                K::Uint | K::Uint8 | K::Uint16 | K::Uint32 | K::Uint64 | K::Uintptr => {
                    let n = v.clone().Uint();
                    let mut i = 0u64;
                    while i < n && y(ValueOf(Iface::new(i)).Convert(to_type(Some(t)))) {
                        i += 1;
                    }
                }
                K::Array | K::Slice | K::String => {
                    if t.kind == K::String {
                        for (i, _) in v.clone().String_().runes() {
                            if !y(ValueOf(Iface::new(i))) {
                                return;
                            }
                        }
                        return;
                    }
                    for i in 0..v.clone().Len() {
                        if !y(ValueOf(Iface::new(i))) {
                            return;
                        }
                    }
                }
                K::Pointer if (t.elem.unwrap())().kind == K::Array => {
                    for i in 0..v.clone().Len() {
                        if !y(ValueOf(Iface::new(i))) {
                            return;
                        }
                    }
                }
                K::Map => {
                    for k in v.clone().MapKeys().as_slice() {
                        if !y(k.clone()) {
                            return;
                        }
                    }
                }
                K::Chan => loop {
                    let (x, ok) = v.clone().Recv();
                    if !ok || !y(x) {
                        return;
                    }
                },
                K::Func if t.sig().params.len() == 1 && t.sig().results.is_empty() => {
                    let rf = MakeFunc(Type::In(&to_type(Some(t)), 0), Func::from(move |ins: Slice<Value>| -> Slice<Value> {
                        Slice::from(vec![ValueOf(Iface::new((yield_.get())(ins.as_slice()[0].clone())))])
                    }));
                    v.clone().Call(Slice::from(vec![rf]));
                }
                _ => panic_str(format!("reflect: {} cannot produce iter.Seq[Value]", t.name)),
            }
        };
        crate::native::iter::Seq(Func::from(f))
    }

    /// The pairs a range over this value gives, as reflect.Value.Seq2.
    pub fn Seq2(self) -> crate::native::iter::Seq2<Value, Value> {
        let t = self.must("reflect.Value.Seq2");
        let v = self;
        let f = move |yield_: Func<dyn Fn(Value, Value) -> bool + Send + Sync>| {
            let y = |a: Value, b: Value| (yield_.get())(a, b);
            match t.kind {
                K::Array | K::Slice => {
                    for i in 0..v.clone().Len() {
                        if !y(ValueOf(Iface::new(i)), v.clone().Index(i)) {
                            return;
                        }
                    }
                }
                K::Pointer if (t.elem.unwrap())().kind == K::Array => {
                    let a = v.clone().Elem();
                    for i in 0..a.clone().Len() {
                        if !y(ValueOf(Iface::new(i)), a.clone().Index(i)) {
                            return;
                        }
                    }
                }
                K::String => {
                    for (i, r) in v.clone().String_().runes() {
                        if !y(ValueOf(Iface::new(i)), ValueOf(Iface::new(r))) {
                            return;
                        }
                    }
                }
                K::Map => {
                    for k in v.clone().MapKeys().as_slice() {
                        if !y(k.clone(), v.clone().MapIndex(k.clone())) {
                            return;
                        }
                    }
                }
                K::Func if t.sig().params.len() == 1 && t.sig().results.is_empty() => {
                    let rf = MakeFunc(Type::In(&to_type(Some(t)), 0), Func::from(move |ins: Slice<Value>| -> Slice<Value> {
                        let ins = ins.as_slice();
                        Slice::from(vec![ValueOf(Iface::new((yield_.get())(ins[0].clone(), ins[1].clone())))])
                    }));
                    v.clone().Call(Slice::from(vec![rf]));
                }
                _ => panic_str(format!("reflect: {} cannot produce iter.Seq2[Value, Value]", t.name)),
            }
        };
        crate::native::iter::Seq2(Func::from(f))
    }

    /// The method value of the value's i'th exported method, by name
    /// order: a function of the method's type without its receiver.
    pub fn Method(self, i: isize) -> Value {
        let t = self.must("reflect.Value.Method");
        let keys = exported_method_keys(t);
        if i < 0 || i as usize >= keys.len() {
            panic_str("reflect: Method index out of range".to_string());
        }
        self.method_value(t, keys[i as usize])
    }

    /// The method value of the exported method with this name, or the
    /// zero Value.
    pub fn MethodByName(self, name: GoString) -> Value {
        let t = self.must("reflect.Value.MethodByName");
        let name = name.to_rust_lossy();
        match exported_method_keys(t).into_iter().find(|k| is_exported(k) && crate::iface::method_name(k) == name) {
            Some(k) => self.method_value(t, k),
            None => Value::zero(),
        }
    }

    /// The method `key` bound to this value; an interface's method is
    /// its dynamic value's.
    fn method_value(&self, t: &'static Desc, key: &str) -> Value {
        let (rt, recv) = if t.kind == K::Interface {
            let i = unsafe { crate::iface::iface_at(t, self.ptr) };
            match i.t {
                Some(dt) => (dt.runtime(), unsafe { (dt.boxv)(i.value_addr()) }),
                None => panic_str("reflect: Method on nil interface value".to_string()),
            }
        } else {
            (t, unsafe { (t.boxv)(self.ptr) })
        };
        let Some(m) = rt.method_entry(key) else { panic_str(format!("reflect: {} has no method {}", rt.name, key)) };
        boxed((m.typ)(), (m.bind)(m.f, recv), self.flag & RO)
    }

    pub fn MapRange(self) -> Ptr<MapIter> {
        let t = self.must("reflect.Value.MapRange");
        if t.kind != K::Map {
            Self::bad(t, "MapRange");
        }
        Ptr::new(MapIter { m: self, ..MapIter::zero() })
    }

    pub fn MapKeys(self) -> Slice<Value> {
        let t = self.must("reflect.Value.MapKeys");
        Slice::from_vec(map_entries(&self, t).into_iter().map(|(k, _)| k).collect())
    }

    pub fn MapIndex(self, key: Value) -> Value {
        let t = self.must("reflect.Value.MapIndex");
        let Ops::Map { index, .. } = t.ops else { Self::bad(t, "MapIndex") };
        let kt = key.must("reflect.Value.MapIndex");
        let k = unsafe { (kt.boxv)(key.ptr) };
        match unsafe { index(self.ptr, &*k) } {
            Some(v) => boxed((t.elem.unwrap())(), v, self.flag & RO),
            None => Value::zero(),
        }
    }

    /// A pointer to the value, which must be addressable.
    pub fn Addr(self) -> Value {
        let t = self.must("reflect.Value.Addr");
        if self.flag & ADDR == 0 {
            panic_str("reflect.Value.Addr of unaddressable value".to_string());
        }
        let p = ptr_to(t);
        // A Ptr of any element type is laid out as a UPtr.
        let up = UPtr { p: self.ptr };
        let v = unsafe { ((p.typ)().boxv)(&up as *const UPtr as *const u8) };
        boxed((p.typ)(), v, self.flag & RO)
    }

    pub fn UnsafeAddr(self) -> usize {
        self.must("reflect.Value.UnsafeAddr");
        if self.flag & ADDR == 0 {
            panic_str("reflect.Value.UnsafeAddr of unaddressable value".to_string());
        }
        self.ptr as usize
    }

    /// Sets the value to its type's zero value.
    /// Go 1.21's Clear: deletes every entry of a map, or sets every
    /// element of a slice to its zero value.
    pub fn Clear(self) {
        let t = self.must("reflect.Value.Clear");
        match (t.kind, t.ops) {
            (K::Map, Ops::Map { clear, .. }) => unsafe { clear(self.ptr) },
            (K::Slice, _) => {
                let s = unsafe { &*(self.ptr as *const RawSlice) };
                let e = (t.elem.unwrap())();
                let z = (e.zero)();
                for i in 0..s.len {
                    unsafe { (e.copy)(s.p.add(i * e.rsize), Gc::as_ptr(&z) as *const u8) }
                }
            }
            _ => Self::bad(t, "Clear"),
        }
    }

    pub fn SetZero(self) {
        let t = self.must_set("SetZero");
        let z = (t.zero)();
        unsafe { (t.copy)(self.ptr, Gc::as_ptr(&z) as *const u8) }
    }

    pub fn SetBytes(self, x: Slice<u8>) {
        let t = self.must_set("SetBytes");
        if t.kind != K::Slice || t.elem.map(|e| e().kind) != Some(K::Uint8) {
            panic_str("reflect.Value.SetBytes of non-byte slice".to_string());
        }
        // A named byte slice type is a transparent newtype of Slice<u8>.
        unsafe { *(self.ptr as *mut Slice<u8>) = x }
    }

    /// m[key] = elem, or delete(m, key) when elem is the zero Value.
    pub fn SetMapIndex(self, key: Value, elem: Value) {
        let t = self.must("reflect.Value.SetMapIndex");
        let Ops::Map { set, .. } = t.ops else { Self::bad(t, "SetMapIndex") };
        if self.flag & RO != 0 || key.flag & RO != 0 {
            panic_str("reflect: reflect.Value.SetMapIndex using value obtained using unexported field".to_string());
        }
        let k = assigned(&key, (t.key.unwrap())(), "reflect.Value.SetMapIndex");
        if elem.typ_.is_none() {
            unsafe { set(self.ptr, &*k, None) };
            return;
        }
        if elem.flag & RO != 0 {
            panic_str("reflect: reflect.Value.SetMapIndex using value obtained using unexported field".to_string());
        }
        let e = assigned(&elem, (t.elem.unwrap())(), "reflect.Value.SetMapIndex");
        unsafe { set(self.ptr, &*k, Some(&*e)) };
    }

    /// Makes room for n more elements in a slice, as Go's growslice
    /// would, when its capacity is short.
    pub fn Grow(self, n: isize) {
        let t = self.must_set("Grow");
        let Ops::Slice { make } = t.ops else { Self::bad(t, "Grow") };
        if n < 0 {
            panic_str("reflect.Value.Grow: negative len".to_string());
        }
        let s = unsafe { &*(self.ptr as *const RawSlice) };
        let len = s.len;
        if len + n as usize <= s.cap {
            return;
        }
        let e = (t.elem.unwrap())();
        let cap = crate::slice::grow_cap(len + n as usize, s.cap, e.size, !crate::go::has_pointers(e));
        let v = make(len as isize, cap as isize);
        let np = unsafe { (*(Gc::as_ptr(&v) as *const RawSlice)).p };
        for i in 0..len {
            unsafe { (e.copy)(np.add(i * e.rsize), s.p.add(i * e.rsize)) }
        }
        unsafe { (t.copy)(self.ptr, Gc::as_ptr(&v) as *const u8) }
    }

    /// v == u, as Go's == compares two values of the same type; values of
    /// different types are not equal.
    pub fn Equal(self, u: Value) -> bool {
        let (mut v, mut u) = (self, u);
        if v.typ_.map(|t| t.kind) == Some(K::Interface) {
            v = v.Elem();
        }
        if u.typ_.map(|t| t.kind) == Some(K::Interface) {
            u = u.Elem();
        }
        let (Some(vt), Some(ut)) = (v.typ_, u.typ_) else {
            return v.typ_.is_none() && u.typ_.is_none();
        };
        if !crate::iface::same(vt, ut) {
            return false;
        }
        let Some(eq) = vt.eq else {
            panic_str(format!("reflect.Value.Equal: values of type {} are not comparable", vt.name))
        };
        unsafe { eq(&*(vt.boxv)(v.ptr), &*(vt.boxv)(u.ptr)) }
    }

    /// Whether x does not fit the value's signed integer type.
    pub fn OverflowInt(self, x: i64) -> bool {
        let t = self.must("reflect.Value.OverflowInt");
        match t.kind {
            K::Int | K::Int8 | K::Int16 | K::Int32 | K::Int64 => {
                let shift = 64 - t.size * 8;
                ((x << shift) >> shift) != x
            }
            _ => Self::bad(t, "OverflowInt"),
        }
    }

    /// Whether x does not fit the value's unsigned integer type.
    pub fn OverflowUint(self, x: u64) -> bool {
        let t = self.must("reflect.Value.OverflowUint");
        match t.kind {
            K::Uint | K::Uintptr | K::Uint8 | K::Uint16 | K::Uint32 | K::Uint64 => {
                let shift = 64 - t.size * 8;
                ((x << shift) >> shift) != x
            }
            _ => Self::bad(t, "OverflowUint"),
        }
    }

    /// Whether x does not fit the value's float type.
    pub fn OverflowFloat(self, x: f64) -> bool {
        let t = self.must("reflect.Value.OverflowFloat");
        match t.kind {
            K::Float32 => {
                let x = x.abs();
                (f32::MAX as f64) < x && x <= f64::MAX
            }
            K::Float64 => false,
            _ => Self::bad(t, "OverflowFloat"),
        }
    }

    /// The value converted to type t, as Go's conversion T(x) does; it
    /// panics if the conversion is not allowed.
    pub fn Convert(self, t: Type) -> Value {
        if t.is_nil() {
            panic_str("reflect: nil type passed to Value.Convert".to_string());
        }
        let st = self.must("reflect.Value.Convert");
        let dt = type_of(&t);
        match convert_op(st, dt) {
            Some(op) => convert(&self, st, dt, op),
            None => panic_str(format!("reflect.Value.Convert: value of type {} cannot be converted to type {}", st.name, dt.name)),
        }
    }

    /// Whether Convert to t would succeed: the types convert, and a slice
    /// converted to an array is long enough.
    pub fn CanConvert(self, t: Type) -> bool {
        let st = self.must("reflect.Value.CanConvert");
        let dt = type_of(&t);
        match convert_op(st, dt) {
            None => false,
            Some(Cvt::SliceArray) => dt.len as isize <= self.Len(),
            Some(Cvt::SliceArrayPtr) => (dt.elem.unwrap())().len as isize <= self.Len(),
            Some(_) => true,
        }
    }
}

// ---- Conversions (Go's convertOp in reflect/value.go).

#[derive(Clone, Copy)]
enum Cvt {
    Int,
    Uint,
    Float,
    Complex,
    IntString,
    UintString,
    StringBytes,
    StringRunes,
    BytesString,
    RunesString,
    SliceArray,
    SliceArrayPtr,
    Direct,
    ToInterface,
}

fn kind_is_int(k: K) -> bool {
    matches!(k, K::Int | K::Int8 | K::Int16 | K::Int32 | K::Int64)
}
fn kind_is_uint(k: K) -> bool {
    matches!(k, K::Uint | K::Uint8 | K::Uint16 | K::Uint32 | K::Uint64 | K::Uintptr)
}
fn kind_is_float(k: K) -> bool {
    matches!(k, K::Float32 | K::Float64)
}

/// How a value of type src converts to type dst, if it does.
fn convert_op(src: &'static Desc, dst: &'static Desc) -> Option<Cvt> {
    let (sk, dk) = (src.kind, dst.kind);
    let elem = |t: &'static Desc| t.elem.map(|e| e());
    // As reflect's convertOp: an element of a type no package declares.
    let unnamed_elem = |t: &'static Desc, k: K| elem(t).map(|e| e.kind == k && e.pkg_path.is_empty()).unwrap_or(false);
    if kind_is_int(sk) || kind_is_uint(sk) {
        let int = kind_is_int(sk);
        if kind_is_int(dk) || kind_is_uint(dk) {
            return Some(if int { Cvt::Int } else { Cvt::Uint });
        }
        if kind_is_float(dk) {
            return Some(Cvt::Float);
        }
        if dk == K::String {
            return Some(if int { Cvt::IntString } else { Cvt::UintString });
        }
    }
    if kind_is_float(sk) && (kind_is_int(dk) || kind_is_uint(dk) || kind_is_float(dk)) {
        return Some(Cvt::Float);
    }
    if matches!(sk, K::Complex64 | K::Complex128) && matches!(dk, K::Complex64 | K::Complex128) {
        return Some(Cvt::Complex);
    }
    if sk == K::String && dk == K::Slice {
        if unnamed_elem(dst, K::Uint8) {
            return Some(Cvt::StringBytes);
        }
        if unnamed_elem(dst, K::Int32) {
            return Some(Cvt::StringRunes);
        }
    }
    if sk == K::Slice {
        if dk == K::String && unnamed_elem(src, K::Uint8) {
            return Some(Cvt::BytesString);
        }
        if dk == K::String && unnamed_elem(src, K::Int32) {
            return Some(Cvt::RunesString);
        }
        let se = elem(src).unwrap();
        if dk == K::Array && same(se, elem(dst).unwrap()) {
            return Some(Cvt::SliceArray);
        }
        if dk == K::Pointer {
            let a = elem(dst).unwrap();
            if a.kind == K::Array && same(se, elem(a).unwrap()) {
                return Some(Cvt::SliceArrayPtr);
            }
        }
    }
    if identical_underlying(src, dst) {
        return Some(Cvt::Direct);
    }
    if sk == K::Pointer && dk == K::Pointer && src.named.is_empty() && dst.named.is_empty() && identical_underlying(elem(src).unwrap(), elem(dst).unwrap()) {
        return Some(Cvt::Direct);
    }
    if dk == K::Interface && implements(src, dst) {
        return Some(Cvt::ToInterface);
    }
    None
}

/// Whether two types have identical underlying types: the same kind,
/// and identical element, key, field, parameter or method types.
fn identical_underlying(a: &'static Desc, b: &'static Desc) -> bool {
    if same(a, b) {
        return true;
    }
    if a.kind != b.kind {
        return false;
    }
    let same_opt = |x: Option<fn() -> &'static Desc>, y: Option<fn() -> &'static Desc>| match (x, y) {
        (Some(x), Some(y)) => same(x(), y()),
        (None, None) => true,
        _ => false,
    };
    match a.kind {
        K::Array => a.len == b.len && same_opt(a.elem, b.elem),
        K::Slice | K::Pointer => same_opt(a.elem, b.elem),
        K::Chan => a.chan_dir == b.chan_dir && same_opt(a.elem, b.elem),
        K::Map => same_opt(a.key, b.key) && same_opt(a.elem, b.elem),
        K::Func => {
            let (a, b) = (a.sig(), b.sig());
            a.variadic == b.variadic
                && a.params.len() == b.params.len()
                && a.results.len() == b.results.len()
                && a.params.iter().zip(b.params).all(|(x, y)| same(x, y))
                && a.results.iter().zip(b.results).all(|(x, y)| same(x, y))
        }
        K::Struct => {
            a.fields.len() == b.fields.len()
                && a.fields.iter().zip(b.fields).all(|(x, y)| {
                    x.name == y.name && x.embedded == y.embedded && x.tag == y.tag && same((x.typ)(), (y.typ)()) && (x.exported || a.pkg_path == b.pkg_path)
                })
        }
        K::Interface => a.imethods == b.imethods,
        // A basic kind is its own underlying type.
        _ => true,
    }
}

/// A new, settable value of type t, for a conversion to fill in.
fn fresh(t: &'static Desc) -> Value {
    boxed(t, (t.zero)(), ADDR)
}

/// Stores x, a value of t's Rust layout, into the value v of type t.
fn store_raw<X>(v: &Value, t: &'static Desc, x: X) {
    unsafe { (t.copy)(v.ptr, &x as *const X as *const u8) }
}

/// The result of a conversion: not addressable, read-only if v was.
fn converted(out: Value, v: &Value) -> Value {
    Value { flag: v.flag & RO, ..out }
}

fn convert(v: &Value, st: &'static Desc, dt: &'static Desc, op: Cvt) -> Value {
    let out = fresh(dt);
    match op {
        Cvt::Int | Cvt::Uint => {
            let bits = if matches!(op, Cvt::Int) { v.clone().Int() as u64 } else { v.clone().Uint() };
            if kind_is_int(dt.kind) {
                out.clone().SetInt(bits as i64)
            } else if kind_is_uint(dt.kind) {
                out.clone().SetUint(bits)
            } else if matches!(op, Cvt::Int) {
                out.clone().SetFloat(bits as i64 as f64)
            } else {
                out.clone().SetFloat(bits as f64)
            }
        }
        Cvt::Float => {
            let f = if kind_is_float(st.kind) { v.clone().Float() } else if kind_is_int(st.kind) { v.clone().Int() as f64 } else { v.clone().Uint() as f64 };
            if kind_is_int(dt.kind) {
                out.clone().SetInt(f as i64)
            } else if kind_is_uint(dt.kind) {
                out.clone().SetUint(f as u64)
            } else {
                out.clone().SetFloat(f)
            }
        }
        Cvt::Complex => out.clone().SetComplex(v.clone().Complex()),
        Cvt::IntString => out.clone().SetString(GoString::from_rune(v.clone().Int())),
        Cvt::UintString => {
            let u = v.clone().Uint();
            out.clone().SetString(GoString::from_rune(if u > 0x10FFFF { -1 } else { u as i64 }))
        }
        Cvt::StringBytes => store_raw(&out, dt, Slice::from(v.clone().String_().as_bytes().to_vec())),
        Cvt::StringRunes => store_raw(&out, dt, v.clone().String_().to_runes()),
        Cvt::BytesString => out.clone().SetString(GoString::from_bytes(unsafe { (*(v.ptr as *const Slice<u8>)).as_slice() })),
        Cvt::RunesString => out.clone().SetString(GoString::from_runes(unsafe { &*(v.ptr as *const Slice<i32>) })),
        Cvt::SliceArray => {
            let n = dt.len;
            let s = unsafe { &*(v.ptr as *const RawSlice) };
            if n > s.len {
                panic_str(format!("reflect: cannot convert slice with length {} to array or pointer to array with length {}", s.len, n));
            }
            let e = (dt.elem.unwrap())();
            for i in 0..n {
                unsafe { (e.copy)(out.ptr.add(i * e.rsize), s.p.add(i * e.rsize)) }
            }
        }
        Cvt::SliceArrayPtr => unsupported("Value.Convert of a slice to a pointer to an array"),
        Cvt::Direct => return converted(boxed(dt, unsafe { (dt.boxv)(v.ptr) }, 0), v),
        Cvt::ToInterface => {
            let i = if st.kind == K::Interface { unsafe { crate::iface::iface_at(st, v.ptr) } } else { Iface::with_type_arc(st, unsafe { (st.boxv)(v.ptr) }) };
            return converted(boxed(dt, box_iface(dt, i), 0), v);
        }
    }
    converted(out, v)
}

/// x boxed as a value of type t, as Go's assignment converts it: into an
/// interface type, boxed as an interface.
fn assigned(x: &Value, t: &'static Desc, ctx: &str) -> Gc<Val> {
    let xt = x.must(ctx);
    if t.kind == K::Interface && xt.kind != K::Interface {
        if !implements(xt, t) {
            panic_str(format!("{ctx}: value of type {} is not assignable to type {}", xt.name, t.name));
        }
        return box_iface(t, Iface::with_type_arc(xt, unsafe { (xt.boxv)(x.ptr) }));
    }
    if !crate::iface::same(t, xt) && !(t.kind == K::Interface && xt.kind == K::Interface) {
        panic_str(format!("{ctx}: value of type {} is not assignable to type {}", xt.name, t.name));
    }
    if t.kind == K::Interface && !crate::iface::same(t, xt) {
        return box_iface(t, unsafe { crate::iface::iface_at(xt, x.ptr) });
    }
    unsafe { (t.boxv)(x.ptr) }
}

/// An interface value boxed as a value of the interface type `t`, in
/// t's form: an Iface, or a NonEmpty with its itab for t.
fn box_iface(t: &'static Desc, i: Iface) -> Gc<Val> {
    if t.itab {
        crate::mem::boxed(crate::iface::NonEmpty::of(i, t))
    } else {
        crate::mem::boxed(i)
    }
}

/// A map's entries, each key and value boxed.
fn map_entries(v: &Value, t: &'static Desc) -> Vec<(Value, Value)> {
    let Ops::Map { entries, .. } = t.ops else { Value::bad(t, "MapRange") };
    let (kt, et) = ((t.key.unwrap())(), (t.elem.unwrap())());
    unsafe { entries(v.ptr) }.into_iter().map(|(k, e)| (boxed(kt, k, v.flag & RO), boxed(et, e, v.flag & RO))).collect()
}

// ---- MapIter.

/// An iteration over a map, from Value.MapRange: the slots the map had
/// at the first Next, each produced while its entry is still in the map,
/// as Go's map iteration skips an entry deleted before it is reached.
#[derive(Clone, Copy)]
pub struct MapIter {
    pub m: Value,
    /// The map's slots, from the first Next, and the next one to look at.
    pub slots: usize,
    pub next: usize,
    pub started: bool,
    pub done: bool,
    /// The entry Next found.
    pub key: Value,
    pub val: Value,
}

impl Zero for MapIter {
    fn zero() -> Self {
        MapIter { m: Value::zero(), slots: 0, next: 0, started: false, done: false, key: Value::zero(), val: Value::zero() }
    }
}

impl MapIter {
    pub fn Next(p: Ptr<MapIter>) -> bool {
        p.with_mut(|it| {
            let Some(t) = it.m.typ_ else { panic_str("MapIter.Next called on an iterator that does not have an associated map Value".to_string()) };
            let Ops::Map { begin_range, slot, end_range, .. } = t.ops else { Value::bad(t, "MapRange") };
            if it.done {
                panic_str("MapIter.Next called on exhausted iterator".to_string());
            }
            if !it.started {
                it.started = true;
                it.slots = unsafe { begin_range(it.m.ptr) };
            }
            let (kt, et) = ((t.key.unwrap())(), (t.elem.unwrap())());
            while it.next < it.slots {
                let i = it.next;
                it.next += 1;
                if let Some((k, v)) = unsafe { slot(it.m.ptr, i) } {
                    it.key = boxed(kt, k, it.m.flag & RO);
                    it.val = boxed(et, v, it.m.flag & RO);
                    return true;
                }
            }
            unsafe { end_range(it.m.ptr) };
            it.done = true;
            it.key = Value::zero();
            it.val = Value::zero();
            false
        })
    }

    pub fn Key(p: Ptr<MapIter>) -> Value {
        p.with(|it| match it.key.typ_ {
            Some(_) => it.key,
            None => panic_str("MapIter.Key called before Next or on exhausted iterator".to_string()),
        })
    }

    pub fn Value(p: Ptr<MapIter>) -> Value {
        p.with(|it| match it.val.typ_ {
            Some(_) => it.val,
            None => panic_str("MapIter.Value called before Next or on exhausted iterator".to_string()),
        })
    }

    pub fn Reset(p: Ptr<MapIter>, v: Value) {
        p.with_mut(|it| *it = MapIter { m: v, ..MapIter::zero() })
    }
}

impl GoType for MapIter {
    fn go_type() -> &'static Desc {
        describe::<Self>("reflect.MapIter", "reflect", K::Struct, 40, || vec![], Parts::None)
    }
}

// ---- DeepEqual.

/// Go's reflect.DeepEqual.
pub fn DeepEqual(x: Iface, y: Iface) -> bool {
    if x.is_nil() || y.is_nil() {
        return x.is_nil() && y.is_nil();
    }
    let (a, b) = (ValueOf(x), ValueOf(y));
    if !same_opt(a.typ_, b.typ_) {
        return false;
    }
    deep_equal(&a, &b, &mut HashSet::new())
}

fn deep_equal(a: &Value, b: &Value, seen: &mut HashSet<(usize, usize, usize)>) -> bool {
    let (Some(t), Some(u)) = (a.typ_, b.typ_) else { return a.typ_.is_none() && b.typ_.is_none() };
    if !crate::iface::same(t, u) {
        return false;
    }
    // A cycle through pointers, maps or slices is equal where it closes.
    if matches!(t.kind, K::Pointer | K::Map | K::Slice) {
        let (p, q) = (a.word(), b.word());
        if p != 0 && q != 0 && !seen.insert((p, q, t as *const Desc as usize)) {
            return true;
        }
    }
    match t.kind {
        K::Array => (0..t.len as isize).all(|i| deep_equal(&a.clone().Index(i), &b.clone().Index(i), seen)),
        K::Slice => {
            if (a.word() == 0) != (b.word() == 0) {
                return false;
            }
            let n = a.clone().Len();
            if n != b.clone().Len() {
                return false;
            }
            if a.word() == b.word() {
                return true;
            }
            (0..n).all(|i| deep_equal(&a.clone().Index(i), &b.clone().Index(i), seen))
        }
        K::Interface => {
            if a.word() == 0 || b.word() == 0 {
                return a.word() == b.word();
            }
            deep_equal(&a.clone().Elem(), &b.clone().Elem(), seen)
        }
        K::Pointer => {
            if a.word() == b.word() {
                return true;
            }
            deep_equal(&a.clone().Elem(), &b.clone().Elem(), seen)
        }
        K::Struct => (0..t.fields.len() as isize).all(|i| deep_equal(&a.clone().Field(i), &b.clone().Field(i), seen)),
        K::Map => {
            if (a.word() == 0) != (b.word() == 0) {
                return false;
            }
            if a.clone().Len() != b.clone().Len() {
                return false;
            }
            if a.word() == b.word() {
                return true;
            }
            map_entries(a, t).iter().all(|(k, v)| {
                let w = b.clone().MapIndex(k.clone());
                w.typ_.is_some() && deep_equal(v, &w, seen)
            })
        }
        K::Func => a.word() == 0 && b.word() == 0,
        _ => match t.eq {
            Some(eq) => unsafe { eq(&*(t.boxv)(a.ptr), &*(t.boxv)(b.ptr)) },
            None => false,
        },
    }
}

/// Whether a type implements an interface type, by their method keys.
pub(crate) fn implements(t: &'static Desc, u: &'static Desc) -> bool {
    if u.kind != K::Interface {
        panic_str("reflect: non-interface type passed to Type.Implements".to_string());
    }
    if t.kind == K::Interface {
        return u.imethods.iter().all(|m| t.imethods.contains(m));
    }
    t.implements(u.imethods)
}

/// Go's assignability, as far as a descriptor tells it.
pub(crate) fn assignable_to(t: &'static Desc, u: &'static Desc) -> bool {
    if crate::iface::same(t, u) {
        return true;
    }
    if u.kind == K::Interface {
        return implements(t, u);
    }
    false
}
