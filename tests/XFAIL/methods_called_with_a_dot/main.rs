#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
use go2rust_stdlib_stubs::*;
mod other_file;
use other_file::*;

use std::fmt::{Formatter};
use std::thread;

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
#[derive(Debug, Clone)]
pub struct r#box {
    pub value: Arc<GoCell<Option<i64>>>,
    pub next: Arc<GoCell<Option<r#box>>>,
}

impl r#box {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.value.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.next.clone();
        Self {
            value: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}


impl Default for r#box {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            value: __go_default_0_0,
            next: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for r#box {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.value.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for r#box {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.value.lock().unwrap().as_ref().cloned() }; let __right = { other.value.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left_some = self.next.lock().unwrap().is_some(); let __right_some = other.next.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.next, &other.next)) }
        )
    }
}


pub trait clashing: std::fmt::Display + Any {
    fn __go_clone_box_clashing(&self) -> Box<dyn clashing + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_clashing(&self, other: &(dyn clashing + Send + Sync)) -> bool;
    fn is(&self, __arg0: Arc<GoCell<Option<i64>>>) -> bool;
    fn to(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>>;
    fn get(&self) -> i64;
    fn method(&self) -> Arc<GoCell<Option<String>>>;
    fn receiver(&self) -> Arc<GoCell<Option<String>>>;
    fn assert(&self) -> bool;
    fn clone(&self) -> Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>>;
    fn into(&self) -> Arc<GoCell<Option<String>>>;
    fn val(&self) -> i64;
    fn dynamic(&self) -> Arc<GoCell<Option<String>>>;
    fn load(&self) -> i64;
    fn is_nil(&self) -> bool;
    fn under(&self) -> Arc<GoCell<Option<String>>>;
    fn to_arg(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn clashing + Send + Sync> {
    fn clone(&self) -> Self {
        clashing::__go_clone_box_clashing(self.as_ref())
    }
}

#[derive(Clone)]
pub struct clashingAsloader(pub Box<dyn clashing + Send + Sync>);

impl std::fmt::Display for clashingAsloader {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl loader for clashingAsloader {
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn clashing + Send + Sync>>()) {
            return (*self.0).__go_eq_clashing(__other.as_ref());
        }
        if loader::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to loader from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_loader(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn load(&self) -> i64 {
        (*self.0).load()
    }
}

#[derive(Debug, Clone)]
pub struct clasher {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl clasher {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for clasher {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for clasher {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for clasher {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug)]
pub struct clashingValue(pub Arc<GoCell<Option<i64>>>);

impl Clone for clashingValue {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        clashingValue(Arc::new(GoCell::new(__value)))
    }
}

impl Default for clashingValue {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for clashingValue {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for clashingValue {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for clashingValue {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for clashingValue {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for clashingValue {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<clashingValue> for i64 {
    fn eq(&self, other: &clashingValue) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<clashingValue> for i64 {
    fn partial_cmp(&self, other: &clashingValue) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for clashingValue {
    type Output = clashingValue;
    fn add(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for clashingValue {
    type Output = clashingValue;
    fn add(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<clashingValue> for i64 {
    type Output = clashingValue;
    fn add(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for clashingValue {
    type Output = clashingValue;
    fn sub(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for clashingValue {
    type Output = clashingValue;
    fn sub(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<clashingValue> for i64 {
    type Output = clashingValue;
    fn sub(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for clashingValue {
    type Output = clashingValue;
    fn mul(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for clashingValue {
    type Output = clashingValue;
    fn mul(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<clashingValue> for i64 {
    type Output = clashingValue;
    fn mul(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for clashingValue {
    type Output = clashingValue;
    fn div(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for clashingValue {
    type Output = clashingValue;
    fn div(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<clashingValue> for i64 {
    type Output = clashingValue;
    fn div(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for clashingValue {
    type Output = clashingValue;
    fn neg(self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for clashingValue {
    type Output = clashingValue;
    fn rem(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for clashingValue {
    type Output = clashingValue;
    fn rem(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<clashingValue> for i64 {
    type Output = clashingValue;
    fn rem(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for clashingValue {
    type Output = clashingValue;
    fn bitand(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for clashingValue {
    type Output = clashingValue;
    fn bitand(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<clashingValue> for i64 {
    type Output = clashingValue;
    fn bitand(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for clashingValue {
    type Output = clashingValue;
    fn bitor(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for clashingValue {
    type Output = clashingValue;
    fn bitor(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<clashingValue> for i64 {
    type Output = clashingValue;
    fn bitor(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for clashingValue {
    type Output = clashingValue;
    fn bitxor(self, other: Self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for clashingValue {
    type Output = clashingValue;
    fn bitxor(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<clashingValue> for i64 {
    type Output = clashingValue;
    fn bitxor(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for clashingValue {
    type Output = clashingValue;
    fn not(self) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: i32) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: i8) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: i16) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: u32) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: u8) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: u16) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: u64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for clashingValue {
    type Output = clashingValue;
    fn shl(self, other: usize) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: clashingValue) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: i32) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: i8) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: i16) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: i64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: u32) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: u8) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: u16) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: u64) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for clashingValue {
    type Output = clashingValue;
    fn shr(self, other: usize) -> clashingValue {
        clashingValue(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for clashingValue {}

impl Ord for clashingValue {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone, Default)]
pub struct pairMethods {
}

impl pairMethods {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for pairMethods {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
impl PartialEq for pairMethods {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}


#[derive(Debug, Clone)]
pub struct pair__string__int {
    pub first: Arc<GoCell<Option<String>>>,
    pub second: Arc<GoCell<Option<i64>>>,
}

impl pair__string__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for pair__string__int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__string__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.first.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.second.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__string__int {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.first.lock().unwrap().as_ref().cloned() }; let __right = { other.first.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.second.lock().unwrap().as_ref().cloned() }; let __right = { other.second.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct pair__int__string {
    pub first: Arc<GoCell<Option<i64>>>,
    pub second: Arc<GoCell<Option<String>>>,
}

impl pair__int__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.second.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            second: __go_clone_1_0,
        }
    }
}


impl Default for pair__int__string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            first: __go_default_0_0,
            second: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__int__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.first.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.second.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__int__string {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.first.lock().unwrap().as_ref().cloned() }; let __right = { other.first.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.second.lock().unwrap().as_ref().cloned() }; let __right = { other.second.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone, Default)]
pub struct stack_(pub Arc<GoCell<Option<Vec<i64>>>>);

impl Display for stack_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct grid(pub Arc<GoCell<Option<[i64; 4]>>>);

impl Default for grid {
    fn default() -> Self {
        grid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl grid {
    pub fn __go_value_clone(&self) -> Self {
        grid(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for grid {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for grid {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone, Default)]
pub struct table_(pub Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>);

impl Display for table_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_map(&self.0))
    }
}


pub type toBox = Arc<GoCell<Option<r#box>>>;


#[derive(Debug, Clone)]
pub struct embedsPointer {
    pub r#box: Arc<GoCell<Option<r#box>>>,
    pub name: Arc<GoCell<Option<String>>>,
}

impl embedsPointer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.r#box.clone();
        let __go_clone_1_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            r#box: __go_clone_0_0,
            name: __go_clone_1_0,
        }
    }
}


impl Default for embedsPointer {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            r#box: __go_default_0_0,
            name: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for embedsPointer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.r#box.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for embedsPointer {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.r#box.lock().unwrap().is_some(); let __right_some = other.r#box.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.r#box, &other.r#box)) }
                && { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone)]
pub struct embedsValue {
    pub r#box: Arc<GoCell<Option<r#box>>>,
    pub mutex: GoMutex,
    pub builder: Arc<GoCell<Option<strings::builder::Builder>>>,
}

impl embedsValue {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r#box.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = self.mutex.clone();
        let __go_clone_2_0 = { let __guard = self.builder.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r#box: __go_clone_0_0,
            mutex: __go_clone_1_0,
            builder: __go_clone_2_0,
        }
    }
}


impl Default for embedsValue {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(r#box::default())));
        let __go_default_1_0 = GoMutex::new();
        let __go_default_2_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            r#box: __go_default_0_0,
            mutex: __go_default_1_0,
            builder: __go_default_2_0,
        }
    }
}

impl embedsValue {
    pub fn __go_pointer_text(&self) -> String {
        let __text = (*self.string().lock().unwrap().as_ref().unwrap()).clone();
        __text
    }
}

impl std::fmt::Display for embedsValue {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r#box.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.builder.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone, Default)]
pub struct deep {
    pub embeds_value: Arc<GoCell<Option<embedsValue>>>,
}

impl deep {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.embeds_value.clone();
        Self {
            embeds_value: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for deep {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for deep {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.embeds_value.lock().unwrap().is_some(); let __right_some = other.embeds_value.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.embeds_value, &other.embeds_value)) }
        )
    }
}


#[derive(Clone, Default)]
pub struct embedsInterface {
    pub clashing: Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>>,
}

impl embedsInterface {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.clashing.clone();
        Self {
            clashing: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for embedsInterface {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.clashing.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for embedsInterface {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.clashing.lock().unwrap().clone() }; let __right = { other.clashing.lock().unwrap().clone() }; match (__left.as_ref(), __right.as_ref()) { (Some(__left), Some(__right)) => __left.as_ref().__go_eq_clashing(__right.as_ref()), (None, None) => true, _ => false } }
        )
    }
}


pub trait loader: std::fmt::Display + Any {
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool;
    fn load(&self) -> i64;
}

impl Clone for Box<dyn loader + Send + Sync> {
    fn clone(&self) -> Self {
        loader::__go_clone_box_loader(self.as_ref())
    }
}

#[derive(Clone, Default)]
pub struct buffered {
    pub buffer: Arc<GoCell<Option<bytes::buffer::Buffer>>>,
}

impl buffered {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.buffer.clone();
        Self {
            buffer: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for buffered {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for buffered {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left_some = self.buffer.lock().unwrap().is_some(); let __right_some = other.buffer.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.buffer, &other.buffer)) }
        )
    }
}


impl r#box {
    pub fn load(&self) -> i64 {
        return { let __tmp_x = (*self.value.lock().unwrap().as_ref().unwrap()); let __tmp_y = 2; __tmp_x * __tmp_y };
    }

    pub fn store(&mut self, v: Arc<GoCell<Option<i64>>>) {
        { let __target = self.value.clone(); let __rhs = (*v.lock().unwrap().as_ref().unwrap()); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }

    pub fn read(&self) -> i64 {
        return (*self.value.lock().unwrap().as_ref().unwrap());
    }

    pub fn clone(&self) -> Arc<GoCell<Option<r#box>>> {
        Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some({ let __tmp_x = (*self.value.lock().unwrap().as_ref().unwrap()); let __tmp_y = 100; __tmp_x + __tmp_y }))), ..Default::default() })))
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("into".to_string())))
    }

    pub fn try_into(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("try_into".to_string())))
    }

    pub fn raw(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("raw".to_string())))
    }

    pub fn cast(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        return { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*self.value.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y };
    }

    pub fn base(&self) -> i64 {
        -({ let __selector_holder = self.value.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })
    }

    pub fn is_nil(&self) -> bool {
        return false;
    }

    pub fn whole(&self) -> Arc<GoCell<Option<r#box>>> {
        Arc::new(GoCell::new(Some((*self).__go_value_clone())))
    }

    pub fn with(&mut self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<r#box>>> {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let new_val = n.lock().unwrap().as_ref().unwrap().clone(); *(*b.lock().unwrap().as_ref().unwrap()).value.lock().unwrap() = Some(new_val); };
        return b.clone();
        } else {
        { let new_val = n.lock().unwrap().as_ref().unwrap().clone(); *self.value.lock().unwrap() = Some(new_val); };
        Arc::new(GoCell::new(Some(self.clone())))
        }
    }

    pub fn load_(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("load_".to_string())))
    }

    pub fn r#match(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("match".to_string())))
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box>>> {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        return b.clone();
        } else {
        Arc::new(GoCell::new(Some(self.clone())))
        }
    }

    pub fn new(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("new".to_string())))
    }

    pub fn nil(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("nil".to_string())))
    }

    pub fn go_type(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("go_type".to_string())))
    }

    pub fn eq(&self, o: Arc<GoCell<Option<r#box>>>) -> bool {
        return { let __tmp_x = (*self.value.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*o.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x == __tmp_y };
    }

    pub fn field(&self, s: Arc<GoCell<Option<String>>>) -> i64 {
        ({ let __len = (*s.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64
    }

    pub fn itself(&self) -> i64 {
        7
    }

    pub fn under(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        return { let __tmp_x = (*self.value.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y };
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("to_arg".to_string())))
    }

    pub fn unnamed(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("unnamed".to_string())))
    }

    pub fn blank(&self, _: Arc<GoCell<Option<i64>>>, _: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("blank".to_string())))
    }

    pub fn last(&mut self) -> Arc<GoCell<Option<r#box>>> {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        while { let __nil_target = (*b.lock().unwrap().as_ref().unwrap()).next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result } {
        { let new_val = (*b.lock().unwrap().as_ref().unwrap()).next.clone(); b = new_val; };
    }
        return b.clone();
        } else {
        let mut __self = self.clone();
        while { let __nil_target = __self.next.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_some(); __nil_result } {
        { let new_val = __self.next.clone(); let __moved_val = { let __guard = new_val.lock().unwrap(); __guard.as_ref().unwrap().clone() }; __self = __moved_val; };
    }
        Arc::new(GoCell::new(Some(__self.clone())))
        }
    }

    pub fn through(&mut self) -> Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>> {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        { let __target = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        let b_closure_clone = b.clone(); let mut add = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        { let __target = (*b_closure_clone.lock().unwrap().as_ref().unwrap()).value.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return { let __recv = b_closure_clone.clone(); let __recv_ptr = go_receiver_ptr(&__recv); let __result = unsafe { &*__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
        { let new_val = Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(1000))), ..Default::default() }))).clone(); b = new_val; };
        return Arc::new(GoCell::new({ let __func_value = (*add.lock().unwrap()).clone(); __func_value }));
        } else {
        let mut __self = self.clone();
        { let __target = __self.value.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        let mut b_closure_clone = __self.clone(); let mut add = Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        let mut b_closure_clone = b_closure_clone.clone();
        { let __target = b_closure_clone.value.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        b_closure_clone.load()
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)));
        { let new_val = Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(1000))), ..Default::default() }))); let __moved_val = { let __guard = new_val.lock().unwrap(); __guard.as_ref().unwrap().clone() }; __self = __moved_val; };
        return Arc::new(GoCell::new({ let __func_value = (*add.lock().unwrap()).clone(); __func_value }));
        }
    }

    pub fn address(&self) -> bool {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let mut p = Arc::new(GoCell::new(Some(b.clone())));
        { let new_val = Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(5))), ..Default::default() }))).clone(); let __dst = p.clone(); let __dst_guard = __dst.lock().unwrap(); *__dst_guard.as_ref().unwrap().lock().unwrap() = (*new_val.lock().unwrap()).clone(); };
        return { let __tmp_x = (*{ let __field = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 5; __tmp_x == __tmp_y } && { let __tmp_x = ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }).load(); let __tmp_y = 10; __tmp_x == __tmp_y };
        } else {
        let mut p = Arc::new(GoCell::new(Some(self.clone())));
        { let new_val = Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(5))), ..Default::default() }))).clone(); let __dst = p.clone(); let __dst_guard = __dst.lock().unwrap(); *__dst_guard.as_ref().unwrap().lock().unwrap() = (*new_val.lock().unwrap()).clone(); };
        return { let __tmp_x = (*self.value.lock().unwrap().as_ref().unwrap()); let __tmp_y = 5; __tmp_x == __tmp_y } && { let __tmp_x = ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }).load(); let __tmp_y = 10; __tmp_x == __tmp_y };
        }
    }

    pub fn shadowed(&mut self) -> i64 {
        {
            let mut b = Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(9))), ..Default::default() })));
            { let __recv = b.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(1)))); __result };
            {
        let mut b = { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.clone(); __result };;
        if { let __nil_result = (*b.lock().unwrap()).is_some(); __nil_result } {
            return (*(*b.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap());;
        }
    }
        }
        0
    }

    pub fn each(&mut self, r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>>>>) {
        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let mut i = Arc::new(GoCell::new(Some(0i64)));
        while { let __nil_result = (*b.lock().unwrap()).is_some(); __nil_result } {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                b.clone()
            )
        } {
        return;
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let new_val = (*b.lock().unwrap().as_ref().unwrap()).next.clone(); b = new_val; };
    }
        } else {
        let mut __self = Arc::new(GoCell::new(Some(self.clone())));
        let mut i = Arc::new(GoCell::new(Some(0i64)));
        while { let __self_guard = __self.lock().unwrap(); __self_guard.is_some() } {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                Arc::new(GoCell::new(Some(__self.clone())))
            )
        } {
        return;
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let new_val = (*__self.lock().unwrap().as_ref().unwrap()).next.clone(); __self = new_val; };
    }
        }
    }

    pub fn cleanup(&mut self, what: Arc<GoCell<Option<String>>>) {
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            println!("{} {} {} {}", format!("{}", { let __v = (*what.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "recovered".to_string()), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", (*self.value.lock().unwrap().as_ref().unwrap())));;
            { let new_val = -1; *self.value.lock().unwrap() = Some(new_val); };;
        }
    }
    }

    pub fn fails(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));

        if let Some(mut b) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let b_defer_captured = b.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = b_defer_captured.clone(); let __recv_ptr = go_receiver_ptr_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.cleanup(Arc::new(GoCell::new(Some("fails".to_string())))); __result };
    }));
            let mut err_defer_captured = err.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut err_defer_captured = err_defer_captured.clone();
        { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("set late".to_string()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err_defer_captured.lock().unwrap() = new_val; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            let mut missing: Arc<GoCell<Option<r#box>>> = Arc::new(GoCell::new(None));
            {
        { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from((*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*(*{ let __base = (*missing.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return err.clone();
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
                err.clone()
            }
        }
        } else {
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut b_defer_captured = self.clone(); __defer_stack.push(Box::new(move || {
        b_defer_captured.cleanup(Arc::new(GoCell::new(Some("fails".to_string()))));
    }));
            let mut err_defer_captured = err.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut err_defer_captured = err_defer_captured.clone();
        { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("set late".to_string()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err_defer_captured.lock().unwrap() = new_val; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
            let mut missing: Arc<GoCell<Option<r#box>>> = Arc::new(GoCell::new(None));
            {
        { let __rhs_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from((*Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*(*{ let __base = (*missing.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap())))))).lock().unwrap().as_ref().unwrap()).clone()))))).clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return err.clone();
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
                err.clone()
            }
        }
        }
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        let (mut pc, _, mut line, _) = runtime::caller(0);
        Arc::new(GoCell::new(Some(format!("{}{}{}", format!("{}", (*{
            let __recv = runtime::func_for_p_c(pc);
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
            __result
        }.lock().unwrap().as_ref().unwrap())), format!("{}", " ".to_string()), format!("{}", line)))))
    }

    pub fn where_value(&self) -> Arc<GoCell<Option<String>>> {
        return { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<String>>> {
        let (mut pc, _, _, _) = runtime::caller(0);
        {
            let __recv = runtime::func_for_p_c(pc);
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
            __result
        }
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync>))); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }
}

