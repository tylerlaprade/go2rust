#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
mod other;
use other::*;

use std::fmt::{Formatter};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
/// Holder instantiated with a hoisted local type copies its field.
#[derive(Default)]
pub struct Holder<T: Any + 'static> {
    pub v: Rc<RefCell<Option<T>>>,
}

impl<T: Any + GoTypeParamFieldClone + 'static> Holder<T> {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = <T as GoTypeParamFieldClone>::go_type_param_field_clone(&self.v);
        Self {
            v: __go_clone_0_0,
        }
    }
}

impl<T: Any + 'static> Clone for Holder<T> {
    fn clone(&self) -> Self {
        Self {
            v: self.v.clone(),
        }
    }
}

impl<T: Any + 'static> std::fmt::Display for Holder<T> where T: std::fmt::Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


/// double's parameter shares its name with a type main declares, which is
/// hoisted: the binding is renamed so it doesn't shadow the tuple struct.
pub fn double(w_local: Rc<RefCell<Option<i64>>>) -> i64 {
    (*w_local.borrow().as_ref().unwrap()) * 2
}

fn main() {
    go_install_panic_exit();
    
    let mut small: Rc<RefCell<Option<w_>>> = Rc::new(RefCell::new(Some(w_(Rc::new(RefCell::new(Some(2 as i64)))))));
    println!("{} {}", format!("{}", { let __v = (*small.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", double(Rc::new(RefCell::new(Some({ let __arg_value = (*(*small.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as i64; __arg_value }))))));
    type Base = Rc<RefCell<Option<i64>>>;
    
    
    let mut c: Rc<RefCell<Option<Count>>> = Rc::new(RefCell::new(Some(Count(Rc::new(RefCell::new(Some(3 as i64)))))));
    let mut n: Rc<RefCell<Option<Name>>> = Rc::new(RefCell::new(Some(Name(Rc::new(RefCell::new(Some("ann".to_string())))))));
    let mut x: Rc<RefCell<Option<Box<dyn Any>>>> = Rc::new(RefCell::new(Some(Box::new((*c.borrow().as_ref().unwrap()).clone()) as Box<dyn Any>)));
    print!("{} {} {} {} {}\n", Count(Rc::new(RefCell::new(Some(((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + 1))))), match x.borrow().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }, { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v }, "main.Name", ((*(*n.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()).len());
    let mut h = Rc::new(RefCell::new(Some(Holder::<Count> { v: Rc::new(RefCell::new(Some({ let __arg_holder = c.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })));
    let mut h2 = { let __owned = h.borrow().as_ref().unwrap().__go_value_clone(); Rc::new(RefCell::new(Some(__owned))) };
    { let new_val = Count(Rc::new(RefCell::new(Some(9 as i64)))); *(*h2.borrow().as_ref().unwrap()).v.borrow_mut() = Some(new_val); };
    println!("{} {}", format!("{}", (*(*h.borrow().as_ref().unwrap()).v.borrow().as_ref().unwrap()).clone()), format!("{}", (*(*h2.borrow().as_ref().unwrap()).v.borrow().as_ref().unwrap()).clone()));
    report();
}

#[derive(Debug)]
pub struct w_(pub Rc<RefCell<Option<i64>>>);

impl Clone for w_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        w_(Rc::new(RefCell::new(__value)))
    }
}

impl Default for w_ {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for w_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for w_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for w_ {
    fn eq(&self, other: &i64) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialOrd for w_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for w_ {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.borrow().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<w_> for i64 {
    fn eq(&self, other: &w_) -> bool {
        *self == *other.0.borrow().as_ref().unwrap()
    }
}

impl PartialOrd<w_> for i64 {
    fn partial_cmp(&self, other: &w_) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.borrow().as_ref().unwrap())
    }
}

impl std::ops::Add for w_ {
    type Output = w_;
    fn add(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for w_ {
    type Output = w_;
    fn add(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<w_> for i64 {
    type Output = w_;
    fn add(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(self + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for w_ {
    type Output = w_;
    fn sub(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for w_ {
    type Output = w_;
    fn sub(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<w_> for i64 {
    type Output = w_;
    fn sub(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(self - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for w_ {
    type Output = w_;
    fn mul(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for w_ {
    type Output = w_;
    fn mul(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<w_> for i64 {
    type Output = w_;
    fn mul(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(self * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div for w_ {
    type Output = w_;
    fn div(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(i64::wrapping_div(*self.0.borrow().as_ref().unwrap(), *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for w_ {
    type Output = w_;
    fn div(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(i64::wrapping_div(*self.0.borrow().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<w_> for i64 {
    type Output = w_;
    fn div(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(i64::wrapping_div(self, *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for w_ {
    type Output = w_;
    fn neg(self) -> w_ {
        w_(Rc::new(RefCell::new(Some(-*self.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for w_ {
    type Output = w_;
    fn rem(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(i64::wrapping_rem(*self.0.borrow().as_ref().unwrap(), *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for w_ {
    type Output = w_;
    fn rem(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(i64::wrapping_rem(*self.0.borrow().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<w_> for i64 {
    type Output = w_;
    fn rem(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(i64::wrapping_rem(self, *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for w_ {
    type Output = w_;
    fn bitand(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for w_ {
    type Output = w_;
    fn bitand(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<w_> for i64 {
    type Output = w_;
    fn bitand(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(self & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for w_ {
    type Output = w_;
    fn bitor(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for w_ {
    type Output = w_;
    fn bitor(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<w_> for i64 {
    type Output = w_;
    fn bitor(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(self | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for w_ {
    type Output = w_;
    fn bitxor(self, other: Self) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for w_ {
    type Output = w_;
    fn bitxor(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<w_> for i64 {
    type Output = w_;
    fn bitxor(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some(self ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Not for w_ {
    type Output = w_;
    fn not(self) -> w_ {
        w_(Rc::new(RefCell::new(Some(!*self.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for w_ {
    type Output = w_;
    fn shl(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for w_ {
    type Output = w_;
    fn shl(self, other: i32) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for w_ {
    type Output = w_;
    fn shl(self, other: i8) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for w_ {
    type Output = w_;
    fn shl(self, other: i16) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for w_ {
    type Output = w_;
    fn shl(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for w_ {
    type Output = w_;
    fn shl(self, other: u32) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for w_ {
    type Output = w_;
    fn shl(self, other: u8) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for w_ {
    type Output = w_;
    fn shl(self, other: u16) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for w_ {
    type Output = w_;
    fn shl(self, other: u64) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for w_ {
    type Output = w_;
    fn shl(self, other: usize) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for w_ {
    type Output = w_;
    fn shr(self, other: w_) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for w_ {
    type Output = w_;
    fn shr(self, other: i32) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for w_ {
    type Output = w_;
    fn shr(self, other: i8) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for w_ {
    type Output = w_;
    fn shr(self, other: i16) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for w_ {
    type Output = w_;
    fn shr(self, other: i64) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for w_ {
    type Output = w_;
    fn shr(self, other: u32) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for w_ {
    type Output = w_;
    fn shr(self, other: u8) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for w_ {
    type Output = w_;
    fn shr(self, other: u16) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for w_ {
    type Output = w_;
    fn shr(self, other: u64) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for w_ {
    type Output = w_;
    fn shr(self, other: usize) -> w_ {
        w_(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for w_ {}

impl Ord for w_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Count(pub Rc<RefCell<Option<i64>>>);

impl Clone for Count {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        Count(Rc::new(RefCell::new(__value)))
    }
}

impl Default for Count {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for Count {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for Count {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for Count {
    fn eq(&self, other: &i64) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Count {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for Count {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.borrow().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Count> for i64 {
    fn eq(&self, other: &Count) -> bool {
        *self == *other.0.borrow().as_ref().unwrap()
    }
}

impl PartialOrd<Count> for i64 {
    fn partial_cmp(&self, other: &Count) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.borrow().as_ref().unwrap())
    }
}

impl std::ops::Add for Count {
    type Output = Count;
    fn add(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for Count {
    type Output = Count;
    fn add(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Count> for i64 {
    type Output = Count;
    fn add(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(self + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Count {
    type Output = Count;
    fn sub(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for Count {
    type Output = Count;
    fn sub(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Count> for i64 {
    type Output = Count;
    fn sub(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(self - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Count {
    type Output = Count;
    fn mul(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for Count {
    type Output = Count;
    fn mul(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Count> for i64 {
    type Output = Count;
    fn mul(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(self * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Count {
    type Output = Count;
    fn div(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(i64::wrapping_div(*self.0.borrow().as_ref().unwrap(), *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for Count {
    type Output = Count;
    fn div(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(i64::wrapping_div(*self.0.borrow().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Count> for i64 {
    type Output = Count;
    fn div(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(i64::wrapping_div(self, *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Count {
    type Output = Count;
    fn neg(self) -> Count {
        Count(Rc::new(RefCell::new(Some(-*self.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Count {
    type Output = Count;
    fn rem(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(i64::wrapping_rem(*self.0.borrow().as_ref().unwrap(), *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for Count {
    type Output = Count;
    fn rem(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(i64::wrapping_rem(*self.0.borrow().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Count> for i64 {
    type Output = Count;
    fn rem(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(i64::wrapping_rem(self, *other.0.borrow().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Count {
    type Output = Count;
    fn bitand(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for Count {
    type Output = Count;
    fn bitand(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Count> for i64 {
    type Output = Count;
    fn bitand(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(self & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Count {
    type Output = Count;
    fn bitor(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for Count {
    type Output = Count;
    fn bitor(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Count> for i64 {
    type Output = Count;
    fn bitor(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(self | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Count {
    type Output = Count;
    fn bitxor(self, other: Self) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for Count {
    type Output = Count;
    fn bitxor(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Count> for i64 {
    type Output = Count;
    fn bitxor(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some(self ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Count {
    type Output = Count;
    fn not(self) -> Count {
        Count(Rc::new(RefCell::new(Some(!*self.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Count {
    type Output = Count;
    fn shl(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Count {
    type Output = Count;
    fn shl(self, other: i32) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Count {
    type Output = Count;
    fn shl(self, other: i8) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Count {
    type Output = Count;
    fn shl(self, other: i16) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Count {
    type Output = Count;
    fn shl(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Count {
    type Output = Count;
    fn shl(self, other: u32) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Count {
    type Output = Count;
    fn shl(self, other: u8) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Count {
    type Output = Count;
    fn shl(self, other: u16) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Count {
    type Output = Count;
    fn shl(self, other: u64) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Count {
    type Output = Count;
    fn shl(self, other: usize) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Count {
    type Output = Count;
    fn shr(self, other: Count) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Count {
    type Output = Count;
    fn shr(self, other: i32) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Count {
    type Output = Count;
    fn shr(self, other: i8) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Count {
    type Output = Count;
    fn shr(self, other: i16) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Count {
    type Output = Count;
    fn shr(self, other: i64) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Count {
    type Output = Count;
    fn shr(self, other: u32) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Count {
    type Output = Count;
    fn shr(self, other: u8) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Count {
    type Output = Count;
    fn shr(self, other: u16) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Count {
    type Output = Count;
    fn shr(self, other: u64) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Count {
    type Output = Count;
    fn shr(self, other: usize) -> Count {
        Count(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Count {}

impl Ord for Count {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Name(pub Rc<RefCell<Option<String>>>);

impl Clone for Name {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        Name(Rc::new(RefCell::new(__value)))
    }
}

impl Default for Name {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for Name {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for Name {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for Name {}

impl Ord for Name {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for Name {
    fn eq(&self, other: &String) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        self.0.borrow().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for Name {
    type Output = Name;
    fn add(self, other: Self) -> Name {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other.0.borrow().as_ref().unwrap());
        Name(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for Name {
    type Output = Name;
    fn add(self, other: String) -> Name {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        Name(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for Name {
    type Output = Name;
    fn add(self, other: &str) -> Name {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        Name(Rc::new(RefCell::new(Some(__joined))))
    }
}


impl<T: Any + GoTypeParamFieldClone + 'static> GoValueClone for Holder<T> {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}

impl<T: Any + GoTypeParamFieldClone + 'static> GoTypeParamFieldClone for Holder<T> {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Rc<RefCell<Option<Self>>>) -> Rc<RefCell<Option<Self>>> {
        let __guard = field.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}


impl GoValueClone for w_ {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for w_ {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Rc<RefCell<Option<Self>>>) -> Rc<RefCell<Option<Self>>> {
        let __guard = field.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for Count {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for Count {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Rc<RefCell<Option<Self>>>) -> Rc<RefCell<Option<Self>>> {
        let __guard = field.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}

impl GoValueClone for Name {
    fn go_value_clone(&self) -> Self { self.clone() }
}

impl GoTypeParamFieldClone for Name {
    const GO_COPY_KEEPS_HANDLE: bool = false;
    fn go_type_param_field_clone(field: &Rc<RefCell<Option<Self>>>) -> Rc<RefCell<Option<Self>>> {
        let __guard = field.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.go_value_clone())))
    }
}