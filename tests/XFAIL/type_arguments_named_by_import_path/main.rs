#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
use go2rust_stdlib_stubs::*;
mod early;
use early::*;

use std::fmt::{Formatter};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
#[derive(Default)]
pub struct r#box<T: Any + Send + Sync + 'static> {
    pub v: Arc<GoCell<Option<T>>>,
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> r#box<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            v: __go_clone_0_0,
        }
    }
}

impl<T: Any + Send + Sync + 'static> Clone for r#box<T> {
    fn clone(&self) -> Self {
        Self {
            v: self.v.clone(),
        }
    }
}

impl<T: Any + Send + Sync + 'static> std::fmt::Display for r#box<T> where T: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl<T: Any + Send + Sync + 'static> PartialEq for r#box<T> where T: PartialEq + Clone {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl<T: Any + Send + Sync + 'static> Eq for r#box<T> where T: PartialEq + Clone {}

impl<T: Any + Send + Sync + 'static> PartialOrd for r#box<T> where T: Ord + Clone {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl<T: Any + Send + Sync + 'static> Ord for r#box<T> where T: Ord + Clone {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.v.lock().unwrap().as_ref().cloned() };
            let __right = { other.v.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Default)]
pub struct pair<K: Any + GoComparable + Send + Sync + 'static, V: Any + Send + Sync + 'static> {
    pub k: Arc<GoCell<Option<K>>>,
    pub v: Arc<GoCell<Option<V>>>,
}

impl<K: Any + GoComparable + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoTypeParamFieldClone + Send + Sync + 'static> pair<K, V> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <K as GoTypeParamFieldClone>::go_type_param_field_clone(&self.k);
        let __go_clone_1_0 = <V as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            k: __go_clone_0_0,
            v: __go_clone_1_0,
        }
    }
}

impl<K: Any + GoComparable + Send + Sync + 'static, V: Any + Send + Sync + 'static> Clone for pair<K, V> {
    fn clone(&self) -> Self {
        Self {
            k: self.k.clone(),
            v: self.v.clone(),
        }
    }
}

impl<K: Any + GoComparable + Send + Sync + 'static, V: Any + Send + Sync + 'static> std::fmt::Display for pair<K, V> where K: std::fmt::Display, V: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.k.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone, Default)]
pub struct list_(pub Arc<GoCell<Option<Vec<Arc<GoCell<Option<T>>>>>>>);


#[derive(Clone, Default)]
pub struct chain(pub Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<T>>>>>>>);


pub type r#fn<T> = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>> + Send + Sync>>>>;


#[derive(Debug)]
pub struct Num(pub Arc<GoCell<Option<i64>>>);