impl loader for r#box {
    fn load(&self) -> i64 {
        r#box::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<r#box>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct boxPtr(pub Arc<GoCell<Option<r#box>>>);

impl std::fmt::Display for boxPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl loader for boxPtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const r#box = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box };
        let __recv = unsafe { &*__recv_ptr };
        r#box::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<boxPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl clasher {
    pub fn is(&self, n: Arc<GoCell<Option<i64>>>) -> bool {
        return { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y };
    }

    pub fn to(&self, s: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "!".to_string()))));
    }

    pub fn get(&self) -> i64 {
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn method(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("method".to_string())))
    }

    pub fn receiver(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("receiver".to_string())))
    }

    pub fn assert(&self) -> bool {
        true
    }

    pub fn clone(&self) -> Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Box::new(clasherPtr(Arc::new(GoCell::new(Some(clasher { n: Arc::new(GoCell::new(Some({ let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }))), ..Default::default() }))).clone())) as Box<dyn clashing + Send + Sync>)))
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("into".to_string())))
    }

    pub fn val(&self) -> i64 {
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn dynamic(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("dynamic".to_string())))
    }

    pub fn load(&self) -> i64 {
        return { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 3; __tmp_x * __tmp_y };
    }

    pub fn is_nil(&self) -> bool {
        return false;
    }

    pub fn under(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("under".to_string())))
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("to_arg".to_string())))
    }
}

