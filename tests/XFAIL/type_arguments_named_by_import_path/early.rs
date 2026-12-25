use go2rust_stdlib_stubs::*;

use crate::{
    GoAnyKey,
    GoArrayElemMutRef,
    GoArrayElemPtr,
    GoArrayElemRef,
    GoAtomicPointer,
    GoFormatNil,
    GoNilAny,
    GoPtr,
    GoSliceAppendInterfaces,
    GoSliceElemMutRef,
    GoSliceElemPtr,
    GoSliceElemRef,
    __go_type_name,
    format_any,
    go_any_clone,
    go_any_try_clone,
    go_recover,
    go_restore_panic_hook,
    go_resume_unrecovered_panic,
    go_runtime_error_text,
    go_silence_panic_hook,
    go_sprintf,
    go_store_panic_payload,
    go_take_panic_payload,
};

use crate::{chain, r#box, show};

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
#[derive(Debug, Clone)]
pub struct tagged {
    // tags: "k:\"a\\u00e9\" \a\u00a0\x7f\u0301"
    pub a: Arc<GoCell<Option<i64>>>,
}

impl tagged {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for tagged {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for tagged {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for tagged {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for tagged {}

impl PartialOrd for tagged {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for tagged {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


pub(crate) static early: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    self::__go_zero_globals();
    self::__go_init_order_0();
}


pub(crate) fn __go_zero_globals() {
    *early.lock().unwrap() = None;
}


pub(crate) fn __go_init_order_0() {
    *early.lock().unwrap() = { let __rhs_holder = { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        type alias = Arc<GoCell<Option<template_HTML>>>;type local = AnonymousStruct1;type other = AnonymousStruct2;
        Arc::new(GoCell::new(Some(Box::new(r#box::<other<template_HTML>> { ..Default::default() }) as Box<dyn Any + Send + Sync>)))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>))); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }.clone(); let __rhs_guard = __rhs_holder.lock().unwrap(); (*__rhs_guard).clone() };
}


impl r#box {
    pub fn local(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        type local = AnonymousStruct3;
        Arc::new(GoCell::new(Some(Box::new(chain<local>(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<local>>>>::from([]))))).clone()) as Box<dyn Any + Send + Sync>)))
    }
}

pub fn odd() {
    show::<r#box</* unknown struct */>>();
    show::</* unknown struct */>();
    if false {
        
    }
}

#[derive(Clone)]
pub struct AnonymousStruct1 {
    pub a: alias,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct1 {}

impl PartialOrd for AnonymousStruct1 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct1 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(template_HTML(Arc::new(GoCell::new(Some(String::new())))))));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct AnonymousStruct2 {
    pub local: Arc<GoCell<Option<AnonymousStruct1>>>,
}
impl PartialEq for AnonymousStruct2 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.local.lock().unwrap().as_ref().cloned() }; let __right = { other.local.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct2 {}

impl PartialOrd for AnonymousStruct2 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct2 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.local.lock().unwrap().as_ref().cloned() };
            let __right = { other.local.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.local.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            local: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(AnonymousStruct1::default())));
        Self {
            local: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.local.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct AnonymousStruct3 {
    pub t: Arc<GoCell<Option<T>>>,
}
impl PartialEq for AnonymousStruct3 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.t.lock().unwrap().as_ref().cloned() }; let __right = { other.t.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.t);
        Self {
            t: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.t.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct unused(pub Arc<GoCell<Option<i64>>>);

impl Clone for unused {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        unused(Arc::new(GoCell::new(__value)))
    }
}

impl Default for unused {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for unused {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for unused {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for unused {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for unused {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for unused {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<unused> for i64 {
    fn eq(&self, other: &unused) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<unused> for i64 {
    fn partial_cmp(&self, other: &unused) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for unused {
    type Output = unused;
    fn add(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for unused {
    type Output = unused;
    fn add(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<unused> for i64 {
    type Output = unused;
    fn add(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for unused {
    type Output = unused;
    fn sub(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for unused {
    type Output = unused;
    fn sub(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<unused> for i64 {
    type Output = unused;
    fn sub(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for unused {
    type Output = unused;
    fn mul(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for unused {
    type Output = unused;
    fn mul(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<unused> for i64 {
    type Output = unused;
    fn mul(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for unused {
    type Output = unused;
    fn div(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for unused {
    type Output = unused;
    fn div(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<unused> for i64 {
    type Output = unused;
    fn div(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for unused {
    type Output = unused;
    fn neg(self) -> unused {
        unused(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for unused {
    type Output = unused;
    fn rem(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for unused {
    type Output = unused;
    fn rem(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<unused> for i64 {
    type Output = unused;
    fn rem(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for unused {
    type Output = unused;
    fn bitand(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for unused {
    type Output = unused;
    fn bitand(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<unused> for i64 {
    type Output = unused;
    fn bitand(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for unused {
    type Output = unused;
    fn bitor(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for unused {
    type Output = unused;
    fn bitor(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<unused> for i64 {
    type Output = unused;
    fn bitor(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for unused {
    type Output = unused;
    fn bitxor(self, other: Self) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for unused {
    type Output = unused;
    fn bitxor(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<unused> for i64 {
    type Output = unused;
    fn bitxor(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for unused {
    type Output = unused;
    fn not(self) -> unused {
        unused(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for unused {
    type Output = unused;
    fn shl(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for unused {
    type Output = unused;
    fn shl(self, other: i32) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for unused {
    type Output = unused;
    fn shl(self, other: i8) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for unused {
    type Output = unused;
    fn shl(self, other: i16) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for unused {
    type Output = unused;
    fn shl(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for unused {
    type Output = unused;
    fn shl(self, other: u32) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for unused {
    type Output = unused;
    fn shl(self, other: u8) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for unused {
    type Output = unused;
    fn shl(self, other: u16) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for unused {
    type Output = unused;
    fn shl(self, other: u64) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for unused {
    type Output = unused;
    fn shl(self, other: usize) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for unused {
    type Output = unused;
    fn shr(self, other: unused) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for unused {
    type Output = unused;
    fn shr(self, other: i32) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for unused {
    type Output = unused;
    fn shr(self, other: i8) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for unused {
    type Output = unused;
    fn shr(self, other: i16) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for unused {
    type Output = unused;
    fn shr(self, other: i64) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for unused {
    type Output = unused;
    fn shr(self, other: u32) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for unused {
    type Output = unused;
    fn shr(self, other: u8) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for unused {
    type Output = unused;
    fn shr(self, other: u16) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for unused {
    type Output = unused;
    fn shr(self, other: u64) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for unused {
    type Output = unused;
    fn shr(self, other: usize) -> unused {
        unused(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for unused {}

impl Ord for unused {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub(crate) fn __go_init_functions() {
}


pub(crate) fn __go_init_all_early() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}


impl GoValueClone for tagged {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl GoTypeParamFieldClone for tagged {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for unused {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for unused {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}