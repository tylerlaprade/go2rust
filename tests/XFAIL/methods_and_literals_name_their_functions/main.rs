#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
use go2rust_stdlib_stubs::*;
mod embedded;
mod literals;
use embedded::*;
use literals::*;

use std::fmt::{Formatter};
use std::thread;

pub trait getter: std::fmt::Display + Any {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn getter + Send + Sync> {
    fn clone(&self) -> Self {
        getter::__go_clone_box_getter(self.as_ref())
    }
}

#[derive(Clone)]
pub struct getterAsAnonymousInterface1(pub Box<dyn getter + Send + Sync>);

impl std::fmt::Display for getterAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for getterAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn getter + Send + Sync>>()) {
            return (*self.0).__go_eq_getter(__other.as_ref());
        }
        if AnonymousInterface1::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone)]
pub struct getterAsreader(pub Box<dyn getter + Send + Sync>);

impl std::fmt::Display for getterAsreader {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl reader for getterAsreader {
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn getter + Send + Sync>>()) {
            return (*self.0).__go_eq_getter(__other.as_ref());
        }
        if reader::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to reader from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_reader(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

pub trait getterOf__string: std::fmt::Display + Any {
    fn __go_clone_box_getter_of__string(&self) -> Box<dyn getterOf__string + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_getter_of__string(&self, other: &(dyn getterOf__string + Send + Sync)) -> bool;
    fn take(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn getterOf__string + Send + Sync> {
    fn clone(&self) -> Self {
        getterOf__string::__go_clone_box_getter_of__string(self.as_ref())
    }
}

#[derive(Debug)]
pub struct num(pub Arc<GoCell<Option<i64>>>);

impl Clone for num {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        num(Arc::new(GoCell::new(__value)))
    }
}

impl Default for num {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for num {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for num {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for num {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for num {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for num {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<num> for i64 {
    fn eq(&self, other: &num) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<num> for i64 {
    fn partial_cmp(&self, other: &num) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for num {
    type Output = num;
    fn add(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for num {
    type Output = num;
    fn add(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<num> for i64 {
    type Output = num;
    fn add(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for num {
    type Output = num;
    fn sub(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for num {
    type Output = num;
    fn sub(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<num> for i64 {
    type Output = num;
    fn sub(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for num {
    type Output = num;
    fn mul(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for num {
    type Output = num;
    fn mul(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<num> for i64 {
    type Output = num;
    fn mul(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for num {
    type Output = num;
    fn div(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for num {
    type Output = num;
    fn div(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<num> for i64 {
    type Output = num;
    fn div(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for num {
    type Output = num;
    fn neg(self) -> num {
        num(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for num {
    type Output = num;
    fn rem(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for num {
    type Output = num;
    fn rem(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<num> for i64 {
    type Output = num;
    fn rem(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for num {
    type Output = num;
    fn bitand(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for num {
    type Output = num;
    fn bitand(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<num> for i64 {
    type Output = num;
    fn bitand(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for num {
    type Output = num;
    fn bitor(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for num {
    type Output = num;
    fn bitor(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<num> for i64 {
    type Output = num;
    fn bitor(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for num {
    type Output = num;
    fn bitxor(self, other: Self) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for num {
    type Output = num;
    fn bitxor(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<num> for i64 {
    type Output = num;
    fn bitxor(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for num {
    type Output = num;
    fn not(self) -> num {
        num(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for num {
    type Output = num;
    fn shl(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for num {
    type Output = num;
    fn shl(self, other: i32) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for num {
    type Output = num;
    fn shl(self, other: i8) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for num {
    type Output = num;
    fn shl(self, other: i16) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for num {
    type Output = num;
    fn shl(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for num {
    type Output = num;
    fn shl(self, other: u32) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for num {
    type Output = num;
    fn shl(self, other: u8) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for num {
    type Output = num;
    fn shl(self, other: u16) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for num {
    type Output = num;
    fn shl(self, other: u64) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for num {
    type Output = num;
    fn shl(self, other: usize) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for num {
    type Output = num;
    fn shr(self, other: num) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for num {
    type Output = num;
    fn shr(self, other: i32) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for num {
    type Output = num;
    fn shr(self, other: i8) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for num {
    type Output = num;
    fn shr(self, other: i16) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for num {
    type Output = num;
    fn shr(self, other: i64) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for num {
    type Output = num;
    fn shr(self, other: u32) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for num {
    type Output = num;
    fn shr(self, other: u8) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for num {
    type Output = num;
    fn shr(self, other: u16) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for num {
    type Output = num;
    fn shr(self, other: u64) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for num {
    type Output = num;
    fn shr(self, other: usize) -> num {
        num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for num {}

impl Ord for num {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct pair__int {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}

impl pair__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for pair__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for pair__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__int {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct pair__string {
    pub a: Arc<GoCell<Option<String>>>,
    pub b: Arc<GoCell<Option<String>>>,
}

impl pair__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for pair__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for pair__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__string {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct wrap {
    pub pair__int: Arc<GoCell<Option<pair__int>>>,
}

impl wrap {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.pair__int.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            pair__int: __go_clone_0_0,
        }
    }
}


impl Default for wrap {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(pair__int::default())));
        Self {
            pair__int: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for wrap {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.pair__int.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone)]
pub struct r#box {
    pub base: Arc<GoCell<Option<example_q::r#mod::Base>>>,
}

impl r#box {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.base.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            base: __go_clone_0_0,
        }
    }
}


impl Default for r#box {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            base: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for r#box {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.base.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct list_(pub Arc<GoCell<Option<Vec<i64>>>>);

impl Display for list_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Clone, Default)]
pub struct T1 {
    pub f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>,
}

impl T1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.f.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            f: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for T1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) static global: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    self::__go_zero_globals();
    self::__go_init_order_1();
}


pub(crate) fn __go_zero_globals() {
}


pub(crate) fn __go_init_order_1() {
    *global.lock().unwrap() = Some({ let mut __recv = num(Arc::new(GoCell::new(Some(3 as i64)))); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> });
}


impl num {
    pub fn get(&self) -> i64 {
        (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())
    }
}

impl AnonymousInterface1 for num {
    fn get(&self) -> i64 {
        num::get(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<num>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct numPtr(pub Arc<GoCell<Option<num>>>);

impl std::fmt::Display for numPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for numPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const num = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const num };
        let __recv = unsafe { &*__recv_ptr };
        num::get(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<numPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl getter for num {
    fn get(&self) -> i64 {
        num::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<num>() {
            self == __other
        } else {
            false
        }
    }
}

impl getter for numPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const num = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const num };
        let __recv = unsafe { &*__recv_ptr };
        num::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<numPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl reader for num {
    fn get(&self) -> i64 {
        num::get(self)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<num>() {
            self == __other
        } else {
            false
        }
    }
}

impl reader for numPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const num = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const num };
        let __recv = unsafe { &*__recv_ptr };
        num::get(__recv)
    }
    fn __go_clone_box_reader(&self) -> Box<dyn reader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn reader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_reader(&self, other: &(dyn reader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<numPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl pair__int {
    pub fn left(&self) -> i64 {
        return (*self.a.lock().unwrap().as_ref().unwrap());
    }

    pub fn set(&mut self, v: Arc<GoCell<Option<i64>>>) {
        { let new_val = v.lock().unwrap().as_ref().unwrap().clone(); *self.a.lock().unwrap() = Some(new_val); };
    }

    pub fn take(&self, v: Arc<GoCell<Option<i64>>>) -> i64 {
        return { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }

    pub fn names(&self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            name(Arc::new(GoCell::new(Some("method p.left".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = self.clone(); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.left() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>))));
            let mut p_closure_clone = (*self).clone(); name(Arc::new(GoCell::new(Some("method literal".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut p_closure_clone = p_closure_clone.clone();
        return (*p_closure_clone.a.lock().unwrap().as_ref().unwrap());
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
            name(Arc::new(GoCell::new(Some("method pair[T].left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<pair__int>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).left(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<pair__int>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
            let mut p_closure_clone = (*self).clone(); name(Arc::new(GoCell::new(Some("method literal two".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut p_closure_clone = p_closure_clone.clone();
        return (*p_closure_clone.b.lock().unwrap().as_ref().unwrap());
    }) as Arc<dyn Fn() -> i64 + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
            let mut p_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        p_defer_captured.left();
    }));
            name(Arc::new(GoCell::new(Some("method after calls".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));

            // Execute deferred functions
            while let Some(f) = __defer_stack.pop() {
                f();
            }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }
}

impl pair__string {
    pub fn left(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.a.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }

    pub fn set(&mut self, v: Arc<GoCell<Option<String>>>) {
        { let new_val = v.lock().unwrap().as_ref().unwrap().clone(); *self.a.lock().unwrap() = Some(new_val); };
    }

    pub fn take(&self, v: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        return { let __owned = v.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    }

    pub fn names(&self) {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            name(Arc::new(GoCell::new(Some("method p.left".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = self.clone(); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.left() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>))));
            let mut p_closure_clone = (*self).clone(); name(Arc::new(GoCell::new(Some("method literal".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        let mut p_closure_clone = p_closure_clone.clone();
        return Arc::new(GoCell::new(Some({ let __selector_holder = p_closure_clone.a.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
            name(Arc::new(GoCell::new(Some("method pair[T].left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<pair__string>>>| -> Arc<GoCell<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).left(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<pair__string>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
            let mut p_closure_clone = (*self).clone(); name(Arc::new(GoCell::new(Some("method literal two".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        let mut p_closure_clone = p_closure_clone.clone();
        return Arc::new(GoCell::new(Some({ let __selector_holder = p_closure_clone.b.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
            let mut p_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        p_defer_captured.left();
    }));
            name(Arc::new(GoCell::new(Some("method after calls".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));

            // Execute deferred functions
            while let Some(f) = __defer_stack.pop() {
                f();
            }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }
}

impl getterOf__string for pair__string {
    fn take(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        pair__string::take(self, __arg0)
    }
    fn __go_clone_box_getter_of__string(&self) -> Box<dyn getterOf__string + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getterOf__string + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter_of__string(&self, other: &(dyn getterOf__string + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<pair__string>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct pair__stringPtr(pub Arc<GoCell<Option<pair__string>>>);

impl std::fmt::Display for pair__stringPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl getterOf__string for pair__stringPtr {
    fn take(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const pair__string = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__string };
        let __recv = unsafe { &*__recv_ptr };
        pair__string::take(__recv, __arg0)
    }
    fn __go_clone_box_getter_of__string(&self) -> Box<dyn getterOf__string + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getterOf__string + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter_of__string(&self, other: &(dyn getterOf__string + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<pair__stringPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl list_ {
    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
}

impl T1 {
    pub fn run(&self) {
        { let __f_holder = self.f.clone(); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }
}

impl r#box {
    pub fn change(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.base.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.change(_arg0)
    }

    pub fn shown(&self) -> i64 {
        let embedded = self.base.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.shown()
    }
}

impl wrap {
    pub fn left(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.pair__int.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.left()
    }

    pub fn names(&self) {
        // Forward to embedded type's method
        let embedded = self.pair__int.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.names()
    }

    pub fn set(&mut self, v: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.pair__int.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.set(v)
    }

    pub fn take(&self, v: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.pair__int.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.take(v)
    }
}

pub fn name(what: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
    { let __call_arg1 = Arc::new(GoCell::new(Some({
        let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
        __result
    }))); show(
    Arc::new(GoCell::new(Some({ let __arg_holder = what.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
    __call_arg1
) };
}

pub fn show(what: Arc<GoCell<Option<String>>>, pc: Arc<GoCell<Option<usize>>>) {
    let mut r#fn = runtime::func_for_p_c({ let __arg_holder = pc.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
    if { let __nil_result = (*r#fn.lock().unwrap()).is_none(); __nil_result } {
        println!("{} {}", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "none".to_string()));
        return;
    }
    let (mut file, mut line) = { let __recv = r#fn.clone(); let __recv_ptr: *mut runtime_Func = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Func }; let __result = unsafe { &mut *__recv_ptr }.file_line({ let __recv = r#fn.clone(); let __recv_ptr: *mut runtime_Func = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Func }; let __result = unsafe { &mut *__recv_ptr }.entry(); __result }); __result };
    println!("{} {} {} {}", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __recv = r#fn.clone(); let __recv_ptr: *mut runtime_Func = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Func }; let __result = unsafe { &mut *__recv_ptr }.name(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*path_filepath::base(Arc::new(GoCell::new(Some({ let __arg_holder = file.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))).lock().unwrap().as_ref().unwrap())), format!("{}", line));
}

pub fn numbered__num__string(v: Arc<GoCell<Option<num>>>, u: Arc<GoCell<Option<pair__string>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        name(Arc::new(GoCell::new(Some("before".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
        name(Arc::new(GoCell::new(Some("v.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(Arc::new(GoCell::new(Some("T.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<num>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<num>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(Arc::new(GoCell::new(Some("between".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
        name(Arc::new(GoCell::new(Some("u.left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*u.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.left() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(Arc::new(GoCell::new(Some("(&u).set".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let __recv = (u.clone()); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| { let __recv_ptr: *mut pair__string = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut pair__string }; unsafe { &mut *__recv_ptr }.set(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> () + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        let u_defer_captured = u.clone(); let v_defer_captured = v.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        name(Arc::new(GoCell::new(Some("in literal u.left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*u_defer_captured.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.left() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(Arc::new(GoCell::new(Some("in literal".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
        name(Arc::new(GoCell::new(Some("in literal v.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*v_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let _ = { let __recv = u.clone(); let __recv_ptr: *const pair__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__string }; let __result = unsafe { &*__recv_ptr }.left(); __result };
        let _ = { let __recv = u.clone(); let __recv_ptr: *const pair__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__string }; let __result = unsafe { &*__recv_ptr }.left(); __result };
        name(Arc::new(GoCell::new(Some("after a called expression".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));
        let mut g: Arc<GoCell<Option<Box<dyn getterOf__string + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = u.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn getterOf__string + Send + Sync>)));
        name(Arc::new(GoCell::new(Some("g.take".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = ({ let __v = (*g.lock().unwrap().as_ref().unwrap()).clone(); __v }); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.take(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(Arc::new(GoCell::new(Some("getterOf[U].take".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Box<dyn getterOf__string + Send + Sync>>>>, __arg1: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).take(__arg1); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn getterOf__string + Send + Sync>>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        type local = AnonymousStruct3;
        name(Arc::new(GoCell::new(Some("local.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<local>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<local>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(
            Arc::new(GoCell::new(Some("local{}.get".to_string()))),
            Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = local { ..Default::default() }; Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>)))
        );
        type holds = AnonymousStruct4;
        name(Arc::new(GoCell::new(Some("holds.get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<crate::embedded::holds>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<crate::embedded::holds>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(
            Arc::new(GoCell::new(Some("holds{v}.get".to_string()))),
            Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = crate::embedded::holds { getter: Arc::new(GoCell::new(Some(Box::new((*v.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn getter + Send + Sync>))), ..Default::default() }; Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value })))
        );
        name(Arc::new(GoCell::new(Some("pair[int].left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<pair__int>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).left(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<pair__int>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
        name(
            Arc::new(GoCell::new(Some("pair[int]{}.left".to_string()))),
            Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = pair__int { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(0))) }; Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.left() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>)))
        );
        name(Arc::new(GoCell::new(Some("last".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))));

        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ()
        }
    }
}

pub fn chain() -> Arc<GoCell<Option<pair__int>>> {
    Arc::new(GoCell::new(Some(pair__int { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(0))) })))
}

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::example_a_b::__go_init_all();
    ::example_q::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_filepathlite::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::path_filepath::__go_init_all();
    ::sort::__go_init_all();
    ::strings::__go_init_all();
    ::time::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();
    numbered__num__string(
        Arc::new(GoCell::new(Some(num(Arc::new(GoCell::new(Some(1 as i64))))))),
        Arc::new(GoCell::new(Some(pair__string { a: Arc::new(GoCell::new(Some("a".to_string()))), b: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() })))
    );
    {
        let __recv = pair__int { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(0))) };
        let __result = __recv.names();
        __result
    };
    name(Arc::new(GoCell::new(Some("global".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(GoFuncValue::go_func_value(&(*global.lock().unwrap()))))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("chain".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let __recv = chain(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| { let __recv_ptr: *mut pair__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut pair__int }; unsafe { &mut *__recv_ptr }.set(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value })))
    );
    name(Arc::new(GoCell::new(Some("wrap.left".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<wrap>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).left(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<wrap>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("wrap{}.left".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = wrap { pair__int: Arc::new(GoCell::new(Some(Default::default()))) }; Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.left() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>)))
    );
    name(Arc::new(GoCell::new(Some("box.Shown".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).shown(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("box{}.Shown".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = r#box { base: Arc::new(GoCell::new(Some(Default::default()))) }; Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.shown() }) as Arc<dyn Fn() -> i64 + Send + Sync> })))) as Box<dyn Any + Send + Sync>)))
    );
    name(Arc::new(GoCell::new(Some("(*box).Change".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new({
        let __func_value = Arc::new(GoCell::new(Some(Arc::new(move |
            __arg0: Arc<GoCell<Option<r#box>>>,
            __arg1: Arc<GoCell<Option<i64>>>
        | {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *mut r#box = {
                    let mut __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_mut().unwrap() as *mut r#box
                };
                let __result = unsafe { &mut *__recv_ptr }.change(__arg1);
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>)));
        __func_value.clone()
    }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    let (mut a, mut b) = example_q::names();
    let mut a = Arc::new(GoCell::new(GoFuncValue::go_func_value(&a)));
    let mut b = Arc::new(GoCell::new(GoFuncValue::go_func_value(&b)));
    name(Arc::new(GoCell::new(Some("Hidden.hidden".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new({ let __func_value = (*a.lock().unwrap()).clone(); __func_value }))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("Base.hidden".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new({ let __func_value = (*b.lock().unwrap()).clone(); __func_value }))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("b.hidden".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(example_q::of(Arc::new(GoCell::new(Some(example_q::r#mod::Base { ..Default::default() })))).clone()) as Box<dyn Any + Send + Sync>)))
    );
    name(Arc::new(GoCell::new(Some("struct{ q.Base }.Shown".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option</* unknown struct */>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).shown(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option</* unknown struct */>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("struct{ *q.Base }.Change".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option</* unknown struct */>>>, __arg1: Arc<GoCell<Option<i64>>>| { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_mut().unwrap()).change(__arg1); __result } }) as Arc<dyn Fn(Arc<GoCell<Option</* unknown struct */>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("struct{ sort.Interface }.Len".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option</* unknown struct */>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).len(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option</* unknown struct */>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("struct tagged".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option</* unknown struct */>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).shown(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option</* unknown struct */>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("fmt.Stringer.String".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<fmt_Stringer>>>| -> Arc<GoCell<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).string(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<fmt_Stringer>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("time.Second.String".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::SECOND as i64)))); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.string() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>))));
    name(
        Arc::new(GoCell::new(Some("(*strings.Builder).WriteString".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let __recv = Arc::new(GoCell::new(Some(strings::builder::Builder::default()))); Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) { let __recv_ptr: *mut strings::builder::Builder = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut strings::builder::Builder }; unsafe { &mut *__recv_ptr }.write_string(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value })))
    );
    name(Arc::new(GoCell::new(Some("sort.Interface.Len".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Box<dyn sort::r#mod::Interface + Send + Sync>>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).len(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn sort::r#mod::Interface + Send + Sync>>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(Arc::new(GoCell::new(Some("list.Len".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<list_>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).len(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<list_>>>) -> i64 + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("reflect.Type.Name".to_string()))),
        Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some({ let mut __recv = (*Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))).lock().unwrap().as_ref().unwrap()).clone(); Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.name() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>; __arg_value })))
    );
    let mut t = Arc::new(GoCell::new(Some(T1 {
        f: Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", "ran".to_string()));
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        ..Default::default()
    })));
    name(Arc::new(GoCell::new(Some("t.f".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new({ let __func_value = (*(*t.lock().unwrap().as_ref().unwrap()).f.lock().unwrap()).clone(); __func_value }))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    let t_closure_clone = t.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let t_defer_captured = { let __defer_receiver = (*t_closure_clone.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; __defer_stack.push(Box::new(move || {
        { let __recv = t_defer_captured.clone(); let __recv_ptr: *const T1 = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const T1 }; let __result = unsafe { &*__recv_ptr }.run(); __result };
    }));
        std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        ;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        }));
        match __go_panic_result {
            Ok(__go_value) => {
                go_restore_panic_hook(__go_previous_panic_hook);
                __go_value
            }
            Err(__go_panic_payload) => {
                let __go_outer_panic = go_take_panic_payload();
                go_store_panic_payload(__go_panic_payload);
                while let Some(f) = __defer_stack.pop() {
                    if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                        go_store_panic_payload(__go_defer_panic);
                    }
                }
                go_restore_panic_hook(__go_previous_panic_hook);
                go_resume_unrecovered_panic(__go_outer_panic);
                ()
            }
        }
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    for i in 0..((2) as i64) {
        let i_closure_clone = i.clone(); name(
            Arc::new(GoCell::new(Some("in a loop".to_string()))),
            Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", i_closure_clone));
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>)))
        );
    }
    println!("{}", format!("{}", {
        let __tmp_x = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
            __result
        };
        let __tmp_y = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
            __result
        };
        __tmp_x == __tmp_y
    }));
    name(
        Arc::new(GoCell::new(Some("both".to_string()))),
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<num>>>) -> i64 + Send + Sync>>>>| -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value }))) as Box<dyn Any + Send + Sync>)))
    }) as Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<num>>>) -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<num>>>) -> i64 + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let __arg_value = Arc::new(move |__arg0: Arc<GoCell<Option<num>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<num>>>) -> i64 + Send + Sync>; __arg_value })))) }.clone()
    );
    embedded();
    literals();
    { let __range_values = Vec::<reflect_Type>::from([{ let __v = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.box".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Base".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*main.box".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("main.box".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Base".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("dotted.T".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); for t in __range_values.iter() {
        for i in 0..((t.num_method()) as i64) {
        show(
            Arc::new(GoCell::new(Some({
                let mut __s = String::new();
                __s.push_str(&format!("{}", (*t.string().lock().unwrap().as_ref().unwrap())));
                __s.push_str(&format!("{}", " ".to_string()));
                __s.push_str(&format!("{}", (*(*t.method(Arc::new(GoCell::new(Some(i)))).lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()));
                __s
            }))),
            Arc::new(GoCell::new(Some({ let __arg_value = (*(*t.method(Arc::new(GoCell::new(Some(i)))).lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).pointer(); __arg_value })))
        );
    }
    } }
    name(Arc::new(GoCell::new(Some("dotted.Plain".to_string()))), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> { example_a_b::plain() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>))));
    name(Arc::new(GoCell::new(Some("dotted.T.Get".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<example_a_b::r#mod::T>>>| -> Arc<GoCell<Option<String>>> { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).get(); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<example_a_b::r#mod::T>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>; __arg_value }))));
    name(
        Arc::new(GoCell::new(Some("dotted.T{}.Get".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some({ let mut __recv = example_a_b::r#mod::T { ..Default::default() }; Arc::new(move || -> Arc<GoCell<Option<String>>> { let mut __recv = __recv.clone(); __recv.get() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })))) as Box<dyn Any + Send + Sync>)))
    );
    name(
        Arc::new(GoCell::new(Some("dotted.Closure()".to_string()))),
        Arc::new(GoCell::new(Some(Box::new(example_a_b::closure().clone()) as Box<dyn Any + Send + Sync>)))
    );
    println!("{} {} {}", format!("{}", (*example_a_b::plain().lock().unwrap().as_ref().unwrap())), format!("{}", (*{
        let __recv = example_a_b::r#mod::T { ..Default::default() };
        let __result = __recv.get();
        __result
    }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __f_holder = example_a_b::closure(); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }.lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", (*{
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("dotted.T".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pkg_path();
        __result
    }.lock().unwrap().as_ref().unwrap())));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct3 {
    pub num: Arc<GoCell<Option<num>>>,
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.num.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            num: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct3 {
    pub fn get(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.num.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.get()
    }
}


impl Default for AnonymousStruct3 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(num(Arc::new(GoCell::new(Some(0)))))));
        Self {
            num: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.num.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct AnonymousStruct4 {
    pub getter: Arc<GoCell<Option<Box<dyn getter + Send + Sync>>>>,
}
impl AnonymousStruct4 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.getter.clone();
        Self {
            getter: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct4 {
    pub fn get(&self) -> i64 {
        let embedded = self.getter.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.get()
    }
}


impl std::fmt::Display for AnonymousStruct4 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.getter.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl getter for AnonymousStruct4 {
    fn get(&self) -> i64 {
        let embedded = self.getter.clone();
        let guard = embedded.lock().unwrap();
        let embedded_ref = guard.as_ref().unwrap();
        embedded_ref.get()
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<AnonymousStruct4>() {
            false
        } else {
            false
        }
    }
}

pub(crate) fn __go_init_functions() {
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        literals::__go_zero_globals();
        self::__go_zero_globals();
        literals::__go_init_order_0();
        self::__go_init_order_1();
    });
}


impl GoValueClone for pair__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for pair__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for wrap {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for r#box {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for T1 {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