impl Clone for Num {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Num(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Num {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Num {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Num {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Num {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Num {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Num> for i64 {
    fn eq(&self, other: &Num) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Num> for i64 {
    fn partial_cmp(&self, other: &Num) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Num {
    type Output = Num;
    fn add(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Num {
    type Output = Num;
    fn add(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Num> for i64 {
    type Output = Num;
    fn add(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Num {
    type Output = Num;
    fn sub(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Num {
    type Output = Num;
    fn sub(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Num> for i64 {
    type Output = Num;
    fn sub(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Num {
    type Output = Num;
    fn mul(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Num {
    type Output = Num;
    fn mul(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Num> for i64 {
    type Output = Num;
    fn mul(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Num {
    type Output = Num;
    fn div(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Num {
    type Output = Num;
    fn div(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Num> for i64 {
    type Output = Num;
    fn div(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Num {
    type Output = Num;
    fn neg(self) -> Num {
        Num(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Num {
    type Output = Num;
    fn rem(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Num {
    type Output = Num;
    fn rem(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Num> for i64 {
    type Output = Num;
    fn rem(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Num {
    type Output = Num;
    fn bitand(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Num {
    type Output = Num;
    fn bitand(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Num> for i64 {
    type Output = Num;
    fn bitand(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Num {
    type Output = Num;
    fn bitor(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Num {
    type Output = Num;
    fn bitor(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Num> for i64 {
    type Output = Num;
    fn bitor(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Num {
    type Output = Num;
    fn bitxor(self, other: Self) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Num {
    type Output = Num;
    fn bitxor(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Num> for i64 {
    type Output = Num;
    fn bitxor(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Num {
    type Output = Num;
    fn not(self) -> Num {
        Num(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Num {
    type Output = Num;
    fn shl(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Num {
    type Output = Num;
    fn shl(self, other: i32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Num {
    type Output = Num;
    fn shl(self, other: i8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Num {
    type Output = Num;
    fn shl(self, other: i16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Num {
    type Output = Num;
    fn shl(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Num {
    type Output = Num;
    fn shl(self, other: u32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Num {
    type Output = Num;
    fn shl(self, other: u8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Num {
    type Output = Num;
    fn shl(self, other: u16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Num {
    type Output = Num;
    fn shl(self, other: u64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Num {
    type Output = Num;
    fn shl(self, other: usize) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Num {
    type Output = Num;
    fn shr(self, other: Num) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Num {
    type Output = Num;
    fn shr(self, other: i32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Num {
    type Output = Num;
    fn shr(self, other: i8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Num {
    type Output = Num;
    fn shr(self, other: i16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Num {
    type Output = Num;
    fn shr(self, other: i64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Num {
    type Output = Num;
    fn shr(self, other: u32) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Num {
    type Output = Num;
    fn shr(self, other: u8) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Num {
    type Output = Num;
    fn shr(self, other: u16) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Num {
    type Output = Num;
    fn shr(self, other: u64) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Num {
    type Output = Num;
    fn shr(self, other: usize) -> Num {
        Num(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Num {}

impl Ord for Num {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


pub type Int = Arc<GoCell<Option<i64>>>;


pub type bytes = Arc<GoCell<Option<Vec<u8>>>>;


pub trait M: std::fmt::Display + Any {
    fn __go_clone_box_m(&self) -> Box<dyn M + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_m(&self, other: &(dyn M + Send + Sync)) -> bool;
    fn r#do(&self, __arg0: Arc<GoCell<Option<template_HTML>>>);
}

impl Clone for Box<dyn M + Send + Sync> {
    fn clone(&self) -> Self {
        M::__go_clone_box_m(self.as_ref())
    }
}

pub trait C: std::fmt::Display + Any {
    fn __go_clone_box_c(&self) -> Box<dyn C + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_c(&self, other: &(dyn C + Send + Sync)) -> bool;
    fn r#do(&self, __arg0: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>>;
}

impl Clone for Box<dyn C + Send + Sync> {
    fn clone(&self) -> Self {
        C::__go_clone_box_c(self.as_ref())
    }
}

pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn send(&self, __arg0: GoChannel<GoChannel<template_HTML>>);
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

pub trait AnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn zed(&self);
    fn r#do(&self, __arg0: Arc<GoCell<Option<template_HTML>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>;
    fn abe(&self, __arg0: Arc<GoCell<Option<i64>>>) -> i64;
}

impl Clone for Box<dyn AnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface2::__go_clone_box_anonymous_interface2(self.as_ref())
    }
}

pub trait AnonymousInterface3: example_com_x_q::r#mod::I + std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync>;
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool;
}

impl Clone for Box<dyn AnonymousInterface3 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface3::__go_clone_box_anonymous_interface3(self.as_ref())
    }
}

impl example_com_x_q::r#mod::I for Box<dyn AnonymousInterface3 + Send + Sync> {
    fn __go_clone_box_i(&self) -> Box<dyn example_com_x_q::r#mod::I + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn example_com_x_q::r#mod::I + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_i(&self, other: &(dyn example_com_x_q::r#mod::I + Send + Sync)) -> bool {
        example_com_x_q::r#mod::I::__go_eq_i(&(**self), other)
    }
    fn r#pub(&self, _arg0: Arc<GoCell<Option<example_com_x_q::r#mod::Q>>>) -> Arc<GoCell<Option<example_com_x_q::r#mod::hidden>>> {
        (**self).r#pub(_arg0)
    }
    fn r#priv(&self, _arg0: Arc<GoCell<Option<Vec<example_com_x_q::r#mod::Q>>>>) {
        (**self).r#priv(_arg0)
    }
}

impl<T: Any + GoValueClone + GoTypeParamFieldClone + Send + Sync + 'static> r#box<T> {
    pub fn get(&self) -> Arc<GoCell<Option<T>>> {
    let mut t: Arc<GoCell<Option<T>>> = Arc::new(GoCell::new(None));

        t.clone()
    }
}

impl<T: Any + GoValueClone + Send + Sync + 'static> list_<T> {
    pub fn r#do(&self, t: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<T>>> {
        t.clone()
    }
}

pub fn show<T: Any + Send + Sync + 'static>() {
    let mut t = reflect::type_for::<T>();
    println!("{} {} {} {} {}", format!("{}", match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", "|".to_string()), format!("{}", (*(*t.lock().unwrap().as_ref().unwrap()).name().lock().unwrap().as_ref().unwrap())), format!("{}", "|".to_string()), format!("{}", (*(*t.lock().unwrap().as_ref().unwrap()).pkg_path().lock().unwrap().as_ref().unwrap())));
}

pub fn r#try(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };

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

pub fn locals<T: Any + Send + Sync + 'static>() {
    type own = AnonymousStruct3;
    type gen = AnonymousStruct4;
    show::<own>();
    show::<r#box<own>>();
    show::<gen<String>>();
    show::<r#box<gen<template_HTML>>>();
}

fn main() {
    go_install_panic_exit();
    ::example_com_x_dot_v2::__go_init_all();
    ::example_com_x_q::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_byteorder::__go_init_all();
    ::internal_chacha8rand::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::math_rand_v2::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    __go_init_all();

    print!("{} {} {}\n", format!("{}", { let __type_name = match early.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", { let __type_name = match ({
    let __recv = r#box::<i64> { ..Default::default() };
    let __result = __recv.local();
    __result
}).lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", { let __type_name = match ({
    let __recv = r#box::<template_HTML> { ..Default::default() };
    let __result = __recv.local();
    __result
}).lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }));
    odd();
    let (mut f, _) = {
        let __recv = reflect::type_for::<tagged>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field_by_name(
            Arc::new(GoCell::new(Some("A".to_string()))),
        );
        __result
    };
    print!("{}", { let __go_format_args = [{ let __go_format_arg = Box::new({ let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).tag.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __v = (*(*f.lock().unwrap().as_ref().unwrap()).tag.lock().unwrap().as_ref().unwrap()).get(Arc::new(GoCell::new(Some("k".to_string())))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "%q %q\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) });
    show::<GoChannel<GoChannel<template_HTML>>>();
    r#try(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)));
        let _ = ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    show::<r#box<template_HTML>>();
    show::<GoAtomicPointer<template_HTML>>();
    show::<GoAtomicPointer<template_HTML>>();
    show::<unique_Handle<template_HTML>>();
    show::<r#box<r#box<template_HTML>>>();
    show::<r#box<GoAtomicPointer<template_HTML>>>();
    show::<pair<math_rand_v2::pcg::PCG, Arc<GoCell<Option<math_rand_v2::r#mod::Rand>>>>>();
    show::<pair<String, Box<dyn Any + Send + Sync>>>();
    show::<r#box<Arc<dyn StdError + Send + Sync>>>();
    show::<r#box<Vec<u8>>>();
    show::<r#box<i32>>();
    show::<r#box<Vec<u8>>>();
    show::<r#box<usize>>();
    show::<r#box<usize>>();
    show::<r#box<[template_HTML; 3]>>();
    show::<r#box<BTreeMap<template_HTML, Arc<GoCell<Option<Vec<template_JS>>>>>>>();
    show::<r#box<Arc<dyn Fn(Arc<GoCell<Option<template_HTML>>>, Arc<GoCell<Option<Vec<template_JS>>>>) -> () + Send + Sync>>>();
    show::<r#box<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<template_HTML>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) + Send + Sync>>>();
    show::<r#box<Arc<dyn Fn() -> Arc<GoCell<Option<template_HTML>>> + Send + Sync>>>();
    show::<r#box<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<template_HTML>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>();
    show::<r#box<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<template_HTML>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>();
    show::<r#box<Arc<dyn Fn(Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<template_HTML>>>, Arc<GoCell<Option<i64>>>) -> bool + Send + Sync>>>>) -> () + Send + Sync>>>();
    show::<r#box<GoChannel<template_HTML>>>();
    show::<r#box<GoChannel<template_HTML>>>();
    show::<r#box<GoChannel<template_HTML>>>();
    show::<r#box<GoChannel<GoChannel<template_HTML>>>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box<Box<dyn Any + Send + Sync>>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box</* unknown struct */>>();
    show::<r#box</* unknown struct */>>();
    show::<example_com_x_q::r#mod::Box_</* unknown struct */>>();
    show::<r#box<Box<dyn M + Send + Sync>>>();
    show::<r#box<Box<dyn C + Send + Sync>>>();
    show::<r#box<Box<dyn AnonymousInterface2 + Send + Sync>>>();
    show::<r#box<Box<dyn example_com_x_q::r#mod::I + Send + Sync>>>();
    show::<r#box<Box<dyn AnonymousInterface3 + Send + Sync>>>();
    show::<r#box<example_com_x_dot_v2::d::D>>();
    show::<example_com_x_dot_v2::d::D>();
    show::<example_com_x_dot_v2::d::G<example_com_x_dot_v2::d::D>>();
    show::<r#box<example_com_x_dot_v2::d::G<Arc<GoCell<Option<example_com_x_dot_v2::d::D>>>>>>();
    show::<list_<template_HTML>>();
    show::<Arc<dyn Fn(Arc<GoCell<Option<template_HTML>>>) -> Arc<GoCell<Option<template_HTML>>> + Send + Sync>>();
    show::<AnonymousStruct1>();
    show::<BTreeMap<template_HTML, Arc<GoCell<Option<r#box<template_HTML>>>>>>();
    show::<r#box<reflect_Value>>();
    show::<r#box<Num>>();
    #[allow(unused_imports)] use self::__go_local_type_1::*;
    type gen = AnonymousStruct5;
    show::<local>();
    show::<r#box<local>>();
    show::<gen<local>>();
    show::<r#box<Arc<GoCell<Option<gen<template_HTML>>>>>>();
    show::<r#box<AnonymousStruct2>>();
    {
        #[allow(unused_imports)] use self::__go_local_type_2::*;
        show::<r#box<local>>();
    }
    { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        #[allow(unused_imports)] use self::__go_local_type_3::*;
        show::<r#box<local>>();
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    locals::<i64>();
    locals::<template_HTML>();
    locals::<local>();
    { let __range_holder = { let __append_target = example_com_x_q::boxed().clone(); let __append_value = { let __any_holder = example_com_x_q::hidden().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }; let mut __appended: Vec<Box<dyn Any + Send + Sync>> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_len = __range_guard.as_ref().map(|__v| __v.len()).unwrap_or(0); std::mem::drop(__range_guard); let __range_values = 0..__range_len; for x in __range_values.map(|__range_index| { let __range_guard = __range_holder.lock().unwrap(); go_any_clone(__range_guard.as_ref().unwrap()[__range_index].as_ref()) }) {
        print!("{}\n", __go_type_name(x.as_ref()));
    } }
    let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(r#box::<template_HTML> { ..Default::default() }) as Box<dyn Any + Send + Sync>)));
    let a_closure_clone = a.clone(); r#try(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = a_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<r#box<String>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "main.box[string]")).__go_value_clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "main.box[string]")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let a_closure_clone = a.clone(); r#try(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = a_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let a_closure_clone = a.clone(); r#try(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = a_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut m: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<i64>>>>::from([])))).clone()) as Box<dyn Any + Send + Sync>)));
    let m_closure_clone = m.clone(); r#try(Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __map_key = { let _ = Arc::new(GoCell::new(Some(Box::new(r#box::<Vec<template_HTML>> { ..Default::default() }) as Box<dyn Any + Send + Sync>))); GoAnyKey::unhashable(false, "main.box[[]template.HTML]") }; let __map_value = Arc::new(GoCell::new(Some(1))); (*({ let val = m_closure_clone.clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<BTreeMap<GoAnyKey, Arc<GoCell<Option<i64>>>>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } }).lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    println!("{} {}", format!("{}", match (*{
        let __recv = reflect::type_for::<r#box<template_HTML>>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
            Arc::new(GoCell::new(Some(0))),
        );
        __result
    }.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }), format!("{}", { let __nil_target = errors::ErrUnsupported__errors().clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result }));
    print!("{}\n", (*__go2rust_gosyntax1_1(r#box::<template_HTML> { v: Arc::new(GoCell::new(Some(template_HTML(Arc::new(GoCell::new(Some("x".to_string()))))))), ..Default::default() }).lock().unwrap().as_ref().unwrap()));
}

pub fn after() {
    #[allow(unused_imports)] use self::__go_local_type_4::*;
    show::<r#box<local>>();
}

pub fn __go2rust_gosyntax1_1(v: Arc<GoCell<Option<r#box<template_HTML>>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("main.box[template.HTML]{".to_string())));
    { let __rhs = (format!("{}{}", "v:".to_string(), (*__go2rust_gosyntax1_2(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).v.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax1_2(v: Arc<GoCell<Option<template_HTML>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("{}", { let __go_format_args = [{ let __go_format_arg = Box::new({ let __v = Arc::new(GoCell::new(Some((*(*v.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()).clone()))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "%q".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))
}

#[derive(Clone, Default)]
pub struct AnonymousStruct4 {
    pub t: Arc<GoCell<Option<T>>>,
    pub u: Arc<GoCell<Option<U>>>,
}
impl AnonymousStruct4 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.t);
        let __go_clone_1_0 = <U as GoTypeParamFieldClone>::go_type_param_field_clone(&self.u);
        Self {
            t: __go_clone_0_0,
            u: __go_clone_1_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct4 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.t.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.u.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone, Default)]
pub struct AnonymousStruct5 {
    pub v: Arc<GoCell<Option<T>>>,
}
impl AnonymousStruct5 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct5 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub mod __go_local_type_1 {
#[allow(unused_imports)]
use super::*;

#[derive(Debug)]
pub struct local(pub Arc<GoCell<Option<i64>>>);

impl Clone for local {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        local(Arc::new(GoCell::new(__value)))
    }
}

impl Default for local {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for local {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for local {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for local {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for local {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for local {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<local> for i64 {
    fn eq(&self, other: &local) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<local> for i64 {
    fn partial_cmp(&self, other: &local) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for local {
    type Output = local;
    fn add(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for local {
    type Output = local;
    fn add(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<local> for i64 {
    type Output = local;
    fn add(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for local {
    type Output = local;
    fn sub(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for local {
    type Output = local;
    fn sub(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<local> for i64 {
    type Output = local;
    fn sub(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for local {
    type Output = local;
    fn mul(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for local {
    type Output = local;
    fn mul(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<local> for i64 {
    type Output = local;
    fn mul(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for local {
    type Output = local;
    fn div(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for local {
    type Output = local;
    fn div(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<local> for i64 {
    type Output = local;
    fn div(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for local {
    type Output = local;
    fn neg(self) -> local {
        local(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for local {
    type Output = local;
    fn rem(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for local {
    type Output = local;
    fn rem(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<local> for i64 {
    type Output = local;
    fn rem(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for local {
    type Output = local;
    fn bitand(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for local {
    type Output = local;
    fn bitand(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<local> for i64 {
    type Output = local;
    fn bitand(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for local {
    type Output = local;
    fn bitor(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for local {
    type Output = local;
    fn bitor(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<local> for i64 {
    type Output = local;
    fn bitor(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for local {
    type Output = local;
    fn bitxor(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for local {
    type Output = local;
    fn bitxor(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<local> for i64 {
    type Output = local;
    fn bitxor(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for local {
    type Output = local;
    fn not(self) -> local {
        local(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for local {
    type Output = local;
    fn shl(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for local {
    type Output = local;
    fn shl(self, other: i32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for local {
    type Output = local;
    fn shl(self, other: i8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for local {
    type Output = local;
    fn shl(self, other: i16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for local {
    type Output = local;
    fn shl(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for local {
    type Output = local;
    fn shl(self, other: u32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for local {
    type Output = local;
    fn shl(self, other: u8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for local {
    type Output = local;
    fn shl(self, other: u16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for local {
    type Output = local;
    fn shl(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for local {
    type Output = local;
    fn shl(self, other: usize) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for local {
    type Output = local;
    fn shr(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for local {
    type Output = local;
    fn shr(self, other: i32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for local {
    type Output = local;
    fn shr(self, other: i8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for local {
    type Output = local;
    fn shr(self, other: i16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for local {
    type Output = local;
    fn shr(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for local {
    type Output = local;
    fn shr(self, other: u32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for local {
    type Output = local;
    fn shr(self, other: u8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for local {
    type Output = local;
    fn shr(self, other: u16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for local {
    type Output = local;
    fn shr(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for local {
    type Output = local;
    fn shr(self, other: usize) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for local {}

impl Ord for local {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

}

pub mod __go_local_type_2 {
#[allow(unused_imports)]
use super::*;

#[derive(Debug)]
pub struct local(pub Arc<GoCell<Option<String>>>);

impl Clone for local {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        local(Arc::new(GoCell::new(__value)))
    }
}

impl Default for local {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for local {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for local {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for local {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for local {}

impl Ord for local {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for local {
    fn eq(&self, other: &String) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for local {
    fn eq(&self, other: &&str) -> bool {
        self.0.lock().unwrap().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for local {
    type Output = local;
    fn add(self, other: Self) -> local {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other.0.lock().unwrap().as_ref().unwrap());
        local(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for local {
    type Output = local;
    fn add(self, other: String) -> local {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        local(Arc::new(GoCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for local {
    type Output = local;
    fn add(self, other: &str) -> local {
        let __joined = format!("{}{}", self.0.lock().unwrap().as_ref().unwrap(), other);
        local(Arc::new(GoCell::new(Some(__joined))))
    }
}

}

pub mod __go_local_type_3 {
#[allow(unused_imports)]
use super::*;

#[derive(Debug)]
pub struct local(pub Arc<GoCell<Option<bool>>>);

impl Clone for local {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        local(Arc::new(GoCell::new(__value)))
    }
}

impl Default for local {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for local {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for local {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for local {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for local {}

impl Ord for local {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

}

pub mod __go_local_type_4 {
#[allow(unused_imports)]
use super::*;

#[derive(Debug)]
pub struct local(pub Arc<GoCell<Option<u64>>>);

impl Clone for local {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        local(Arc::new(GoCell::new(__value)))
    }
}

impl Default for local {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for local {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for local {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u64> for local {
    fn eq(&self, other: &u64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for local {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u64> for local {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<local> for u64 {
    fn eq(&self, other: &local) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<local> for u64 {
    fn partial_cmp(&self, other: &local) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for local {
    type Output = local;
    fn add(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u64> for local {
    type Output = local;
    fn add(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<local> for u64 {
    type Output = local;
    fn add(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for local {
    type Output = local;
    fn sub(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u64> for local {
    type Output = local;
    fn sub(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<local> for u64 {
    type Output = local;
    fn sub(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for local {
    type Output = local;
    fn mul(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u64> for local {
    type Output = local;
    fn mul(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<local> for u64 {
    type Output = local;
    fn mul(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for local {
    type Output = local;
    fn div(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u64> for local {
    type Output = local;
    fn div(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<local> for u64 {
    type Output = local;
    fn div(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for local {
    type Output = local;
    fn rem(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u64> for local {
    type Output = local;
    fn rem(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<local> for u64 {
    type Output = local;
    fn rem(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for local {
    type Output = local;
    fn bitand(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u64> for local {
    type Output = local;
    fn bitand(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<local> for u64 {
    type Output = local;
    fn bitand(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for local {
    type Output = local;
    fn bitor(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u64> for local {
    type Output = local;
    fn bitor(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<local> for u64 {
    type Output = local;
    fn bitor(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for local {
    type Output = local;
    fn bitxor(self, other: Self) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u64> for local {
    type Output = local;
    fn bitxor(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<local> for u64 {
    type Output = local;
    fn bitxor(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for local {
    type Output = local;
    fn not(self) -> local {
        local(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for local {
    type Output = local;
    fn shl(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for local {
    type Output = local;
    fn shl(self, other: i32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for local {
    type Output = local;
    fn shl(self, other: i8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for local {
    type Output = local;
    fn shl(self, other: i16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for local {
    type Output = local;
    fn shl(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for local {
    type Output = local;
    fn shl(self, other: u32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for local {
    type Output = local;
    fn shl(self, other: u8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for local {
    type Output = local;
    fn shl(self, other: u16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for local {
    type Output = local;
    fn shl(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for local {
    type Output = local;
    fn shl(self, other: usize) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for local {
    type Output = local;
    fn shr(self, other: local) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for local {
    type Output = local;
    fn shr(self, other: i32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for local {
    type Output = local;
    fn shr(self, other: i8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for local {
    type Output = local;
    fn shr(self, other: i16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for local {
    type Output = local;
    fn shr(self, other: i64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for local {
    type Output = local;
    fn shr(self, other: u32) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for local {
    type Output = local;
    fn shr(self, other: u8) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for local {
    type Output = local;
    fn shr(self, other: u16) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for local {
    type Output = local;
    fn shr(self, other: u64) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for local {
    type Output = local;
    fn shr(self, other: usize) -> local {
        local(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for local {}

impl Ord for local {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for r#box<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<T: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for r#box<T> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl<K: Any + GoComparable + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoValueClone for pair<K, V> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<K: Any + GoComparable + GoTypeParamFieldClone + Send + Sync + 'static, V: Any + GoTypeParamFieldClone + Send + Sync + 'static> GoTypeParamFieldClone for pair<K, V> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for Num {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for Num {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for __go_local_type_1::local {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for __go_local_type_1::local {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for __go_local_type_2::local {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for __go_local_type_2::local {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for __go_local_type_3::local {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for __go_local_type_3::local {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for __go_local_type_4::local {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for __go_local_type_4::local {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Arc<GoCell<Option<Self>>>) -> Arc<GoCell<Option<Self>>> {
        let __guard = field.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        early::__go_zero_globals();
        early::__go_init_order_0();
    });
}