impl clashing for clasher {
    fn assert(&self) -> bool {
        clasher::assert(self)
    }
    fn clone(&self) -> Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> {
        clasher::clone(self)
    }
    fn dynamic(&self) -> Arc<GoCell<Option<String>>> {
        clasher::dynamic(self)
    }
    fn get(&self) -> i64 {
        clasher::get(self)
    }
    fn into(&self) -> Arc<GoCell<Option<String>>> {
        clasher::into(self)
    }
    fn is(&self, __arg0: Arc<GoCell<Option<i64>>>) -> bool {
        clasher::is(self, __arg0)
    }
    fn is_nil(&self) -> bool {
        clasher::is_nil(self)
    }
    fn load(&self) -> i64 {
        clasher::load(self)
    }
    fn method(&self) -> Arc<GoCell<Option<String>>> {
        clasher::method(self)
    }
    fn receiver(&self) -> Arc<GoCell<Option<String>>> {
        clasher::receiver(self)
    }
    fn to(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        clasher::to(self, __arg0)
    }
    fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        clasher::to_arg(self)
    }
    fn under(&self) -> Arc<GoCell<Option<String>>> {
        clasher::under(self)
    }
    fn val(&self) -> i64 {
        clasher::val(self)
    }
    fn __go_clone_box_clashing(&self) -> Box<dyn clashing + Send + Sync> {
        Box::new(self.clone()) as Box<dyn clashing + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_clashing(&self, other: &(dyn clashing + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<clasher>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct clasherPtr(pub Arc<GoCell<Option<clasher>>>);

impl std::fmt::Display for clasherPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl clashing for clasherPtr {
    fn assert(&self) -> bool {
        __go_nil_recv_clasher_assert(self.0.clone())
    }
    fn clone(&self) -> Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> {
        let __recv_ptr: *const clasher = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher };
        let __recv = unsafe { &*__recv_ptr };
        clasher::clone(__recv)
    }
    fn dynamic(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_clasher_dynamic(self.0.clone())
    }
    fn get(&self) -> i64 {
        let __recv_ptr: *const clasher = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher };
        let __recv = unsafe { &*__recv_ptr };
        clasher::get(__recv)
    }
    fn into(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_clasher_into(self.0.clone())
    }
    fn is(&self, __arg0: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const clasher = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher };
        let __recv = unsafe { &*__recv_ptr };
        clasher::is(__recv, __arg0)
    }
    fn is_nil(&self) -> bool {
        __go_nil_recv_clasher_is_nil(self.0.clone())
    }
    fn load(&self) -> i64 {
        let __recv_ptr: *const clasher = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher };
        let __recv = unsafe { &*__recv_ptr };
        clasher::load(__recv)
    }
    fn method(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_clasher_method(self.0.clone())
    }
    fn receiver(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_clasher_receiver(self.0.clone())
    }
    fn to(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_clasher_to(self.0.clone(), __arg0)
    }
    fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_clasher_to_arg(self.0.clone())
    }
    fn under(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_clasher_under(self.0.clone())
    }
    fn val(&self) -> i64 {
        let __recv_ptr: *const clasher = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher };
        let __recv = unsafe { &*__recv_ptr };
        clasher::val(__recv)
    }
    fn __go_clone_box_clashing(&self) -> Box<dyn clashing + Send + Sync> {
        Box::new(self.clone()) as Box<dyn clashing + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_clashing(&self, other: &(dyn clashing + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<clasherPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl loader for clasher {
    fn load(&self) -> i64 {
        clasher::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<clasher>() {
            self == __other
        } else {
            false
        }
    }
}

impl loader for clasherPtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const clasher = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher };
        let __recv = unsafe { &*__recv_ptr };
        clasher::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<clasherPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl clashingValue {
    pub fn load(&self) -> i64 {
        (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap())
    }

    pub fn clone(&self) -> Arc<GoCell<Option<clashingValue>>> {
        return Arc::new(GoCell::new(Some(clashingValue(Arc::new(GoCell::new(Some(({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } + 1))))))));
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("value into".to_string())))
    }

    pub fn under(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("value under".to_string())))
    }

    pub fn to_arg(&self) -> i64 {
        return { let __tmp_x = (*Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as i64))).lock().unwrap().as_ref().unwrap()); let __tmp_y = 2; __tmp_x + __tmp_y };
    }

    pub fn store(&mut self, n: Arc<GoCell<Option<i64>>>) {
        { let new_val = clashingValue(Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as i64)))); let __new_value = new_val.0.lock().unwrap().take(); *self.0.lock().unwrap() = __new_value; };
    }
}

