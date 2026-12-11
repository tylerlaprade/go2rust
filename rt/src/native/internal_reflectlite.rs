//! internal/reflectlite, by hand: the part of reflect that errors and
//! sort use, over the runtime's type descriptors.
//!
//! A Value is a descriptor, the address of a value of that type in Go
//! memory, and whether that address may be assigned through.

use crate::go::{describe, describe_comparable, GoType, Parts};
use crate::iface::{GoHash, Iface, Method, Type as Desc, Val};
use crate::mem::{Keep, Zero};
use crate::string::GoString;

// ---- Kind: reflect's numbering.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
#[repr(transparent)]
pub struct Kind(pub u8);

impl Zero for Kind {
    fn zero() -> Self {
        Kind(0)
    }
}
impl GoHash for Kind {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_u8(self.0)
    }
}
impl GoType for Kind {
    fn go_type() -> &'static Desc {
        describe_comparable::<Self>("abi.Kind", "internal/abi", crate::iface::Kind::Uint8, 1, || vec![], Parts::None)
    }
}

pub const Invalid: Kind = Kind(0);
pub const Bool: Kind = Kind(1);
pub const Int: Kind = Kind(2);
pub const Uint: Kind = Kind(7);
pub const Uintptr: Kind = Kind(12);
pub const Float64: Kind = Kind(14);
pub const Array: Kind = Kind(17);
pub const Chan_: Kind = Kind(18);
pub const Func_: Kind = Kind(19);
pub const Interface: Kind = Kind(20);
pub const Map_: Kind = Kind(21);
pub const Ptr_: Kind = Kind(22);
pub const Pointer: Kind = Kind(22);
pub const Slice_: Kind = Kind(23);
pub const String_: Kind = Kind(24);
pub const Struct: Kind = Kind(25);
pub const UnsafePointer: Kind = Kind(26);

fn kind(t: &'static Desc) -> Kind {
    Kind(t.kind as u8)
}

fn panic_str(msg: String) -> ! {
    crate::panic::go_panic(Iface::new(GoString::from_vec(msg.into_bytes())))
}

// ---- Type: an interface value whose dynamic type is *rtype.

/// What a reflectlite.Type holds: one descriptor.
#[derive(Clone)]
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
        match (self.t, o.t) {
            (Some(a), Some(b)) => crate::iface::same(a, b),
            (None, None) => true,
            _ => false,
        }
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
        Some(r) => r.t.expect("reflectlite: nil type"),
        None => crate::panic::nil_deref(),
    }
}

fn to_type(t: Option<&'static Desc>) -> Type {
    match t {
        None => Type::zero(),
        Some(t) => Type(Iface::new(rtype { t: Some(t) })),
    }
}

/// The operations of reflectlite.Type on an interface value of it.
pub trait TypeMethods {
    fn Name(&self) -> GoString;
    fn PkgPath(&self) -> GoString;
    fn Size(&self) -> usize;
    fn Kind(&self) -> Kind;
    fn Implements(&self, u: Type) -> bool;
    fn AssignableTo(&self, u: Type) -> bool;
    fn Comparable(&self) -> bool;
    fn String_(&self) -> GoString;
    fn Elem(&self) -> Type;
}


