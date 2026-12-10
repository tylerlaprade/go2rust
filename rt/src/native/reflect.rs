//! reflect, over the runtime's type descriptors.
//!
//! A reflect.Type is a *rtype, which points at a descriptor; there is one
//! *rtype per descriptor, so == on reflect.Type values works as in Go. A
//! reflect.Value is a descriptor, the address of a value of that type in
//! Go memory, and flags.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::iface::{GoHash, Iface, Kind, Type};
use crate::mem::{Ptr, UPtr, Zero};
use crate::slice::Slice;
use crate::string::GoString;

// ---- Types.

/// What a reflect.Type points to.
#[derive(Clone)]
#[repr(C)]
pub struct rtype {
    pub t: Option<&'static Type>,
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

pub(crate) fn same_opt(a: Option<&'static Type>, b: Option<&'static Type>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => crate::iface::same(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// The one *rtype of a descriptor.
pub(crate) fn rtype_ptr(t: &'static Type) -> Ptr<rtype> {
    static ALL: Mutex<Option<HashMap<(&'static str, &'static str), Ptr<rtype>>>> = Mutex::new(None);
    let mut g = ALL.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(Default::default).entry((t.name, t.pkg_path)).or_insert_with(|| Ptr::new(rtype { t: Some(t) })).clone()
}

/// The descriptor of a type the translator was told to emit; its absence
/// is a translator bug.
pub(crate) fn desc(name: &str) -> &'static Type {
    match crate::types::find(name) {
        Some(t) => t,
        None => panic!("go2rust: the program has no descriptor for {name}"),
    }
}

/// toType: a descriptor as a reflect.Type, nil for no type.
pub(crate) fn to_type(t: Option<&'static Type>) -> Iface {
    static D: OnceLock<&'static Type> = OnceLock::new();
    match t {
        None => Zero::zero(),
        Some(t) => Iface::with_type(D.get_or_init(|| desc("*reflect.rtype")), rtype_ptr(t)),
    }
}

/// The descriptor behind a reflect.Type value.
pub(crate) fn type_of_type(t: &Iface) -> &'static Type {
    if t.is_nil() {
        crate::panic::nil_deref()
    }
    if let Some(p) = t.val().downcast_ref::<Ptr<rtype>>() {
        if let Some(d) = p.load().t {
            return d;
        }
    }
    if let Some(r) = t.val().downcast_ref::<super::internal_reflectlite::rtype>() {
        if let Some(d) = r.t {
            return d;
        }
    }
    panic!("go2rust: reflect.Type implemented outside reflect is not supported")
}

fn s(x: &'static str) -> GoString {
    GoString::lit(x)
}

fn panic_str(msg: String) -> ! {
    crate::panic::go_panic(Iface::with_type(&crate::types::STRING, GoString::from_vec(msg.into_bytes())))
}

// ---- Facts about types, shared with internal/reflectlite.

pub(crate) fn name(t: &'static Type) -> GoString {
    s(t.named)
}

pub(crate) fn pkg_path(t: &'static Type) -> GoString {
    if t.named.is_empty() {
        return GoString::lit_bytes(b"");
    }
    s(t.pkg_path)
}

pub(crate) fn elem(t: &'static Type) -> &'static Type {
    match t.kind {
        Kind::Array | Kind::Chan | Kind::Map | Kind::Pointer | Kind::Slice => match t.elem {
            Some(e) => e(),
            None => panic!("go2rust: descriptor of {} has no element type", t.name),
        },
        _ => panic_str(format!("reflect: Elem of invalid type {}", t.name)),
    }
}

pub(crate) fn key(t: &'static Type) -> &'static Type {
    if t.kind != Kind::Map {
        panic_str(format!("reflect: Key of non-map type {}", t.name));
    }
    (t.key.expect("map descriptor without key"))()
}

pub(crate) fn len(t: &'static Type) -> i64 {
    if t.kind != Kind::Array {
        panic_str(format!("reflect: Len of non-array type {}", t.name));
    }
    t.len as i64
}

pub(crate) fn num_field(t: &'static Type) -> i64 {
    if t.kind != Kind::Struct {
        panic_str(format!("reflect: NumField of non-struct type {}", t.name));
    }
    t.fields.len() as i64
}

fn func_check(t: &'static Type, op: &str) {
    if t.kind != Kind::Func {
        panic_str(format!("reflect: {op} of non-func type {}", t.name));
    }
}

pub(crate) fn num_in(t: &'static Type) -> i64 {
    func_check(t, "NumIn");
    t.params.len() as i64
}
pub(crate) fn num_out(t: &'static Type) -> i64 {
    func_check(t, "NumOut");
    t.results.len() as i64
}
pub(crate) fn in_(t: &'static Type, i: i64) -> &'static Type {
    func_check(t, "In");
    t.params[i as usize]
}
pub(crate) fn out(t: &'static Type, i: i64) -> &'static Type {
    func_check(t, "Out");
    t.results[i as usize]
}
pub(crate) fn is_variadic(t: &'static Type) -> bool {
    func_check(t, "IsVariadic");
    t.variadic
}
pub(crate) fn chan_dir(t: &'static Type) -> i64 {
    if t.kind != Kind::Chan {
        panic_str(format!("reflect: ChanDir of non-chan type {}", t.name));
    }
    t.chan_dir as i64
}

/// The number of exported methods, or of methods of an interface.
pub(crate) fn num_method(t: &'static Type) -> i64 {
    if t.kind == Kind::Interface {
        return t.imethods.len() as i64;
    }
    t.mnames.iter().filter(|m| !m.contains('.')).count() as i64
}

pub(crate) fn implements(t: &'static Type, u: &'static Type) -> bool {
    if u.kind != Kind::Interface {
        panic_str("reflect: non-interface type passed to Type.Implements".to_string());
    }
    if t.kind == Kind::Interface {
        return u.imethods.iter().all(|m| t.imethods.contains(m));
    }
    t.implements(u.imethods)
}

/// Go's assignability, for the cases a descriptor can decide.
pub(crate) fn assignable_to(t: &'static Type, u: &'static Type) -> bool {
    if crate::iface::same(t, u) {
        return true;
    }
    if u.kind == Kind::Interface {
        return implements(t, u);
    }
    if t.kind != u.kind || (!t.named.is_empty() && !u.named.is_empty()) {
        return false;
    }
    if t.named.is_empty() && u.named.is_empty() {
        // Unnamed types are identical exactly when they print the same,
        // short of two packages of one name.
        return t.name == u.name;
    }
    panic!("go2rust: reflect assignability between {} and {} needs underlying types, which descriptors do not record yet", t.name, u.name)
}

/// The alignment Go gives a type on amd64.
pub(crate) fn align(t: &'static Type) -> i64 {
    match t.kind {
        Kind::Bool | Kind::Int8 | Kind::Uint8 => 1,
        Kind::Int16 | Kind::Uint16 => 2,
        Kind::Int32 | Kind::Uint32 | Kind::Float32 => 4,
        Kind::Complex64 => 4,
        Kind::Array => t.elem.map(|e| align(e())).unwrap_or(1),
        Kind::Struct => t.fields.iter().map(|f| align((f.typ)())).max().unwrap_or(1),
        _ => 8,
    }
}

// ---- reflect's own entry points.

pub fn TypeOf(i: Iface) -> Iface {
    to_type(i.t)
}

pub fn PtrTo(t: Iface) -> Iface {
    PointerTo(t)
}

/// The pointer type of a type the program uses; a pointer type the
/// program never mentions has no descriptor yet.
pub fn PointerTo(t: Iface) -> Iface {
    let d = type_of_type(&t);
    let n = format!("*{}", d.name);
    match crate::types::find(&n) {
        Some(p) => to_type(Some(p)),
        None => panic!("go2rust: reflect.PointerTo({}) needs a descriptor the program does not have", d.name),
    }
}

macro_rules! rtype_methods {
    ($(pub fn $name:ident($($a:ident: $t:ty),*) -> $r:ty = $body:expr;)*) => {
        $(pub fn $name(p: Ptr<rtype>, $($a: $t),*) -> $r {
            #[allow(unused_variables)]
            let t: &'static Type = p.load().t.expect("reflect: method on nil type");
            $body(t)
        })*
    };
}

rtype_methods! {
    pub fn Prtype_String() -> GoString = |t: &'static Type| s(t.name);
    pub fn Prtype_Name() -> GoString = name;
    pub fn Prtype_PkgPath() -> GoString = pkg_path;
    pub fn Prtype_Kind() -> u64 = |t: &'static Type| t.kind as u64;
    pub fn Prtype_Size() -> u64 = |t: &'static Type| t.size as u64;
    pub fn Prtype_Align() -> i64 = align;
    pub fn Prtype_FieldAlign() -> i64 = align;
    pub fn Prtype_Bits() -> i64 = |t: &'static Type| match t.kind {
        Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64 | Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32
        | Kind::Uint64 | Kind::Uintptr | Kind::Float32 | Kind::Float64 | Kind::Complex64 | Kind::Complex128 => (t.size * 8) as i64,
        _ => panic_str(format!("reflect: Bits of non-arithmetic Type {}", t.name)),
    };
    pub fn Prtype_Elem() -> Iface = |t| to_type(Some(elem(t)));
    pub fn Prtype_Key() -> Iface = |t| to_type(Some(key(t)));
    pub fn Prtype_Len() -> i64 = len;
    pub fn Prtype_NumField() -> i64 = num_field;
    pub fn Prtype_NumIn() -> i64 = num_in;
    pub fn Prtype_NumOut() -> i64 = num_out;
    pub fn Prtype_In(i: i64) -> Iface = |t| to_type(Some(in_(t, i)));
    pub fn Prtype_Out(i: i64) -> Iface = |t| to_type(Some(out(t, i)));
    pub fn Prtype_IsVariadic() -> bool = is_variadic;
    pub fn Prtype_ChanDir() -> i64 = chan_dir;
    pub fn Prtype_NumMethod() -> i64 = num_method;
    pub fn Prtype_Comparable() -> bool = |t: &'static Type| t.eq.is_some();
    pub fn Prtype_Implements(u: Iface) -> bool = |t| implements(t, type_of_type(&u));
    pub fn Prtype_AssignableTo(u: Iface) -> bool = |t| assignable_to(t, type_of_type(&u));
}

// ---- reflect's struct types.

/// reflect.Value: a value of type `t` at address `p`.
#[derive(Clone)]
#[repr(C)]
pub struct Value {
    pub t: Option<&'static Type>,
    pub p: UPtr,
    pub flag: u64,
}
impl Zero for Value {
    fn zero() -> Self {
        Value { t: None, p: Zero::zero(), flag: 0 }
    }
}
impl PartialEq for Value {
    fn eq(&self, o: &Self) -> bool {
        same_opt(self.t, o.t) && self.p == o.p && self.flag == o.flag
    }
}
impl GoHash for Value {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.p.p as usize)
    }
}

#[derive(Clone)]
#[repr(C)]
pub struct MapIter {
    pub m: Value,
    pub keys: Vec<std::sync::Arc<crate::iface::Val>>,
    pub i: i64,
}
impl Zero for MapIter {
    fn zero() -> Self {
        MapIter { m: Zero::zero(), keys: Vec::new(), i: -1 }
    }
}

#[derive(Clone)]
#[repr(C)]
pub struct StructField {
    pub Name: GoString,
    pub PkgPath: GoString,
    pub Type: Iface,
    pub Tag: GoString,
    pub Offset: u64,
    pub Index: Slice<i64>,
    pub Anonymous: bool,
}
impl Zero for StructField {
    fn zero() -> Self {
        StructField { Name: Zero::zero(), PkgPath: Zero::zero(), Type: Zero::zero(), Tag: Zero::zero(), Offset: 0, Index: Zero::zero(), Anonymous: false }
    }
}

#[derive(Clone, PartialEq)]
#[repr(C)]
pub struct Method {
    pub Name: GoString,
    pub PkgPath: GoString,
    pub Type: Iface,
    pub Func: Value,
    pub Index: i64,
}
impl Zero for Method {
    fn zero() -> Self {
        Method { Name: Zero::zero(), PkgPath: Zero::zero(), Type: Zero::zero(), Func: Zero::zero(), Index: 0 }
    }
}

#[derive(Clone, PartialEq)]
#[repr(C)]
pub struct ValueError {
    pub Method: GoString,
    pub Kind: u64,
}
impl Zero for ValueError {
    fn zero() -> Self {
        ValueError { Method: Zero::zero(), Kind: 0 }
    }
}
impl GoHash for ValueError {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        GoHash::go_hash(&self.Method, h);
        GoHash::go_hash(&self.Kind, h);
    }
}