impl loader for clashingValue {
    fn load(&self) -> i64 {
        clashingValue::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<clashingValue>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct clashingValuePtr(pub Arc<GoCell<Option<clashingValue>>>);

impl std::fmt::Display for clashingValuePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl loader for clashingValuePtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const clashingValue = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clashingValue };
        let __recv = unsafe { &*__recv_ptr };
        clashingValue::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<clashingValuePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl pair__int__string {
    pub fn set(&mut self, a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<String>>>) {
        {
            let __tmp_0 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v });
            *self.first.lock().unwrap() = Some(__tmp_0);
            *self.second.lock().unwrap() = Some(__tmp_1);
        };
    }

    pub fn swap(&self) -> Arc<GoCell<Option<pair__string__int>>> {
        Arc::new(GoCell::new(Some(pair__string__int { first: Arc::new(GoCell::new(Some({ let __selector_holder = self.second.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), second: Arc::new(GoCell::new(Some({ let __selector_holder = self.first.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), ..Default::default() })))
    }

    pub fn key(&self) -> i64 {
        return (*self.first.lock().unwrap().as_ref().unwrap());
    }

    pub fn values(&self) -> (i64, Arc<GoCell<Option<String>>>) {
        return ({ let __arg_value = (*self.first.lock().unwrap().as_ref().unwrap()); __arg_value }, { let __return_value_1 = Arc::new(GoCell::new(Some({ let __selector_holder = self.second.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))); __return_value_1 });
    }

    pub fn has(&self, a: Arc<GoCell<Option<i64>>>) -> bool {
        return { let __tmp_x = (*self.first.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y };
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        let (mut pc, _, _, _) = runtime::caller(0);
        {
            let __recv = runtime::func_for_p_c(pc);
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
            __result
        }
    }
}

impl pair__string__int {
    pub fn set(&mut self, a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<i64>>>) {
        {
            let __tmp_0 = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_1 = ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v });
            *self.first.lock().unwrap() = Some(__tmp_0);
            *self.second.lock().unwrap() = Some(__tmp_1);
        };
    }

    pub fn swap(&self) -> Arc<GoCell<Option<pair__int__string>>> {
        Arc::new(GoCell::new(Some(pair__int__string { first: Arc::new(GoCell::new(Some({ let __selector_holder = self.second.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), second: Arc::new(GoCell::new(Some({ let __selector_holder = self.first.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), ..Default::default() })))
    }

    pub fn key(&self) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({ let __selector_holder = self.first.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    }

    pub fn values(&self) -> (Arc<GoCell<Option<String>>>, i64) {
        return ({ let __return_value_0 = Arc::new(GoCell::new(Some({ let __selector_holder = self.first.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))); __return_value_0 }, { let __arg_value = (*self.second.lock().unwrap().as_ref().unwrap()); __arg_value });
    }

    pub fn has(&self, a: Arc<GoCell<Option<String>>>) -> bool {
        return { let __tmp_x = (*self.first.lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = ({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y };
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        let (mut pc, _, _, _) = runtime::caller(0);
        {
            let __recv = runtime::func_for_p_c(pc);
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
            __result
        }
    }
}

impl stack_ {
    pub fn push(&mut self, n: Arc<GoCell<Option<Vec<i64>>>>) {
        let mut n = Arc::new(GoCell::new((*n.lock().unwrap()).clone()));
        { let new_val = { let __base = self.0.clone(); let __base_guard = __base.lock().unwrap(); let __base_nil = __base_guard.is_none(); let mut __values = __base_guard.as_ref().cloned().unwrap_or_else(Vec::new); std::mem::drop(__base_guard); __values.extend({ let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }.iter().cloned()); Arc::new(GoCell::new(Some(stack_(if __base_nil && __values.is_empty() { Arc::new(GoCell::new(None)) } else { Arc::new(GoCell::new(Some(__values))) })))) }; *self = new_val.lock().unwrap().take().unwrap_or_default(); };
    }

    pub fn pop(&mut self) -> i64 {
        let mut last = Arc::new(GoCell::new(Some({ let __seq_holder = self.0.clone(); let __seq_index = ({ let __tmp_x = ({ let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })));
        { let new_val = stack_(Arc::new(GoCell::new(Some({ let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); let __source_cap = __slice_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __slice_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__slice_guard); let __low = 0; let __high = ({ let __tmp_x = ({ let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64); let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })))); *self = new_val; };
        return { let __v = (*last.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }

    pub fn len(&self) -> i64 {
        return { let __slice_holder = self.0.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64;
    }
}

impl grid {
    pub fn at(&self, i: Arc<GoCell<Option<i64>>>) -> i64 {
        return {
            let __tmp_x = { let __seq_holder = self.0.clone(); let __seq_index = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() };
            let __tmp_y = 10;
            __tmp_x * __tmp_y
        };
    }
}

impl table_ {
    pub fn update(&mut self, k: Arc<GoCell<Option<String>>>) -> i64 {
        { let __map_holder = self.0.clone().clone(); let __key = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
        { let __map = { let __map_holder = self.0.clone().clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }
    }
}

impl buffered {
    pub fn available(&self) -> i64 {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.available()
    }

    pub fn available_buffer(&self) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.available_buffer()
    }

    pub fn bytes(&self) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.bytes()
    }

    pub fn cap(&self) -> i64 {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cap()
    }

    pub fn grow(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.grow(_arg0)
    }

    pub fn len(&self) -> i64 {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.len()
    }

    pub fn next(&self, _arg0: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Vec<u8>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.next(_arg0)
    }

    pub fn peek(&self, _arg0: Arc<GoCell<Option<i64>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.peek(_arg0)
    }

    pub fn read(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read(_arg0)
    }

    pub fn read_byte(&self) -> (u8, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_byte()
    }

    pub fn read_bytes(&self, _arg0: Arc<GoCell<Option<u8>>>) -> (Arc<GoCell<Option<Vec<u8>>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_bytes(_arg0)
    }

    pub fn read_from(&self, _arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Reader + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_from(_arg0)
    }

    pub fn read_rune(&self) -> (i32, i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_rune()
    }

    pub fn read_string(&self, _arg0: Arc<GoCell<Option<u8>>>) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.read_string(_arg0)
    }

    pub fn reset(&self) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.reset()
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.string()
    }

    pub fn truncate(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.truncate(_arg0)
    }

    pub fn unread_byte(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unread_byte()
    }

    pub fn unread_rune(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.unread_rune()
    }

    pub fn write(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write(_arg0)
    }

    pub fn write_byte(&self, _arg0: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_byte(_arg0)
    }

    pub fn write_rune(&self, _arg0: Arc<GoCell<Option<i32>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_rune(_arg0)
    }

    pub fn write_string(&self, _arg0: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_string(_arg0)
    }

    pub fn write_to(&self, _arg0: Arc<GoCell<Option<Box<dyn io::r#mod::Writer + Send + Sync>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.buffer.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_to(_arg0)
    }
}

impl io::r#mod::Writer for buffered {
    fn write(&mut self, p: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        buffered::write(self, p)
    }
    fn __go_clone_box_writer(&self) -> Box<dyn io::r#mod::Writer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn io::r#mod::Writer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_writer(&self, other: &(dyn io::r#mod::Writer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<buffered>() {
            self == __other
        } else {
            false
        }
    }
}

impl deep {
    pub fn address(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.address()
    }

    pub fn base(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.base()
    }

    pub fn blank(&self, _: Arc<GoCell<Option<i64>>>, _: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.blank(_, _)
    }

    pub fn cast(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.cast(n)
    }

    pub fn cleanup(&mut self, what: Arc<GoCell<Option<String>>>) {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cleanup(what)
    }

    pub fn clone(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.clone()
    }

    pub fn each(&mut self, r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.each(r#yield)
    }

    pub fn elsewhere(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.elsewhere()
    }

    pub fn eq(&self, o: Arc<GoCell<Option<r#box>>>) -> bool {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.eq(o)
    }

    pub fn fails(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.fails()
    }

    pub fn field(&self, s: Arc<GoCell<Option<String>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.field(s)
    }

    pub fn go_type(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.go_type()
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.into()
    }

    pub fn is_nil(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.is_nil()
    }

    pub fn itself(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.itself()
    }

    pub fn last(&mut self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.last()
    }

    pub fn load(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn load2(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load2()
    }

    pub fn load_(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load_()
    }

    pub fn r#match(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#match()
    }

    pub fn new(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.new()
    }

    pub fn nil(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nil()
    }

    pub fn raw(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.raw()
    }

    pub fn read(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.read()
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.self_()
    }

    pub fn shadowed(&mut self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.shadowed()
    }

    pub fn store(&mut self, v: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.store(v)
    }

    pub fn through(&mut self) -> Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.through()
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.to_arg()
    }

    pub fn try_into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.try_into()
    }

    pub fn under(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.under(n)
    }

    pub fn unnamed(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unnamed()
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#where()
    }

    pub fn where_value(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.where_value()
    }

    pub fn whole(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.whole()
    }

    pub fn with(&mut self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.embeds_value.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.with(n)
    }
}

impl loader for deep {
    fn load(&self) -> i64 {
        deep::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deep>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct deepPtr(pub Arc<GoCell<Option<deep>>>);

impl std::fmt::Display for deepPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{}", format!("{}", __v)), None => write!(f, "<nil>") }
    }
}

impl loader for deepPtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const deep = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep };
        let __recv = unsafe { &*__recv_ptr };
        deep::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<deepPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl embedsInterface {
    pub fn assert(&self) -> bool {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.assert()
    }

    pub fn clone(&self) -> Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.clone()
    }

    pub fn dynamic(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.dynamic()
    }

    pub fn get(&self) -> i64 {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.get()
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.into()
    }

    pub fn is(&self, _arg0: Arc<GoCell<Option<i64>>>) -> bool {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.is(_arg0)
    }

    pub fn is_nil(&self) -> bool {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.is_nil()
    }

    pub fn load(&self) -> i64 {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.load()
    }

    pub fn method(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.method()
    }

    pub fn receiver(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.receiver()
    }

    pub fn to(&self, _arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.to(_arg0)
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.to_arg()
    }

    pub fn under(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.under()
    }

    pub fn val(&self) -> i64 {
        let embedded = self.clashing.clone();
        let mut embedded_ref = { let __iface = (*embedded.lock().unwrap()).clone(); __iface.expect("runtime error: invalid memory address or nil pointer dereference") };
        embedded_ref.val()
    }
}

impl clashing for embedsInterface {
    fn assert(&self) -> bool {
        embedsInterface::assert(self)
    }
    fn clone(&self) -> Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> {
        embedsInterface::clone(self)
    }
    fn dynamic(&self) -> Arc<GoCell<Option<String>>> {
        embedsInterface::dynamic(self)
    }
    fn get(&self) -> i64 {
        embedsInterface::get(self)
    }
    fn into(&self) -> Arc<GoCell<Option<String>>> {
        embedsInterface::into(self)
    }
    fn is(&self, __arg0: Arc<GoCell<Option<i64>>>) -> bool {
        embedsInterface::is(self, __arg0)
    }
    fn is_nil(&self) -> bool {
        embedsInterface::is_nil(self)
    }
    fn load(&self) -> i64 {
        embedsInterface::load(self)
    }
    fn method(&self) -> Arc<GoCell<Option<String>>> {
        embedsInterface::method(self)
    }
    fn receiver(&self) -> Arc<GoCell<Option<String>>> {
        embedsInterface::receiver(self)
    }
    fn to(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        embedsInterface::to(self, __arg0)
    }
    fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        embedsInterface::to_arg(self)
    }
    fn under(&self) -> Arc<GoCell<Option<String>>> {
        embedsInterface::under(self)
    }
    fn val(&self) -> i64 {
        embedsInterface::val(self)
    }
    fn __go_clone_box_clashing(&self) -> Box<dyn clashing + Send + Sync> {
        Box::new(self.clone()) as Box<dyn clashing + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_clashing(&self, other: &(dyn clashing + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsInterface>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct embedsInterfacePtr(pub Arc<GoCell<Option<embedsInterface>>>);

impl std::fmt::Display for embedsInterfacePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl clashing for embedsInterfacePtr {
    fn assert(&self) -> bool {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::assert(__recv)
    }
    fn clone(&self) -> Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::clone(__recv)
    }
    fn dynamic(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::dynamic(__recv)
    }
    fn get(&self) -> i64 {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::get(__recv)
    }
    fn into(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::into(__recv)
    }
    fn is(&self, __arg0: Arc<GoCell<Option<i64>>>) -> bool {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::is(__recv, __arg0)
    }
    fn is_nil(&self) -> bool {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::is_nil(__recv)
    }
    fn load(&self) -> i64 {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::load(__recv)
    }
    fn method(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::method(__recv)
    }
    fn receiver(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::receiver(__recv)
    }
    fn to(&self, __arg0: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::to(__recv, __arg0)
    }
    fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::to_arg(__recv)
    }
    fn under(&self) -> Arc<GoCell<Option<String>>> {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::under(__recv)
    }
    fn val(&self) -> i64 {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::val(__recv)
    }
    fn __go_clone_box_clashing(&self) -> Box<dyn clashing + Send + Sync> {
        Box::new(self.clone()) as Box<dyn clashing + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_clashing(&self, other: &(dyn clashing + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsInterfacePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl loader for embedsInterface {
    fn load(&self) -> i64 {
        embedsInterface::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsInterface>() {
            self == __other
        } else {
            false
        }
    }
}

impl loader for embedsInterfacePtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const embedsInterface = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface };
        let __recv = unsafe { &*__recv_ptr };
        embedsInterface::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsInterfacePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl embedsPointer {
    pub fn address(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.address()
    }

    pub fn base(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.base()
    }

    pub fn blank(&self, _: Arc<GoCell<Option<i64>>>, _: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.blank(_, _)
    }

    pub fn cast(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.cast(n)
    }

    pub fn cleanup(&mut self, what: Arc<GoCell<Option<String>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cleanup(what)
    }

    pub fn clone(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.clone()
    }

    pub fn each(&mut self, r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.each(r#yield)
    }

    pub fn elsewhere(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.elsewhere()
    }

    pub fn eq(&self, o: Arc<GoCell<Option<r#box>>>) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.eq(o)
    }

    pub fn fails(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.fails()
    }

    pub fn field(&self, s: Arc<GoCell<Option<String>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.field(s)
    }

    pub fn go_type(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.go_type()
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.into()
    }

    pub fn is_nil(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.is_nil()
    }

    pub fn itself(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.itself()
    }

    pub fn last(&mut self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.last()
    }

    pub fn load(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn load2(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load2()
    }

    pub fn load_(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load_()
    }

    pub fn r#match(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#match()
    }

    pub fn new(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.new()
    }

    pub fn nil(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nil()
    }

    pub fn raw(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.raw()
    }

    pub fn read(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.read()
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.self_()
    }

    pub fn shadowed(&mut self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.shadowed()
    }

    pub fn store(&mut self, v: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.store(v)
    }

    pub fn through(&mut self) -> Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.through()
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.to_arg()
    }

    pub fn try_into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.try_into()
    }

    pub fn under(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.under(n)
    }

    pub fn unnamed(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unnamed()
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#where()
    }

    pub fn where_value(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.where_value()
    }

    pub fn whole(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.whole()
    }

    pub fn with(&mut self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.with(n)
    }
}

impl loader for embedsPointer {
    fn load(&self) -> i64 {
        embedsPointer::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsPointer>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct embedsPointerPtr(pub Arc<GoCell<Option<embedsPointer>>>);

impl std::fmt::Display for embedsPointerPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl loader for embedsPointerPtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const embedsPointer = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsPointer };
        let __recv = unsafe { &*__recv_ptr };
        embedsPointer::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsPointerPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl embedsValue {
    pub fn address(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.address()
    }

    pub fn base(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.base()
    }

    pub fn blank(&self, _: Arc<GoCell<Option<i64>>>, _: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.blank(_, _)
    }

    pub fn cast(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.cast(n)
    }

    pub fn cleanup(&mut self, what: Arc<GoCell<Option<String>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cleanup(what)
    }

    pub fn clone(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.clone()
    }

    pub fn each(&mut self, r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.each(r#yield)
    }

    pub fn elsewhere(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.elsewhere()
    }

    pub fn eq(&self, o: Arc<GoCell<Option<r#box>>>) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.eq(o)
    }

    pub fn fails(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.fails()
    }

    pub fn field(&self, s: Arc<GoCell<Option<String>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.field(s)
    }

    pub fn go_type(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.go_type()
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.into()
    }

    pub fn is_nil(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.is_nil()
    }

    pub fn itself(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.itself()
    }

    pub fn last(&mut self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.last()
    }

    pub fn load(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn load2(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load2()
    }

    pub fn load_(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load_()
    }

    pub fn r#match(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#match()
    }

    pub fn new(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.new()
    }

    pub fn nil(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nil()
    }

    pub fn raw(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.raw()
    }

    pub fn read(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.read()
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.self_()
    }

    pub fn shadowed(&mut self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.shadowed()
    }

    pub fn store(&mut self, v: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.store(v)
    }

    pub fn through(&mut self) -> Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.through()
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.to_arg()
    }

    pub fn try_into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.try_into()
    }

    pub fn under(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.under(n)
    }

    pub fn unnamed(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unnamed()
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#where()
    }

    pub fn where_value(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.where_value()
    }

    pub fn whole(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.whole()
    }

    pub fn with(&mut self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.with(n)
    }

    pub fn cap(&self) -> i64 {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cap()
    }

    pub fn grow(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.grow(_arg0)
    }

    pub fn len(&self) -> i64 {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.len()
    }

    pub fn reset(&self) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.reset()
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.string()
    }

    pub fn write(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write(_arg0)
    }

    pub fn write_byte(&self, _arg0: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_byte(_arg0)
    }

    pub fn write_rune(&self, _arg0: Arc<GoCell<Option<i32>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_rune(_arg0)
    }

    pub fn write_string(&self, _arg0: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_string(_arg0)
    }
}

impl loader for embedsValue {
    fn load(&self) -> i64 {
        embedsValue::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsValue>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct embedsValuePtr(pub Arc<GoCell<Option<embedsValue>>>);

impl std::fmt::Display for embedsValuePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{}", __v.__go_pointer_text()), None => write!(f, "<nil>") }
    }
}

impl loader for embedsValuePtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const embedsValue = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsValue };
        let __recv = unsafe { &*__recv_ptr };
        embedsValue::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => __v.__go_pointer_text(), None => "<nil>".to_string() }
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsValuePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn between() -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("between".to_string())))
}

pub fn made(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<r#box>>> {
    println!("{} {}", format!("{}", "made".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })))
}

pub fn argument(n: Arc<GoCell<Option<i64>>>) -> i64 {
    println!("{} {}", format!("{}", "argument".to_string()), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    return { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn nil_receiver(what: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let what_defer_captured = what.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __v = (*what_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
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

fn main() {
    go_install_panic_exit();
    ::bytes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut b = Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(3))), ..Default::default() })));
    let mut copied = Arc::new(GoCell::new(Some({ let __v = (*b.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    { let __recv = b.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(4)))); __result };
    { let new_val = r#box { value: Arc::new(GoCell::new(Some({ let __tmp_x = (*{ let __field = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y }))), ..Default::default() }; *b.lock().unwrap() = Some(new_val); };
    { let __go_print_arg_1 = { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load(); __result }; let __go_print_arg_2 = { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.read(); __result }; let __go_print_arg_3 = { let __recv = copied.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load(); __result }; let __go_print_arg_4 = between(); let __go_print_value = println!("{} {} {} {} {}", format!("{}", __go_print_arg_1), format!("{}", __go_print_arg_2), format!("{}", __go_print_arg_3), format!("{}", (*{ let __field = (*copied.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*__go_print_arg_4.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    println!("{} {} {} {} {} {} {} {}", format!("{}", (*(*{ let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.clone(); __result }.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_r_box_into(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_r_box_try_into(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_r_box_raw(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.cast(Arc::new(GoCell::new(Some(1)))); __result }), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.base(); __result }), format!("{}", __go_nil_recv_r_box_is_nil(b.clone())), format!("{}", (*(*{ let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.whole(); __result }.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", {
        let __recv = { let __recv = b.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.with(Arc::new(GoCell::new(Some(11)))); __result };
        let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box };
        let __result = unsafe { &*__recv_ptr }.load();
        __result
    }), format!("{}", (*__go_nil_recv_r_box_load_(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_r_box_r_match(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __left = { let __recv = b.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.self_(); __result };
        let __right = b.clone();
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right) || { let __left_id = __left.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.value) as *const () as usize); let __right_id = __right.lock().unwrap().as_ref().map(|__v| Arc::as_ptr(&__v.value) as *const () as usize); __left_id.is_some() && __left_id == __right_id };
        __eq
    }), format!("{}", (*__go_nil_recv_r_box_new(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_r_box_nil(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_r_box_go_type(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.eq(Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(11))), ..Default::default() })))); __result }), format!("{}", __go_nil_recv_r_box_field(b.clone(), Arc::new(GoCell::new(Some("four".to_string()))))), format!("{}", __go_nil_recv_r_box_itself(b.clone())), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.under(Arc::new(GoCell::new(Some(1)))); __result }), format!("{}", (*__go_nil_recv_r_box_to_arg(b.clone()).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {} {} {}", format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.aliased(); __result }), format!("{}", (*__go_nil_recv_r_box_unnamed(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_r_box_blank(b.clone(), Arc::new(GoCell::new(Some(1))), Arc::new(GoCell::new(Some("".to_string())))).lock().unwrap().as_ref().unwrap())), format!("{}", __go_nil_recv_r_box_is_nil(Arc::new(GoCell::new(None::<r#box>)))), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load(); __result }), format!("{}", ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }).read()));
    let mut c: Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(clasherPtr(Arc::new(GoCell::new(Some(clasher { n: Arc::new(GoCell::new(Some(5))), ..Default::default() }))).clone())) as Box<dyn clashing + Send + Sync>)));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.is(Arc::new(GoCell::new(Some(5)))); __result }), format!("{}", (*{ let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.to(Arc::new(GoCell::new(Some("to".to_string())))); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(); __result }), format!("{}", (*{ let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.method(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.receiver(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.assert(); __result }), format!("{}", {
        let __recv = { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.clone(); __result };
        let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
        let __result = __recv.get();
        __result
    }), format!("{}", (*{ let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.into(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.val(); __result }), format!("{}", (*{ let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.dynamic(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }), format!("{}", { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.is_nil(); __result }), format!("{}", { let __nil_result = (*c.lock().unwrap()).is_none(); __nil_result }), format!("{}", (*{ let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.under(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.to_arg(); __result }.lock().unwrap().as_ref().unwrap())));
    {
        let (mut same, mut ok) = ({
        let val = c.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn clashing + Send + Sync>::__go_as_any(any_val.as_ref()).downcast_ref::<clasherPtr>() {
                (typed_val.0.clone(), true)
            } else {
                (Arc::new(GoCell::new(None::<clasher>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<clasher>)), false)
        }
    });;
        if ok && { let __left_wrapper = clasherPtr(same.clone()); let __left_opt: Option<&(dyn clashing + Send + Sync)> = Some(&__left_wrapper as &(dyn clashing + Send + Sync)); let __right_value = { let __holder = c.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn clashing + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (Some(__left), Some(__right)) => __left.__go_eq_clashing(__right), _ => false }; __eq } {
            println!("{} {} {} {}", format!("{}", "asserted".to_string()), format!("{}", { let __recv = same.clone(); let __recv_ptr: *const clasher = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher }; let __result = unsafe { &*__recv_ptr }.is(Arc::new(GoCell::new(Some(5)))); __result }), format!("{}", { let __recv = (*c.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }), format!("{}", { let __recv = same.clone(); let __recv_ptr: *const clasher = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const clasher }; let __result = unsafe { &*__recv_ptr }.load(); __result }));;
        }
    }
    let mut v = Arc::new(GoCell::new(Some(clashingValue(Arc::new(GoCell::new(Some(8 as i64)))))));
    { let __recv = v.clone(); let __recv_ptr: *mut clashingValue = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut clashingValue }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(9)))); __result };
    { let __go_print_arg_5 = clashingValue::load(&{ let __recv_value = (*v.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }); let __go_print_arg_6 = clashingValue::clone(&{ let __recv_value = (*v.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }); let __go_print_arg_7 = clashingValue::into(&{ let __recv_value = (*v.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }); let __go_print_arg_8 = clashingValue::under(&{ let __recv_value = (*v.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }); let __go_print_arg_9 = clashingValue::to_arg(&{ let __recv_value = (*v.lock().unwrap().as_ref().unwrap()).clone(); __recv_value }); let __go_print_value = println!("{} {} {} {} {} {}", format!("{}", __go_print_arg_5), format!("{}", { let __v = (*__go_print_arg_6.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_7.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_8.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_9)); __go_print_value };
    let mut p = Arc::new(GoCell::new(Some(pair__string__int { first: Arc::new(GoCell::new(Some(String::new()))), second: Arc::new(GoCell::new(Some(0))) })));
    { let __recv = p.clone(); let __recv_ptr: *mut pair__string__int = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut pair__string__int }; let __result = unsafe { &mut *__recv_ptr }.set(Arc::new(GoCell::new(Some("one".to_string()))), Arc::new(GoCell::new(Some(1)))); __result };
    let mut swapped = { let __recv = p.clone(); let __recv_ptr: *const pair__string__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__string__int }; let __result = unsafe { &*__recv_ptr }.swap(); __result };
    let (mut k, mut w) = { let __recv = swapped.clone(); let __recv_ptr: *const pair__int__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__int__string }; let __result = unsafe { &*__recv_ptr }.values(); __result };
    println!("{} {} {} {} {} {} {}", format!("{}", (*{ let __recv = p.clone(); let __recv_ptr: *const pair__string__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__string__int }; let __result = unsafe { &*__recv_ptr }.key(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = p.clone(); let __recv_ptr: *const pair__string__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__string__int }; let __result = unsafe { &*__recv_ptr }.has(Arc::new(GoCell::new(Some("one".to_string())))); __result }), format!("{}", { let __recv = p.clone(); let __recv_ptr: *const pair__string__int = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__string__int }; let __result = unsafe { &*__recv_ptr }.has(Arc::new(GoCell::new(Some("two".to_string())))); __result }), format!("{}", k), format!("{}", { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __recv = swapped.clone(); let __recv_ptr: *const pair__int__string = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const pair__int__string }; let __result = unsafe { &*__recv_ptr }.key(); __result }), format!("{}", pairMethods {  }));
    let mut s: Arc<GoCell<Option<stack_>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = s.clone(); let __recv_ptr: *mut stack_ = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut stack_ }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some(vec![1, 2, 3])))); __result };
    { let __recv = s.clone(); let __recv_ptr: *mut stack_ = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut stack_ }; let __result = unsafe { &mut *__recv_ptr }.push(Arc::new(GoCell::new(Some(vec![])))); __result };
    println!("{} {} {} {}", format!("{}", { let __recv = s.clone(); let __recv_ptr: *mut stack_ = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut stack_ }; let __result = unsafe { &mut *__recv_ptr }.pop(); __result }), format!("{}", { let __recv = s.clone(); let __recv_ptr: *const stack_ = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const stack_ }; let __result = unsafe { &*__recv_ptr }.len(); __result }), format!("{}", { let __slice_holder = { let __named_slice = s.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }), format!("{}", format_slice(&{ let __named_slice = s.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice })));
    let mut g = Arc::new(GoCell::new(Some(grid(Arc::new(GoCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    { let __go_print_arg_10 = { let __recv = g.clone(); let __recv_ptr: *const grid = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const grid }; let __result = unsafe { &*__recv_ptr }.at(Arc::new(GoCell::new(Some(2)))); __result }; let __go_print_arg_11 = {
    let __recv = (Arc::new(GoCell::new(Some(grid(Arc::new(GoCell::new(Some([9i64, 0, 0, 0]))))))));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).at(
        Arc::new(GoCell::new(Some(0))),
    );
    __result
}; let __go_print_value = println!("{} {} {}", format!("{}", __go_print_arg_10), format!("{}", { let __seq_holder = { let __named_array = (*g.lock().unwrap().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (2) as usize; let __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }), format!("{}", __go_print_arg_11)); __go_print_value };
    let mut t = Arc::new(GoCell::new(Some(table_(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([]))))))));
    { let __recv = t.clone(); let __recv_ptr: *mut table_ = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut table_ }; let __result = unsafe { &mut *__recv_ptr }.update(Arc::new(GoCell::new(Some("a".to_string())))); __result };
    println!("{} {}", format!("{}", { let __recv = t.clone(); let __recv_ptr: *mut table_ = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut table_ }; let __result = unsafe { &mut *__recv_ptr }.update(Arc::new(GoCell::new(Some("a".to_string())))); __result }), format!("{}", format_map(&{ let __named_map = t.lock().unwrap().as_ref().map(|__named| __named.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_map })));
    let mut chain = Arc::new(GoCell::new(Some(r#box {
        value: Arc::new(GoCell::new(Some(1))),
        next: Arc::new(GoCell::new(Some(r#box {
            value: Arc::new(GoCell::new(Some(2))),
            next: Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(3))), ..Default::default() }))).clone(),
            ..Default::default()
        }))).clone(),
        ..Default::default()
    })));
    println!("{} {}", format!("{}", {
        let __recv = { let __recv = chain.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.last(); __result };
        let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box };
        let __result = unsafe { &*__recv_ptr }.load();
        __result
    }), format!("{}", (*{ let __field = (*chain.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    let mut __rf_done_1: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    __go_nil_recv_r_box_each(chain.clone(), Arc::new(GoCell::new(Some(Arc::new(move |__rf_param_1_0: Arc<GoCell<Option<i64>>>, __rf_param_1_1: Arc<GoCell<Option<r#box>>>| -> bool {
        let (mut i, mut each) = ({ let __tuple_value = { let __owned = __rf_param_1_0.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }; __tuple_value }, __rf_param_1_1.clone());
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x == __tmp_y } {
        return false;
    }
        println!("{} {}", format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __recv = each.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load(); __result }));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>))));
    if { let __v = (*__rf_done_1.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return;
    }
    let mut add = { let __recv = chain.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.through(); __result };
    let mut add = Arc::new(GoCell::new(GoFuncValue::go_func_value(&add)));
    { let __go_print_arg_12 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = add.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_arg_13 = {
    let __f: Arc<dyn Fn() -> i64 + Send + Sync> = add.lock().unwrap().as_ref().unwrap().clone();
    (__f)(

    )
}; let __go_print_arg_14 = { let __recv = chain.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.address(); __result }; let __go_print_arg_15 = __go_nil_recv_r_box_shadowed(chain.clone()); let __go_print_value = println!("{} {} {} {} {}", format!("{}", __go_print_arg_12), format!("{}", __go_print_arg_13), format!("{}", (*{ let __field = (*chain.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", __go_print_arg_14), format!("{}", __go_print_arg_15)); __go_print_value };
    let mut ep = Arc::new(GoCell::new(Some(embedsPointer { r#box: chain.clone(), name: Arc::new(GoCell::new(Some("ep".to_string()))), ..Default::default() })));
    let mut ev = {
        let __owner = Arc::new(GoCell::new(Some(embedsValue { r#box: Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(20))), ..Default::default() }))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().r#box.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    { let __recv = ev.clone(); let __recv_ptr: *mut embedsValue = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut embedsValue }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(1)))); __result };
    let __mutex_guard_source_1791 = (*ev.lock().unwrap().as_ref().unwrap()).mutex.clone(); let __mutex_guard_1791 = __mutex_guard_source_1791.guard();
    { let __recv = ev.clone(); let __recv_ptr: *mut embedsValue = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut embedsValue }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some("built".to_string())))); __result };
    std::mem::drop(__mutex_guard_1791);
    let mut d = Arc::new(GoCell::new(Some(deep { embeds_value: ev.clone(), ..Default::default() })));
    { let __recv = (*(*d.lock().unwrap().as_mut().unwrap()).embeds_value.lock().unwrap().as_mut().unwrap()).r#box.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(2)))); __result };
    { let __recv = d.clone(); let __recv_ptr: *mut deep = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut deep }; let __result = unsafe { &mut *__recv_ptr }.write_byte(Arc::new(GoCell::new(Some(('!' as u8) as u8)))); __result };
    println!("{} {} {} {} {} {}", format!("{}", { let __recv = ep.clone(); let __recv_ptr: *const embedsPointer = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsPointer }; let __result = unsafe { &*__recv_ptr }.load(); __result }), format!("{}", { let __recv = ev.clone(); let __recv_ptr: *const embedsValue = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsValue }; let __result = unsafe { &*__recv_ptr }.load(); __result }), format!("{}", { let __recv = d.clone(); let __recv_ptr: *const deep = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep }; let __result = unsafe { &*__recv_ptr }.load(); __result }), format!("{}", (*{ let __recv = d.clone(); let __recv_ptr: *const deep = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep }; let __result = unsafe { &*__recv_ptr }.string(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __recv = d.clone(); let __recv_ptr: *const deep = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep }; let __result = unsafe { &*__recv_ptr }.read(); __result }), format!("{}", { let __recv = d.clone(); let __recv_ptr: *const deep = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const deep }; let __result = unsafe { &*__recv_ptr }.len(); __result }));
    let mut ei = Arc::new(GoCell::new(Some(embedsInterface { clashing: { let __iface_value = c.lock().unwrap().clone(); Arc::new(GoCell::new(__iface_value)) }, ..Default::default() })));
    println!("{} {} {}", format!("{}", { let __recv = ei.clone(); let __recv_ptr: *const embedsInterface = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface }; let __result = unsafe { &*__recv_ptr }.get(); __result }), format!("{}", {
        let __recv = { let __recv = ei.clone(); let __recv_ptr: *const embedsInterface = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface }; let __result = unsafe { &*__recv_ptr }.clone(); __result };
        let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
        let __result = __recv.get();
        __result
    }), format!("{}", { let __recv = ei.clone(); let __recv_ptr: *const embedsInterface = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embedsInterface }; let __result = unsafe { &*__recv_ptr }.is_nil(); __result }));
    { let __range_values = vec![
    Arc::new(GoCell::new(Some(Box::new(boxPtr(b.clone())) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = ep.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new(embedsPointerPtr(ep.clone().clone())) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new(embedsValuePtr(ev.clone())) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = d.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new(deepPtr(d.clone().clone())) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = ei.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new(clashingValuePtr(v.clone().clone())) as Box<dyn loader + Send + Sync>))),
    Arc::new(GoCell::new(Some(Box::new(embedsPointerPtr({
        let __owner = Arc::new(GoCell::new(Some(embedsPointer { r#box: b.clone(), name: Arc::new(GoCell::new(Some("".to_string()))), ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().r#box.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    }.clone())) as Box<dyn loader + Send + Sync>))),
]; for l in __range_values.iter() {
        print!("{}{}", format!("{}", { let __recv = (*l.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }), format!("{}", " ".to_string()));
    } }
    println!();
    let mut unnamed = Arc::new(GoCell::new(Some(AnonymousStruct1 { r#box: b.clone(), builder: Arc::new(GoCell::new(Some(strings::builder::Builder { ..Default::default() }))).clone() })));
    { let __recv = unnamed.clone(); let __recv_ptr: *mut AnonymousStruct1 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut AnonymousStruct1 }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some("unnamed".to_string())))); __result };
    println!("{} {} {}", format!("{}", (*unnamed.lock().unwrap().as_ref().unwrap()).load()), format!("{}", (*unnamed.lock().unwrap().as_ref().unwrap()).len()), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = unnamed.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }) as Box<dyn loader + Send + Sync>)));
        let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
        let __result = __recv.load();
        __result
    }));
    type local = AnonymousStruct2;
    println!("{} {}", format!("{}", {
        let __recv = local { r#box: b.clone(), ..Default::default() };
        let __result = __recv.load();
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(Box::new(local { r#box: b.clone(), ..Default::default() }) as Box<dyn loader + Send + Sync>)));
        let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
        let __result = __recv.load();
        __result
    }));
    type boxMethods = AnonymousStruct2;
    println!("{} {}", format!("{}", {
        let __recv = boxMethods { r#box: b.clone(), ..Default::default() };
        let __result = __recv.load();
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(Box::new(boxMethods { r#box: b.clone(), ..Default::default() }) as Box<dyn loader + Send + Sync>)));
        let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
        let __result = __recv.load();
        __result
    }));
    let mut buf = Arc::new(GoCell::new(Some(buffered {
        buffer: bytes::new_buffer_string(Arc::new(GoCell::new(Some("text".to_string())))).clone(),
        ..Default::default()
    })));
    { let __recv = buf.clone(); let __recv_ptr: *mut buffered = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut buffered }; let __result = unsafe { &mut *__recv_ptr }.write_string(Arc::new(GoCell::new(Some(" more".to_string())))); __result };
    { let __s = format!(" {}", 1); (*buf.lock().unwrap().as_mut().unwrap()).write(Arc::new(GoCell::new(Some::<Vec<u8>>(Vec::from(__s.into_bytes()))))) };
    { let __go_print_arg_16 = { let __recv = buf.clone(); let __recv_ptr: *const buffered = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const buffered }; let __result = unsafe { &*__recv_ptr }.len(); __result }; let __go_print_value = println!("{} {}", format!("{}", { let __v = (*buf.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", __go_print_arg_16)); __go_print_value };
    let (mut load, mut store) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __recv = b.clone(); Arc::new(move || -> i64 { let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; unsafe { &mut *__recv_ptr }.load() }) as Arc<dyn Fn() -> i64 + Send + Sync> }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __recv = b.clone(); Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| { let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; unsafe { &mut *__recv_ptr }.store(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))); __tuple_value });
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = store.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(1)))
        )
    };
    println!("{} {}", format!("{}", {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = load.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }), format!("{}", { let __tmp_x = (*{ let __field = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 12; __tmp_x == __tmp_y }));
    let mut read = Arc::new(GoCell::new(Some({ let mut __recv = { let __v = (*b.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; Arc::new(move || -> i64 { let mut __recv = __recv.clone(); __recv.read() }) as Arc<dyn Fn() -> i64 + Send + Sync> })));
    { let __recv = b.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(100)))); __result };
    println!("{} {}", format!("{}", {
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = read.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.read(); __result }));
    let b_closure_clone = b.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let b_defer_captured = b_closure_clone.clone(); __defer_stack.push(Box::new(move || {
        { let __recv = b_defer_captured.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(1000)))); __result };
    }));
        let mut __go_call_arg_1 = { let __recv = b_closure_clone.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load(); __result };
    let __go_call_arg_1_defer_captured = __go_call_arg_1.clone(); __defer_stack.push(Box::new(move || {
        println!("{} {}", format!("{}", "deferred".to_string()), format!("{}", __go_call_arg_1_defer_captured));
    }));
        { let __recv = b_closure_clone.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(1)))); __result };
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
    let mut wait = WaitGroup::new();
    wait.add(1);
    let b_thread = b.clone(); let wait_thread = wait.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wait_defer_captured = wait_thread.clone(); __defer_stack.push(Box::new(move || {
        wait_defer_captured.done();
    }));;
        { let __recv = b_thread.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(1)))); __result };;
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
;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    wait.wait();
    println!("{}", format!("{}", (*{ let __field = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    println!("{}", format!("{}", {
        let __recv = made(Arc::new(GoCell::new(Some(1))));
        let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box };
        let __result = unsafe { &*__recv_ptr }.cast(
            Arc::new(GoCell::new(Some(argument(Arc::new(GoCell::new(Some(2))))))),
        );
        __result
    }));
    if { let __tmp_x = {
        let __recv = (Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(1))), ..Default::default() }))));
        let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box };
        let __result = unsafe { &*__recv_ptr }.load();
        __result
    }; let __tmp_y = 2; __tmp_x == __tmp_y } && { let __tmp_x = {
        let __recv = (r#box { value: Arc::new(GoCell::new(Some(3))), ..Default::default() });
        let __result = __recv.read();
        __result
    }; let __tmp_y = 3; __tmp_x == __tmp_y } {
        println!("{}", format!("{}", "literals".to_string()));
    }
    { let _switch_val = {
    let __recv = (Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(4))), ..Default::default() }))));
    let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box };
    let __result = unsafe { &*__recv_ptr }.load();
    __result
};
    if _switch_val == (8) {
            println!("{}", format!("{}", "switched".to_string()));
        }
    }
    println!("{} {}", format!("{}", { let __text = match { let __recv = b.clone(); let __recv_ptr = go_hint_receiver_mut(&__recv); let __result = unsafe { &mut *__recv_ptr }.fails(); __result }.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", (*{ let __field = (*b.lock().unwrap().as_ref().unwrap()).value.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", (*__go_nil_recv_r_box_r_where(b.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.where_value(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_pair__string__int_r_where(p.clone()).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", other(b.clone())), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.elsewhere(); __result }), format!("{}", { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load2(); __result }));
    let mut none: Arc<GoCell<Option<r#box>>> = Arc::new(GoCell::new(None));
    let mut nothing: Arc<GoCell<Option<Box<dyn clashing + Send + Sync>>>> = Arc::new(GoCell::new(None));
    let none_closure_clone = none.clone(); nil_receiver(
        Arc::new(GoCell::new(Some("pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = none_closure_clone.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let none_closure_clone = none.clone(); nil_receiver(
        Arc::new(GoCell::new(Some("value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = none_closure_clone.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.read(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let nothing_closure_clone = nothing.clone(); nil_receiver(
        Arc::new(GoCell::new(Some("interface".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = (*nothing_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let nothing_closure_clone = nothing.clone(); nil_receiver(Arc::new(GoCell::new(Some("method value".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = (*{ let __field = (*nothing_closure_clone.lock().unwrap().as_ref().unwrap()).load.clone(); __field }.lock().unwrap().as_ref().unwrap());
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let none_closure_clone = none.clone(); nil_receiver(Arc::new(GoCell::new(Some("bound value".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = (*{ let __field = (*none_closure_clone.lock().unwrap().as_ref().unwrap()).read.clone(); __field }.lock().unwrap().as_ref().unwrap());
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    nil_receiver(
        Arc::new(GoCell::new(Some("embedded".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        {
            let __recv = embedsPointer { r#box: Default::default(), name: Arc::new(GoCell::new(Some(String::new()))) };
            let __result = __recv.load();
            __result
        };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn __go_nil_recv_r_box_blank(_: Arc<GoCell<Option<r#box>>>, _: Arc<GoCell<Option<i64>>>, _: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("blank".to_string())))
}

pub fn __go_nil_recv_r_box_each(mut b: Arc<GoCell<Option<r#box>>>, r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>>>>) {
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __nil_result = (*b.lock().unwrap()).is_some(); __nil_result } {
        if !{
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync> = r#yield.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                b.clone()
            )
        } {
        return;
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let new_val = (*b.lock().unwrap().as_ref().unwrap()).next.clone(); b = new_val; };
    }
}

pub fn __go_nil_recv_r_box_field(b: Arc<GoCell<Option<r#box>>>, s: Arc<GoCell<Option<String>>>) -> i64 {
    ({ let __len = (*s.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64
}

pub fn __go_nil_recv_r_box_go_type(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("go_type".to_string())))
}

pub fn __go_nil_recv_r_box_into(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("into".to_string())))
}

pub fn __go_nil_recv_r_box_is_nil(b: Arc<GoCell<Option<r#box>>>) -> bool {
    return { let __nil_result = (*b.lock().unwrap()).is_none(); __nil_result };
}

pub fn __go_nil_recv_r_box_itself(b: Arc<GoCell<Option<r#box>>>) -> i64 {
    7
}

pub fn __go_nil_recv_r_box_load_(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("load_".to_string())))
}

pub fn __go_nil_recv_r_box_r_match(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("match".to_string())))
}

pub fn __go_nil_recv_r_box_new(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("new".to_string())))
}

pub fn __go_nil_recv_r_box_nil(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("nil".to_string())))
}

pub fn __go_nil_recv_r_box_raw(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("raw".to_string())))
}

pub fn __go_nil_recv_r_box_shadowed(mut b: Arc<GoCell<Option<r#box>>>) -> i64 {
    {
        let mut b = Arc::new(GoCell::new(Some(r#box { value: Arc::new(GoCell::new(Some(9))), ..Default::default() })));
        { let __recv = b.clone(); let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut r#box }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(1)))); __result };
        {
        let mut b = { let __recv = b.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.clone(); __result };;
        if { let __nil_result = (*b.lock().unwrap()).is_some(); __nil_result } {
            return (*(*b.lock().unwrap().as_ref().unwrap()).value.lock().unwrap().as_ref().unwrap());;
        }
    }
    }
    0
}

pub fn __go_nil_recv_r_box_to_arg(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("to_arg".to_string())))
}

pub fn __go_nil_recv_r_box_try_into(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("try_into".to_string())))
}

pub fn __go_nil_recv_r_box_unnamed(__recv: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("unnamed".to_string())))
}

pub fn __go_nil_recv_r_box_r_where(b: Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<String>>> {
    let (mut pc, _, mut line, _) = runtime::caller(0);
    Arc::new(GoCell::new(Some(format!("{}{}{}", format!("{}", (*{
        let __recv = runtime::func_for_p_c(pc);
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
        __result
    }.lock().unwrap().as_ref().unwrap())), format!("{}", " ".to_string()), format!("{}", line)))))
}

pub fn __go_nil_recv_clasher_assert(c: Arc<GoCell<Option<clasher>>>) -> bool {
    true
}

pub fn __go_nil_recv_clasher_dynamic(c: Arc<GoCell<Option<clasher>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("dynamic".to_string())))
}

pub fn __go_nil_recv_clasher_into(c: Arc<GoCell<Option<clasher>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("into".to_string())))
}

pub fn __go_nil_recv_clasher_is_nil(c: Arc<GoCell<Option<clasher>>>) -> bool {
    return { let __nil_result = (*c.lock().unwrap()).is_none(); __nil_result };
}

pub fn __go_nil_recv_clasher_method(c: Arc<GoCell<Option<clasher>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("method".to_string())))
}

pub fn __go_nil_recv_clasher_receiver(c: Arc<GoCell<Option<clasher>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("receiver".to_string())))
}

pub fn __go_nil_recv_clasher_to(c: Arc<GoCell<Option<clasher>>>, s: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "!".to_string()))));
}

pub fn __go_nil_recv_clasher_to_arg(c: Arc<GoCell<Option<clasher>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("to_arg".to_string())))
}

pub fn __go_nil_recv_clasher_under(c: Arc<GoCell<Option<clasher>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("under".to_string())))
}

