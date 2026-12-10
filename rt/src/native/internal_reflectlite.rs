//! internal/reflectlite: the part of reflect that errors and sort use,
//! over the same descriptors as reflect.

use std::sync::OnceLock;

use super::reflect as r;
use crate::iface::{GoHash, Iface, Type};
use crate::mem::{UPtr, Zero};
use crate::string::GoString;

/// reflectlite's Type implementation: a descriptor, compared by identity.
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
        r::same_opt(self.t, o.t)
    }
}
impl GoHash for rtype {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write(self.t.map(|t| t.name).unwrap_or("").as_bytes())
    }
}

fn to_type(t: Option<&'static Type>) -> Iface {
    static D: OnceLock<&'static Type> = OnceLock::new();
    match t {
        None => Zero::zero(),
        Some(t) => Iface::with_type(D.get_or_init(|| r::desc("reflectlite.rtype")), rtype { t: Some(t) }),
    }
}

pub fn TypeOf(i: Iface) -> Iface {
    to_type(i.t)
}

macro_rules! methods {
    ($(pub fn $name:ident($($a:ident: $t:ty),*) -> $ret:ty = $body:expr;)*) => {
        $(pub fn $name(x: rtype, $($a: $t),*) -> $ret {
            #[allow(unused_variables)]
            let t: &'static Type = x.t.expect("reflectlite: method on nil type");
            $body(t)
        })*
    };
}

methods! {
    pub fn rtype_String() -> GoString = |t: &'static Type| GoString::lit(t.name);
    pub fn rtype_Name() -> GoString = r::name;
    pub fn rtype_PkgPath() -> GoString = r::pkg_path;
    pub fn rtype_Kind() -> u8 = |t: &'static Type| t.kind as u8;
    pub fn rtype_Size() -> u64 = |t: &'static Type| t.size as u64;
    pub fn rtype_Align() -> i64 = r::align;
    pub fn rtype_FieldAlign() -> i64 = r::align;
    pub fn rtype_Elem() -> Iface = |t| to_type(Some(r::elem(t)));
    pub fn rtype_Key() -> Iface = |t| to_type(Some(r::key(t)));
    pub fn rtype_Len() -> i64 = r::len;
    pub fn rtype_NumField() -> i64 = r::num_field;
    pub fn rtype_NumIn() -> i64 = r::num_in;
    pub fn rtype_NumOut() -> i64 = r::num_out;
    pub fn rtype_In(i: i64) -> Iface = |t| to_type(Some(r::in_(t, i)));
    pub fn rtype_Out(i: i64) -> Iface = |t| to_type(Some(r::out(t, i)));
    pub fn rtype_ChanDir() -> i64 = r::chan_dir;
    pub fn rtype_NumMethod() -> i64 = r::num_method;
    pub fn rtype_Comparable() -> bool = |t: &'static Type| t.eq.is_some();
    pub fn rtype_HasName() -> bool = |t: &'static Type| !t.named.is_empty();
    pub fn rtype_Implements(u: Iface) -> bool = |t| r::implements(t, r::type_of_type(&u));
    pub fn rtype_AssignableTo(u: Iface) -> bool = |t| r::assignable_to(t, r::type_of_type(&u));
}

/// reflectlite.Value, laid out like reflect.Value.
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
        r::same_opt(self.t, o.t) && self.p == o.p && self.flag == o.flag
    }
}

#[derive(Clone, PartialEq)]
#[repr(C)]
pub struct ValueError {
    pub Method: GoString,
    pub Kind: u8,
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