impl TypeMethods for Iface {
    fn Name(&self) -> GoString {
        GoString::lit(name(type_of(self)))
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
    fn Kind(&self) -> Kind {
        kind(type_of(self))
    }
    fn Implements(&self, u: Type) -> bool {
        implements(type_of(self), type_of(&u))
    }
    fn AssignableTo(&self, u: Type) -> bool {
        assignable_to(type_of(self), type_of(&u))
    }
    fn Comparable(&self) -> bool {
        type_of(self).eq.is_some()
    }
    fn String_(&self) -> GoString {
        GoString::lit(type_of(self).name)
    }
    fn Elem(&self) -> Type {
        to_type(Some(elem(type_of(self))))
    }
}

/// Go's Type.Name(): "" for a type literal.
pub(crate) fn name(t: &'static Desc) -> &'static str {
    t.named
}

pub(crate) fn elem(t: &'static Desc) -> &'static Desc {
    use crate::iface::Kind as K;
    match t.kind {
        K::Array | K::Chan | K::Map | K::Pointer | K::Slice => (t.elem.expect("descriptor without element"))(),
        _ => panic_str(format!("reflect: Elem of invalid type {}", t.name)),
    }
}

pub(crate) fn implements(t: &'static Desc, u: &'static Desc) -> bool {
    if u.kind != crate::iface::Kind::Interface {
        panic_str("reflect: non-interface type passed to Type.Implements".to_string());
    }
    if t.kind == crate::iface::Kind::Interface {
        return u.imethods.iter().all(|m| t.imethods.contains(m));
    }
    t.implements(u.imethods)
}

/// Go's assignability, as far as a descriptor tells it.
pub(crate) fn assignable_to(t: &'static Desc, u: &'static Desc) -> bool {
    if crate::iface::same(t, u) {
        return true;
    }
    if u.kind == crate::iface::Kind::Interface {
        return implements(t, u);
    }
    false
}

// ---- Value.

#[derive(Clone)]
pub struct Value {
    pub t: Option<&'static Desc>,
    /// The value's address, and the object that keeps it alive.
    pub p: *mut u8,
    pub keep: Option<Keep>,
    pub settable: bool,
}

unsafe impl Send for Value {}
unsafe impl Sync for Value {}

impl Zero for Value {
    fn zero() -> Self {
        Value { t: None, p: std::ptr::null_mut(), keep: None, settable: false }
    }
}
impl GoType for Value {
    fn go_type() -> &'static Desc {
        describe::<Self>("reflectlite.Value", "internal/reflectlite", crate::iface::Kind::Struct, 24, || vec![], Parts::None)
    }
}

/// The value an interface holds, readable but not settable.
pub fn ValueOf(i: Iface) -> Value {
    match (&i.t, &i.v) {
        (Some(t), Some(v)) => Value { t: Some(*t), p: std::sync::Arc::as_ptr(v) as *const u8 as *mut u8, keep: Some(v.clone()), settable: false },
        _ => Value::zero(),
    }
}

pub fn TypeOf(i: Iface) -> Type {
    to_type(i.t)
}

fn must(v: &Value) -> &'static Desc {
    match v.t {
        Some(t) => t,
        None => panic_str("reflect: call of reflectlite.Value method on zero Value".to_string()),
    }
}

impl Value {
    pub fn IsValid(self) -> bool {
        self.t.is_some()
    }

    pub fn Kind(self) -> Kind {
        self.t.map(kind).unwrap_or(Invalid)
    }

    pub fn Type(self) -> Type {
        to_type(Some(must(&self)))
    }

    /// Whether a pointer, map, channel, function, interface or slice is
    /// nil: the first word of each is null when it is.
    pub fn IsNil(self) -> bool {
        use crate::iface::Kind as K;
        let t = must(&self);
        match t.kind {
            K::Pointer | K::UnsafePointer | K::Map | K::Chan | K::Func | K::Interface | K::Slice => unsafe { *(self.p as *const usize) == 0 },
            _ => panic_str(format!("reflect: call of reflect.Value.IsNil on {} Value", kind_name(t))),
        }
    }

    /// The value a pointer points to, settable; the value an interface
    /// holds.
    pub fn Elem(self) -> Value {
        use crate::iface::Kind as K;
        let t = must(&self);
        match t.kind {
            K::Pointer => {
                let up = unsafe { (*(self.p as *const crate::mem::UPtr)).clone() };
                if up.p.is_null() {
                    return Value::zero();
                }
                Value { t: Some(elem(t)), p: up.p, keep: up.keep, settable: true }
            }
            K::Interface => ValueOf(unsafe { (*(self.p as *const Iface)).clone() }),
            _ => panic_str(format!("reflect: call of reflect.Value.Elem on {} Value", kind_name(t))),
        }
    }

    pub fn CanSet(self) -> bool {
        self.settable
    }

    /// Stores x, as Go's assignment does: into an interface, x boxed.
    pub fn Set(self, x: Value) {
        let t = must(&self);
        if !self.settable {
            panic_str("reflect: reflect.Value.Set using unaddressable value".to_string());
        }
        let xt = must(&x);
        if t.kind == crate::iface::Kind::Interface {
            let boxed = Iface::with_type_arc(xt, unsafe { (xt.boxv)(x.p) });
            unsafe { *(self.p as *mut Iface) = boxed };
            return;
        }
        if !crate::iface::same(t, xt) {
            panic_str(format!("reflect.Set: value of type {} is not assignable to type {}", xt.name, t.name));
        }
        unsafe { (t.copy)(self.p, x.p) }
    }