pub fn __go_nil_recv_pair__int__string_r_where(p: Arc<GoCell<Option<pair__int__string>>>) -> Arc<GoCell<Option<String>>> {
    let (mut pc, _, _, _) = runtime::caller(0);
    {
        let __recv = runtime::func_for_p_c(pc);
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
        __result
    }
}

pub fn __go_nil_recv_pair__string__int_r_where(p: Arc<GoCell<Option<pair__string__int>>>) -> Arc<GoCell<Option<String>>> {
    let (mut pc, _, _, _) = runtime::caller(0);
    {
        let __recv = runtime::func_for_p_c(pc);
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
        __result
    }
}

#[derive(Clone, Default)]
pub struct AnonymousStruct1 {
    pub r#box: Arc<GoCell<Option<r#box>>>,
    pub builder: Arc<GoCell<Option<strings::builder::Builder>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.r#box.clone();
        let __go_clone_1_0 = self.builder.clone();
        Self {
            r#box: __go_clone_0_0,
            builder: __go_clone_1_0,
        }
    }
}

impl AnonymousStruct1 {
    pub fn address(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.address()
    }

    pub fn base(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.base()
    }

    pub fn blank(&self, _: Arc<GoCell<Option<i64>>>, _: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.blank(_, _)
    }

    pub fn cast(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.cast(n)
    }

