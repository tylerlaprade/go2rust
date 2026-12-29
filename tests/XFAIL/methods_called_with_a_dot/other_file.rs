use go2rust_stdlib_stubs::*;

use crate::{
    GoFuncValue,
    GoMutex,
    GoNilAny,
    WaitGroup,
    format_any,
    format_map,
    format_map_nil,
    format_slice,
    format_slice_values,
    format_slice_wrapped,
    go_any_clone,
    go_any_try_clone,
    go_recover,
    go_restore_panic_hook,
    go_resume_unrecovered_panic,
    go_runtime_error_text,
    go_silence_panic_hook,
    go_store_panic_payload,
    go_take_panic_payload,
};

use crate::{r#box};

use std::any::Any;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
#[derive(Debug)]
pub struct boxMethodsInMain(pub Arc<GoCell<Option<i64>>>);

impl Clone for boxMethodsInMain {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        boxMethodsInMain(Arc::new(GoCell::new(__value)))
    }
}

impl Default for boxMethodsInMain {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for boxMethodsInMain {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for boxMethodsInMain {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for boxMethodsInMain {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for boxMethodsInMain {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for boxMethodsInMain {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<boxMethodsInMain> for i64 {
    fn eq(&self, other: &boxMethodsInMain) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<boxMethodsInMain> for i64 {
    fn partial_cmp(&self, other: &boxMethodsInMain) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn add(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn add(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn add(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn sub(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn sub(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn sub(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn mul(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn mul(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn mul(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn div(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn div(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn div(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn neg(self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn rem(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn rem(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn rem(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn bitand(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn bitand(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn bitand(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn bitor(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn bitor(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn bitor(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn bitxor(self, other: Self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn bitxor(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<boxMethodsInMain> for i64 {
    type Output = boxMethodsInMain;
    fn bitxor(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn not(self) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: i32) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: i8) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: i16) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: u32) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: u8) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: u16) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: u64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shl(self, other: usize) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: boxMethodsInMain) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: i32) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: i8) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: i16) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: i64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: u32) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: u8) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: u16) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: u64) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for boxMethodsInMain {
    type Output = boxMethodsInMain;
    fn shr(self, other: usize) -> boxMethodsInMain {
        boxMethodsInMain(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for boxMethodsInMain {}

impl Ord for boxMethodsInMain {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone, Default)]
pub struct boxMethodsInOtherFile {
}

impl boxMethodsInOtherFile {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for boxMethodsInOtherFile {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
impl PartialEq for boxMethodsInOtherFile {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}


impl r#box {
    pub fn elsewhere(&self) -> i64 {
        self.load()
    }

    pub fn load2(&self) -> i64 {
        let mut n = Arc::new(GoCell::new(Some(boxMethodsInMain(Arc::new(GoCell::new(Some({ let __selector_holder = self.value.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned } as i64)))))));
        { let __recv = n.clone(); let __recv_ptr: *mut boxMethodsInMain = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut boxMethodsInMain }; let __result = unsafe { &mut *__recv_ptr }.add(Arc::new(GoCell::new(Some(1)))); __result };
        return (*Arc::new(GoCell::new(Some({ let __named_value = (*{ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap());
    }
}

impl boxMethodsInMain {
    pub fn add(&mut self, m: Arc<GoCell<Option<i64>>>) {
        { let __rhs = (*(boxMethodsInMain(Arc::new(GoCell::new(Some(({ let __v = (*m.lock().unwrap().as_ref().unwrap()); __v }) as i64))))).0.lock().unwrap().as_ref().unwrap()).clone(); let mut guard = self.0.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() + __rhs); };
    }
}

pub fn other(b: Arc<GoCell<Option<r#box>>>) -> i64 {
    return { let __tmp_x = { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.elsewhere(); __result }; let __tmp_y = { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load2(); __result }; __tmp_x + __tmp_y };
}

impl GoValueClone for boxMethodsInOtherFile {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