    pub fn Len(self) -> isize {
        use crate::iface::Kind as K;
        let t = must(&self);
        match t.kind {
            K::Slice => unsafe { *(self.p as *const usize).add(1) as isize },
            K::String => unsafe { (*(self.p as *const GoString)).len() },
            K::Array => t.len as isize,
            _ => panic_str(format!("reflect: call of reflect.Value.Len on {} Value", kind_name(t))),
        }
    }

    /// The value as an interface again.
    pub fn Interface(self) -> Iface {
        let t = must(&self);
        if t.kind == crate::iface::Kind::Interface {
            return unsafe { (*(self.p as *const Iface)).clone() };
        }
        Iface::with_type_arc(t, unsafe { (t.boxv)(self.p) })
    }
}

fn kind_name(t: &'static Desc) -> &'static str {
    use crate::iface::Kind as K;
    match t.kind {
        K::Bool => "bool",
        K::Int => "int",
        K::String => "string",
        K::Struct => "struct",
        K::Slice => "slice",
        K::Array => "array",
        K::Map => "map",
        K::Pointer => "ptr",
        K::Interface => "interface",
        K::Func => "func",
        K::Chan => "chan",
        _ => t.name,
    }
}

/// internal/reflectlite.Type: an interface value whose dynamic type is
/// *rtype.
#[repr(transparent)]
pub struct Type(pub Iface);
crate::go_interface!(Type);

impl GoType for Type {
    fn go_type() -> &'static Desc {
        crate::go::describe_interface::<Self>(
            "reflectlite.Type",
            "internal/reflectlite",
            &[
                "AssignableTo(internal/reflectlite.Type) bool",
                "Comparable() bool",
                "Elem() internal/reflectlite.Type",
                "Implements(internal/reflectlite.Type) bool",
                "Kind() internal/abi.Kind",
                "Name() string",
                "PkgPath() string",
                "Size() uintptr",
                "String() string",
                "internal/reflectlite.common() *internal/abi.Type",
                "internal/reflectlite.uncommon() *internal/abi.UncommonType",
            ],
            Vec::new,
        )
    }
}

impl Type {
    pub fn Name(this: &Iface) -> GoString {
        TypeMethods::Name(this)
    }
    pub fn PkgPath(this: &Iface) -> GoString {
        TypeMethods::PkgPath(this)
    }
    pub fn Size(this: &Iface) -> usize {
        TypeMethods::Size(this)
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
    pub fn Comparable(this: &Iface) -> bool {
        TypeMethods::Comparable(this)
    }
    pub fn String_(this: &Iface) -> GoString {
        TypeMethods::String_(this)
    }
    pub fn Elem(this: &Iface) -> Type {
        TypeMethods::Elem(this)
    }
}

// rtype as an interface value: its descriptor, with the methods of
// reflectlite.Type for interfaces to call.
macro_rules! rtype_methods {
    ($($go:literal => $m:ident: fn(&Val $(, $a:ty)*) -> $r:ty),*) => {
        vec![$(Method::new($go, {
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
        describe_comparable::<Self>(
            "*reflectlite.rtype",
            "internal/reflectlite",
            crate::iface::Kind::Pointer,
            8,
            || {
                fn unexported(_r: &Val) {
                    panic_str("go2rust: reflectlite.Type's unexported methods are not supported".to_string())
                }
                let mut ms = rtype_methods!(
                    "AssignableTo(internal/reflectlite.Type) bool" => AssignableTo: fn(&Val, Type) -> bool,
                    "Comparable() bool" => Comparable: fn(&Val) -> bool,
                    "Elem() internal/reflectlite.Type" => Elem: fn(&Val) -> Type,
                    "Implements(internal/reflectlite.Type) bool" => Implements: fn(&Val, Type) -> bool,
                    "Kind() internal/abi.Kind" => Kind: fn(&Val) -> Kind,
                    "Name() string" => Name: fn(&Val) -> GoString,
                    "PkgPath() string" => PkgPath: fn(&Val) -> GoString,
                    "Size() uintptr" => Size: fn(&Val) -> usize,
                    "String() string" => String_: fn(&Val) -> GoString
                );
                ms.push(Method::new("internal/reflectlite.common() *internal/abi.Type", unexported as fn(&Val)));
                ms.push(Method::new("internal/reflectlite.uncommon() *internal/abi.UncommonType", unexported as fn(&Val)));
                ms
            },
            Parts::None,
        )
    }
}

/// A function that swaps the elements i and j of a slice, for
/// sort.Slice.
pub fn Swapper(slice: Iface) -> crate::func::Func<dyn Fn(isize, isize) + Send + Sync> {
    super::reflect::Swapper(slice)
}