    pub fn cleanup(&mut self, what: Arc<GoCell<Option<String>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cleanup(what)
    }

    pub fn clone(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.clone()
    }

    pub fn each(&mut self, r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.each(r#yield)
    }

    pub fn elsewhere(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.elsewhere()
    }

    pub fn eq(&self, o: Arc<GoCell<Option<r#box>>>) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.eq(o)
    }

    pub fn fails(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.fails()
    }

    pub fn field(&self, s: Arc<GoCell<Option<String>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.field(s)
    }

    pub fn go_type(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.go_type()
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.into()
    }

    pub fn is_nil(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.is_nil()
    }

    pub fn itself(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.itself()
    }

    pub fn last(&mut self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.last()
    }

    pub fn load(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn load2(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load2()
    }

    pub fn load_(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load_()
    }

    pub fn r#match(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#match()
    }

    pub fn new(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.new()
    }

    pub fn nil(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nil()
    }

    pub fn raw(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.raw()
    }

    pub fn read(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.read()
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.self_()
    }

    pub fn shadowed(&mut self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.shadowed()
    }

    pub fn store(&mut self, v: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.store(v)
    }

    pub fn through(&mut self) -> Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.through()
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.to_arg()
    }

    pub fn try_into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.try_into()
    }

    pub fn under(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.under(n)
    }

    pub fn unnamed(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unnamed()
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#where()
    }

    pub fn where_value(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.where_value()
    }

    pub fn whole(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.whole()
    }

    pub fn with(&mut self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.with(n)
    }

    pub fn cap(&self) -> i64 {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cap()
    }

    pub fn grow(&self, _arg0: Arc<GoCell<Option<i64>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.grow(_arg0)
    }

    pub fn len(&self) -> i64 {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.len()
    }

    pub fn reset(&self) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.reset()
    }

    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.string()
    }

    pub fn write(&self, _arg0: Arc<GoCell<Option<Vec<u8>>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write(_arg0)
    }

    pub fn write_byte(&self, _arg0: Arc<GoCell<Option<u8>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_byte(_arg0)
    }

    pub fn write_rune(&self, _arg0: Arc<GoCell<Option<i32>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_rune(_arg0)
    }

    pub fn write_string(&self, _arg0: Arc<GoCell<Option<String>>>) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let embedded = self.builder.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.write_string(_arg0)
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.r#box.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", { let __guard = self.builder.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct2 {
    pub r#box: Arc<GoCell<Option<r#box>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.r#box.clone();
        Self {
            r#box: __go_clone_0_0,
        }
    }
}

impl AnonymousStruct2 {
    pub fn address(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.address()
    }

    pub fn base(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.base()
    }

    pub fn blank(&self, _: Arc<GoCell<Option<i64>>>, _: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.blank(_, _)
    }

    pub fn cast(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.cast(n)
    }

    pub fn cleanup(&mut self, what: Arc<GoCell<Option<String>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.cleanup(what)
    }

    pub fn clone(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.clone()
    }

    pub fn each(&mut self, r#yield: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<r#box>>>) -> bool + Send + Sync>>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.each(r#yield)
    }

    pub fn elsewhere(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.elsewhere()
    }

    pub fn eq(&self, o: Arc<GoCell<Option<r#box>>>) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.eq(o)
    }

    pub fn fails(&mut self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.fails()
    }

    pub fn field(&self, s: Arc<GoCell<Option<String>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.field(s)
    }

    pub fn go_type(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.go_type()
    }

    pub fn into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.into()
    }

    pub fn is_nil(&self) -> bool {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.is_nil()
    }

    pub fn itself(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.itself()
    }

    pub fn last(&mut self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.last()
    }

    pub fn load(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn load2(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load2()
    }

    pub fn load_(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load_()
    }

    pub fn r#match(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#match()
    }

    pub fn new(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.new()
    }

    pub fn nil(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.nil()
    }

    pub fn raw(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.raw()
    }

    pub fn read(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.read()
    }

    pub fn self_(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.self_()
    }

    pub fn shadowed(&mut self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.shadowed()
    }

    pub fn store(&mut self, v: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.store(v)
    }

    pub fn through(&mut self) -> Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.through()
    }

    pub fn to_arg(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.to_arg()
    }

    pub fn try_into(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.try_into()
    }

    pub fn under(&self, n: Arc<GoCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.under(n)
    }

    pub fn unnamed(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.unnamed()
    }

    pub fn r#where(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.r#where()
    }

    pub fn where_value(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.where_value()
    }

    pub fn whole(&self) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.whole()
    }

    pub fn with(&mut self, n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<r#box>>> {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let __recv_ptr = go_hint_receiver_mut(&embedded);
        let embedded_ref = unsafe { &mut *__recv_ptr };
        embedded_ref.with(n)
    }
}


impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.r#box.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl GoValueClone for r#box {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for clasher {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for pairMethods {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for pair__string__int {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for pair__int__string {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for embedsPointer {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for embedsValue {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for deep {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for embedsInterface {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}


impl GoValueClone for buffered {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
