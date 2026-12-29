#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
use go2rust_stdlib_stubs::*;
mod pairs;
use pairs::*;

use std::collections::BTreeMap;
use std::fmt::{Formatter};

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
pub const READ: u8 = 1 << 0;
pub const WRITE: u8 = 1 << 1;
pub const RUN: u8 = 1 << 2;
pub const ALL: u8 = (READ as u8 | WRITE as u8) as u8 | RUN as u8;


pub const K_B: i64 = 1 << (10 * (0 + 1));
pub const M_B: i64 = 1 << (10 * (1 + 1));


pub const LIMIT: i64 = 60 * 60 * 24;
pub const TIMEOUT: i64 = (3 as i64 * time::HOUR) as i64 + (30 as i64 * time::MINUTE) as i64;
pub const HALF: i64 = LIMIT / 2;
pub const REST: i64 = LIMIT % 7;
pub const BIG: i64 = 1 << 62;
pub const HUGE: u128 = 1 << 100;
pub const FROM_HUGE: u128 = HUGE >> 98;
pub const LOW: i16 = -5;
pub const LOWER: i16 = (LOW as i16 * 2 as i16) as i16 - 1 as i16;
pub const MASK: u16 = ((0xff00 as u16) & ! (0x0f00 as u16));
pub const INVERSE: u16 = !MASK;
pub const RATIO: f64 = 3.5;
pub const THIRD: i64 = 10 / 3;
pub const LETTER: i32 = ('a' as i32) + 2;
pub const DIGIT: u8 = 55;
pub const SHIFTED: i32 = ((1 as i32) << (constants_computed_as_go_computes_them_sizes::BITS as i32));
pub const PAGES: u32 = constants_computed_as_go_computes_them_sizes::PAGE as u32 * 3 as u32;
pub const COUNT: u64 = 2;
pub const WIDE: i64 = 4 << (!(0 as usize) >> 63);
pub const NARROW: i64 = 1 << (5_000_000_000 / 1_000_000_000 + 1);


#[derive(Debug)]
pub struct Flags(pub Arc<GoCell<Option<u8>>>);

impl Clone for Flags {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Flags(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Flags {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Flags {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.string().lock().unwrap().as_ref().unwrap()))
    }
}

impl PartialEq for Flags {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u8> for Flags {
    fn eq(&self, other: &u8) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Flags {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u8> for Flags {
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Flags> for u8 {
    fn eq(&self, other: &Flags) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Flags> for u8 {
    fn partial_cmp(&self, other: &Flags) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Flags {
    type Output = Flags;
    fn add(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u8> for Flags {
    type Output = Flags;
    fn add(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Flags> for u8 {
    type Output = Flags;
    fn add(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Flags {
    type Output = Flags;
    fn sub(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u8> for Flags {
    type Output = Flags;
    fn sub(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Flags> for u8 {
    type Output = Flags;
    fn sub(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Flags {
    type Output = Flags;
    fn mul(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u8> for Flags {
    type Output = Flags;
    fn mul(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Flags> for u8 {
    type Output = Flags;
    fn mul(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Flags {
    type Output = Flags;
    fn div(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u8> for Flags {
    type Output = Flags;
    fn div(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Flags> for u8 {
    type Output = Flags;
    fn div(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self / *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Flags {
    type Output = Flags;
    fn rem(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u8> for Flags {
    type Output = Flags;
    fn rem(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Flags> for u8 {
    type Output = Flags;
    fn rem(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self % *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Flags {
    type Output = Flags;
    fn bitand(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u8> for Flags {
    type Output = Flags;
    fn bitand(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Flags> for u8 {
    type Output = Flags;
    fn bitand(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Flags {
    type Output = Flags;
    fn bitor(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u8> for Flags {
    type Output = Flags;
    fn bitor(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Flags> for u8 {
    type Output = Flags;
    fn bitor(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Flags {
    type Output = Flags;
    fn bitxor(self, other: Self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u8> for Flags {
    type Output = Flags;
    fn bitxor(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Flags> for u8 {
    type Output = Flags;
    fn bitxor(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Flags {
    type Output = Flags;
    fn not(self) -> Flags {
        Flags(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Flags {
    type Output = Flags;
    fn shl(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Flags {
    type Output = Flags;
    fn shl(self, other: i32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Flags {
    type Output = Flags;
    fn shl(self, other: i8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Flags {
    type Output = Flags;
    fn shl(self, other: i16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Flags {
    type Output = Flags;
    fn shl(self, other: i64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Flags {
    type Output = Flags;
    fn shl(self, other: u32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Flags {
    type Output = Flags;
    fn shl(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Flags {
    type Output = Flags;
    fn shl(self, other: u16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Flags {
    type Output = Flags;
    fn shl(self, other: u64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Flags {
    type Output = Flags;
    fn shl(self, other: usize) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Flags {
    type Output = Flags;
    fn shr(self, other: Flags) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Flags {
    type Output = Flags;
    fn shr(self, other: i32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Flags {
    type Output = Flags;
    fn shr(self, other: i8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Flags {
    type Output = Flags;
    fn shr(self, other: i16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Flags {
    type Output = Flags;
    fn shr(self, other: i64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Flags {
    type Output = Flags;
    fn shr(self, other: u32) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Flags {
    type Output = Flags;
    fn shr(self, other: u8) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Flags {
    type Output = Flags;
    fn shr(self, other: u16) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Flags {
    type Output = Flags;
    fn shr(self, other: u64) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Flags {
    type Output = Flags;
    fn shr(self, other: usize) -> Flags {
        Flags(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Flags {}

impl Ord for Flags {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct Level(pub Arc<GoCell<Option<i16>>>);

impl Clone for Level {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        Level(Arc::new(GoCell::new(__value)))
    }
}

impl Default for Level {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for Level {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for Level {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i16> for Level {
    fn eq(&self, other: &i16) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Level {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i16> for Level {
    fn partial_cmp(&self, other: &i16) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Level> for i16 {
    fn eq(&self, other: &Level) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<Level> for i16 {
    fn partial_cmp(&self, other: &Level) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for Level {
    type Output = Level;
    fn add(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i16> for Level {
    type Output = Level;
    fn add(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Level> for i16 {
    type Output = Level;
    fn add(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Level {
    type Output = Level;
    fn sub(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i16> for Level {
    type Output = Level;
    fn sub(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Level> for i16 {
    type Output = Level;
    fn sub(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Level {
    type Output = Level;
    fn mul(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i16> for Level {
    type Output = Level;
    fn mul(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Level> for i16 {
    type Output = Level;
    fn mul(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Level {
    type Output = Level;
    fn div(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(i16::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i16> for Level {
    type Output = Level;
    fn div(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(i16::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<Level> for i16 {
    type Output = Level;
    fn div(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(i16::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for Level {
    type Output = Level;
    fn neg(self) -> Level {
        Level(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Level {
    type Output = Level;
    fn rem(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(i16::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i16> for Level {
    type Output = Level;
    fn rem(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(i16::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<Level> for i16 {
    type Output = Level;
    fn rem(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(i16::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for Level {
    type Output = Level;
    fn bitand(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i16> for Level {
    type Output = Level;
    fn bitand(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Level> for i16 {
    type Output = Level;
    fn bitand(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Level {
    type Output = Level;
    fn bitor(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i16> for Level {
    type Output = Level;
    fn bitor(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Level> for i16 {
    type Output = Level;
    fn bitor(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Level {
    type Output = Level;
    fn bitxor(self, other: Self) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i16> for Level {
    type Output = Level;
    fn bitxor(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Level> for i16 {
    type Output = Level;
    fn bitxor(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Level {
    type Output = Level;
    fn not(self) -> Level {
        Level(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Level {
    type Output = Level;
    fn shl(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Level {
    type Output = Level;
    fn shl(self, other: i32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Level {
    type Output = Level;
    fn shl(self, other: i8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Level {
    type Output = Level;
    fn shl(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Level {
    type Output = Level;
    fn shl(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Level {
    type Output = Level;
    fn shl(self, other: u32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Level {
    type Output = Level;
    fn shl(self, other: u8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Level {
    type Output = Level;
    fn shl(self, other: u16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Level {
    type Output = Level;
    fn shl(self, other: u64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Level {
    type Output = Level;
    fn shl(self, other: usize) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Level {
    type Output = Level;
    fn shr(self, other: Level) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Level {
    type Output = Level;
    fn shr(self, other: i32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Level {
    type Output = Level;
    fn shr(self, other: i8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Level {
    type Output = Level;
    fn shr(self, other: i16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Level {
    type Output = Level;
    fn shr(self, other: i64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Level {
    type Output = Level;
    fn shr(self, other: u32) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Level {
    type Output = Level;
    fn shr(self, other: u8) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Level {
    type Output = Level;
    fn shr(self, other: u16) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Level {
    type Output = Level;
    fn shr(self, other: u64) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Level {
    type Output = Level;
    fn shr(self, other: usize) -> Level {
        Level(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Level {}

impl Ord for Level {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


impl Flags {
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}", { let __go_format_args = [{ let __go_format_arg = Box::new({ let __v = Arc::new(GoCell::new(Some({ let __named_value = (*self.0.lock().unwrap().as_ref().unwrap()); __named_value } as u8))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "Flags(%03b)".to_string(); go_sprintf(&__go_format, &__go_format_args, false) }))))
    }
}

pub fn kind(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __type_name = match v.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })))))
}

pub fn double(d: Arc<GoCell<Option<time::r#mod::Duration_>>>) -> Arc<GoCell<Option<time::r#mod::Duration_>>> {
    return Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(({ let __named_value = (*{ let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } * 2))))))));
}

pub fn small(b: Arc<GoCell<Option<i8>>>, w: Arc<GoCell<Option<u64>>>) -> (i8, u64) {
    return ({ let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }, { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v });
}

pub fn classify(n: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    { let _switch_val = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v };
    if _switch_val == (172800) {
            return Arc::new(GoCell::new(Some("two days".to_string())));
        } else if _switch_val == (16) || _switch_val == (-3) {
            return Arc::new(GoCell::new(Some("sixteen or minus three".to_string())));
        } else if _switch_val == (32) {
            return Arc::new(GoCell::new(Some("thirty-two".to_string())));
        }
    }
    Arc::new(GoCell::new(Some("other".to_string())))
}

pub fn weekday(d: Arc<GoCell<Option<time::r#mod::Duration_>>>) -> Arc<GoCell<Option<String>>> {
    { let _switch_val = ({ let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v });
    if _switch_val == (time::r#mod::Duration_(Arc::new(GoCell::new(Some((24 as i64 * time::HOUR) as i64))))) {
            return Arc::new(GoCell::new(Some("a day".to_string())));
        } else if _switch_val == (time::r#mod::Duration_(Arc::new(GoCell::new(Some((7 * 24 as i64 * time::HOUR) as i64))))) {
            return Arc::new(GoCell::new(Some("a week".to_string())));
        }
    }
    Arc::new(GoCell::new(Some("other".to_string())))
}

pub fn generic__int8(v: Arc<GoCell<Option<i8>>>) -> i8 {
    return { let __tmp_x = { let __tmp_x = { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __tmp_x = 3; let __tmp_y = 4; __tmp_x * __tmp_y } as i8; __tmp_x + __tmp_y }; let __tmp_y = 1 as i8; __tmp_x - __tmp_y };
}

pub fn generic__time__duration(v: Arc<GoCell<Option<time::r#mod::Duration_>>>) -> Arc<GoCell<Option<time::r#mod::Duration_>>> {
    return Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((({ let __named_value = (*{ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } + (3 * 4)) - 1))))))));
}

fn main() {
    go_install_panic_exit();
    ::constants_computed_as_go_computes_them_sizes::__go_init_all();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::math::__go_init_all();
    ::math_bits::__go_init_all();
    ::time::__go_init_all();

    println!("{} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", Flags(Arc::new(GoCell::new(Some(READ as u8))))), format!("{}", Flags(Arc::new(GoCell::new(Some(WRITE as u8))))), format!("{}", Flags(Arc::new(GoCell::new(Some(RUN as u8))))), format!("{}", Flags(Arc::new(GoCell::new(Some(ALL as u8))))), format!("{}", K_B), format!("{}", M_B), format!("{}", LIMIT), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(TIMEOUT as i64))))), format!("{}", HALF), format!("{}", REST), format!("{}", 4611686018427387904i64), format!("{}", FROM_HUGE));
    println!("{} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", LOW), format!("{}", LOWER), format!("{}", MASK), format!("{}", INVERSE), { let __text = go_float_string((RATIO) as f64, false); __text }, format!("{}", THIRD), format!("{}", LETTER), format!("{}", DIGIT), format!("{}", SHIFTED), format!("{}", PAGES), format!("{}", WIDE), format!("{}", NARROW));
    let mut a = Arc::new(GoCell::new(Some(3600i64)));
    let mut b = Arc::new(GoCell::new(Some(1048576i64)));
    let mut c = Arc::new(GoCell::new(Some(2i64)));
    let mut d = Arc::new(GoCell::new(Some(9i64)));
    let mut e = Arc::new(GoCell::new(Some(2i64)));
    let mut f = Arc::new(GoCell::new(Some((-86400i64))));
    let mut g = Arc::new(GoCell::new(Some((-86401i64))));
    let mut h = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(((7 * 24 as i64 * time::HOUR) as i64 - time::SECOND) as i64)))))));
    let mut i = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(((5 as i64) * time::SECOND) as i64)))))));
    let mut j = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(-time::MINUTE as i64)))))));
    let mut k = Arc::new(GoCell::new(Some(9i64)));
    let mut l = Arc::new(GoCell::new(Some(16i64)));
    let mut m = Arc::new(GoCell::new(Some(8i64)));
    let mut n = Arc::new(GoCell::new(Some(true)));
    let mut o = Arc::new(GoCell::new(Some(5i64)));
    let mut p = Arc::new(GoCell::new(Some(9223372036854775806i64)));
    let mut q = Arc::new(GoCell::new(Some((-9223372036854775807i64))));
    let mut r = Arc::new(GoCell::new(Some((-3i64))));
    let mut s = Arc::new(GoCell::new(Some((-1i64))));
    let mut t = Arc::new(GoCell::new(Some(4i64)));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*d.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*e.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*f.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*g.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*h.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*l.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*o.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*q.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*t.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut u8: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some({ let __tmp_x = 255; let __tmp_y = 5; __tmp_x - __tmp_y } as u8)));
    let mut u8s: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(((1 as u8) << (7 as u8)) as u8)));
    let mut i8: Arc<GoCell<Option<i8>>> = Arc::new(GoCell::new(Some({ let __tmp_x = -(100); let __tmp_y = 28; __tmp_x - __tmp_y } as i8)));
    let mut i32: Arc<GoCell<Option<i32>>> = Arc::new(GoCell::new(Some(((math::MAX_INT32 as i32) - (1 as i32)) as i32)));
    let mut u32: Arc<GoCell<Option<u32>>> = Arc::new(GoCell::new(Some((((1 as u64) << (32 as u64)) - (1 as u64)) as u32)));
    let mut u64: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some((((1 as u128) << (64 as u128)) - (1 as u128)) as u64)));
    let mut u64b: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some({ let __tmp_x = math::MAX_UINT64; let __tmp_y = 5; __tmp_x - __tmp_y } as u64)));
    let mut f64: Arc<GoCell<Option<f64>>> = Arc::new(GoCell::new(Some(12.0)));
    let mut third: Arc<GoCell<Option<f64>>> = Arc::new(GoCell::new(Some(3.0)));
    let mut r32: Arc<GoCell<Option<i32>>> = Arc::new(GoCell::new(Some(({ let __tmp_x = { let __tmp_x = ('z' as i32); let __tmp_y = ('a' as i32); __tmp_x - __tmp_y }; let __tmp_y = 1; __tmp_x + __tmp_y }) as i32)));
    let mut by: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(({ let __tmp_x = { let __tmp_x = ('a' as i32); let __tmp_y = ('b' as i32); __tmp_x + __tmp_y }; let __tmp_y = ('a' as i32); __tmp_x - __tmp_y }) as u8)));
    let mut up: Arc<GoCell<Option<usize>>> = Arc::new(GoCell::new(Some({ let __tmp_x = 4; let __tmp_y = 8; __tmp_x * __tmp_y } as usize)));
    let mut fl: Arc<GoCell<Option<Flags>>> = Arc::new(GoCell::new(Some(Flags(Arc::new(GoCell::new(Some((READ as u8 | 4 as u8) as u8)))))));
    let mut no = Arc::new(GoCell::new(Some(Flags(Arc::new(GoCell::new(Some(!READ as u8)))))));
    let mut none: Arc<GoCell<Option<Flags>>> = Arc::new(GoCell::new(Some(Flags(Arc::new(GoCell::new(Some((ALL as u8 &^ ALL as u8) as u8)))))));
    let mut gone = Arc::new(GoCell::new(Some(0i64)));
    let mut far: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(((256 as u16) >> (4 as u16)) as u8)));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", { let __v = (*u8.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*u8s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*i8.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*i32.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*u32.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*u64.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*u64b.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __text = go_float_string(({ let __v = (*f64.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, { let __text = go_float_string(({ let __v = (*third.lock().unwrap().as_ref().unwrap()).clone(); __v }) as f64, false); __text }, format!("{}", { let __v = (*r32.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*by.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*up.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*fl.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*no.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*none.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*gone.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*far.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(3600i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(1099511627776i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::SECOND) as i64))))) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<Flags>("main.Flags", |__value| { let __typed = __value.downcast_ref::<Flags>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<Flags>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<Flags>().expect("registered interface equality type mismatch"); __right.downcast_ref::<Flags>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(Flags(Arc::new(GoCell::new(Some((READ as u8 | WRITE as u8) as u8))))) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(98i32) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(12i8) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(32768u16) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some({ go_register_any_runtime_type::<constants_computed_as_go_computes_them_sizes::r#mod::Size>("sizes.Size", |__value| { let __typed = __value.downcast_ref::<constants_computed_as_go_computes_them_sizes::r#mod::Size>().expect("registered interface formatter type mismatch"); format!("{}", __typed) }, |__value| { let __typed = __value.downcast_ref::<constants_computed_as_go_computes_them_sizes::r#mod::Size>().expect("registered interface clone type mismatch"); Box::new(__typed.clone()) as Box<dyn Any + Send + Sync> }, None, Some(|__left, __right| { let __l = __left.downcast_ref::<constants_computed_as_go_computes_them_sizes::r#mod::Size>().expect("registered interface equality type mismatch"); __right.downcast_ref::<constants_computed_as_go_computes_them_sizes::r#mod::Size>().map_or(false, |__r| (&GoAnyEqProbe(__l, __r)).go_any_eq_probe()) })); Box::new(constants_computed_as_go_computes_them_sizes::r#mod::Size(Arc::new(GoCell::new(Some((constants_computed_as_go_computes_them_sizes::PAGE as u32 / 2 as u32) as u32))))) as Box<dyn Any + Send + Sync> })))).lock().unwrap().as_ref().unwrap())), format!("{}", (*kind(Arc::new(GoCell::new(Some(Box::new(16i64) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {} {}", format!("{}", (*double(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((90 as i64 * time::SECOND) as i64)))))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*double(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((time::SECOND / 4 as i64) as i64)))))))).lock().unwrap().as_ref().unwrap())), { let __text = go_float_string(({
        let __recv = ({ let __tmp_x = time::r#mod::Duration_(Arc::new(GoCell::new(Some(2 as i64)))); let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some(time::HOUR as i64)))); __tmp_x * __tmp_y });
        let __result = __recv.minutes();
        __result
    }) as f64, false); __text }, format!("{}", (*{
        let __recv = (Flags(Arc::new(GoCell::new(Some((READ as u8 | RUN as u8))))));
        let __result = __recv.string();
        __result
    }.lock().unwrap().as_ref().unwrap())));
    let (mut __go_mv_1_0, mut __go_mv_1_1) = small(
        Arc::new(GoCell::new(Some({ let __tmp_x = 5; let __tmp_y = -(3); __tmp_x * __tmp_y } as i8))),
        Arc::new(GoCell::new(Some(((1 as u64) << (constants_computed_as_go_computes_them_sizes::BITS as u64)) as u64)))
    );
    println!("{} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1));
    println!("{} {} {} {} {}", format!("{}", (*Arc::new(GoCell::new(Some((((3 * time::SECOND as i64))) as i64))).lock().unwrap().as_ref().unwrap())), { let __text = go_float_string(((*Arc::new(GoCell::new(Some((((time::SECOND as i64 / time::MILLISECOND as i64))) as f64))).lock().unwrap().as_ref().unwrap())) as f64, false); __text }, format!("{}", (*Arc::new(GoCell::new(Some((({ let __tmp_x = LIMIT; let __tmp_y = 2; __tmp_x * __tmp_y })) as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", (*Arc::new(GoCell::new(Some((({ let __tmp_x = 2; let __tmp_y = 3; __tmp_x * __tmp_y })) as u8))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = Level(Arc::new(GoCell::new(Some(((4 * 5)) as i16)))); let __tmp_y = Level(Arc::new(GoCell::new(Some(LOW as i16)))); __tmp_x + __tmp_y }));
    let mut x = Arc::new(GoCell::new(Some(7i64)));
    let mut w = Arc::new(GoCell::new(Some(Flags(Arc::new(GoCell::new(Some(WRITE as u8)))))));
    let mut y = Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(({ let __v = (*x.lock().unwrap().as_ref().unwrap()); __v }) as i64)))))));
    println!("{} {} {} {} {} {} {} {} {} {}", format!("{}", { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 6; __tmp_x + __tmp_y }), format!("{}", { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 5; __tmp_x * __tmp_y }), format!("{}", { let __tmp_x = 200; let __tmp_y = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }), format!("{}", { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = ({ let __tmp_x = 1; let __tmp_y = 1; __tmp_x + __tmp_y }); __tmp_x << __tmp_y }), format!("{}", { let __tmp_x = { let __shift_x = 1i64; let __shift_c = (({ let __v = (*x.lock().unwrap().as_ref().unwrap()); __v })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }; let __tmp_y = 3; __tmp_x + __tmp_y }), format!("{}", { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 8; __tmp_x < __tmp_y }), format!("{}", { let __tmp_x = 9; let __tmp_y = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x > __tmp_y }), format!("{}", { let __tmp_x = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x & __tmp_y }), format!("{}", { let __tmp_x = -6; let __tmp_y = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y }), format!("{}", { let __tmp_x = { let __tmp_x = 2; let __tmp_y = { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x * __tmp_y }; let __tmp_y = 172800; __tmp_x + __tmp_y }));
    println!("{} {} {} {} {} {}", format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some((({ let __named_value = (*{ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } * time::SECOND as i64) + (2 * time::MINUTE as i64))))))), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(((3 * time::HOUR as i64) - { let __named_value = (*{ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value })))))), format!("{}", Flags(Arc::new(GoCell::new(Some((({ let __named_value = (*{ let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } | READ as u8) | RUN as u8)))))), format!("{}", Flags(Arc::new(GoCell::new(Some(({ let __named_value = (*{ let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } & ! ((READ as u8 | WRITE as u8)))))))), format!("{}", Flags(Arc::new(GoCell::new(Some(({ let __named_value = (*{ let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value } << ({ let __tmp_x = 1; let __tmp_y = 2; __tmp_x + __tmp_y }))))))), format!("{}", {
        let __tmp_x = ({ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::SECOND) as i64))));
        __tmp_x < __tmp_y
    }));
    { let __rhs = 25; let mut guard = x.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    { let __rhs = Flags(Arc::new(GoCell::new(Some((READ as u8 | RUN as u8) as u8)))); let mut guard = w.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() | __rhs); };
    { let __rhs = time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::SECOND) as i64)))); let mut guard = y.lock().unwrap(); *guard = Some(guard.as_ref().unwrap().clone() - __rhs); };
    { let __rhs = 1; let mut guard = x.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() << __rhs); };
    println!("{} {} {}", format!("{}", { let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    let mut arr = Arc::new(GoCell::new(Some([0, 5i64, 0, 0, 0, 9i64])));
    let mut sl = Arc::new(GoCell::new(Some({ let mut v: Vec<i64> = (0..({ let __tmp_x = 4; let __tmp_y = 4; __tmp_x * __tmp_y }) as usize).map(|_| 0i64).collect(); v.truncate(({ let __tmp_x = 2; let __tmp_y = 2; __tmp_x * __tmp_y }) as usize); v })));
    { let __idx = ({ let __tmp_x = 4; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize; let __rhs = 16; (*sl.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = ({ let __tmp_x = 1; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize; let mut __seq_guard = arr.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    println!("{} {} {} {} {} {} {}", format!("{}", format_slice(&arr)), format!("{}", { let __seq = { let __seq_holder = arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = 2; let __tmp_y = 3; __tmp_x + __tmp_y }) as usize].clone() }), format!("{}", format_slice(&sl)), format!("{}", { let __seq = { let __seq_holder = sl.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = 1; let __tmp_y = 3; __tmp_x * __tmp_y }) as usize].clone() }), format!("{}", ({ let __len = (*Arc::new(GoCell::new(Some({
        let __seq_holder = sl.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = (1) as usize;
        let __high = ({ let __tmp_x = 1; let __tmp_y = 2; __tmp_x + __tmp_y }) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __s = &("abcdef".to_string()); __s.as_bytes()[({ let __tmp_x = 1; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize] }), format!("{}", (*Arc::new(GoCell::new(Some({
        let __seq_holder = sl.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = ({ let __tmp_x = 3; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))).lock().unwrap()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
    let mut mp = Arc::new(GoCell::new(Some(BTreeMap::<time::r#mod::Duration_, Arc<GoCell<Option<i64>>>>::from([(time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::SECOND) as i64)))), Arc::new(GoCell::new(Some(2i64))))]))));
    println!("{} {}", format!("{}", { let __map = { let __map_holder = mp.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * time::SECOND) as i64)))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __tmp_x = { let __map = { let __map_holder = mp.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&time::r#mod::Duration_(Arc::new(GoCell::new(Some((time::SECOND * 2 as i64) as i64)))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }; let __tmp_y = 1; __tmp_x + __tmp_y }));
    {
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x < __tmp_y } {
        print!("{}{}", format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()));
        { let __rhs = 2; let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
    }
    for i in 0..((4) as i64) {
        print!("{}{}", format!("{}", i), format!("{}", " ".to_string()));
    }
    println!("{} {} {} {} {}", format!("{}", (*classify(Arc::new(GoCell::new(Some(172800)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*classify(Arc::new(GoCell::new(Some(16)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*classify(Arc::new(GoCell::new(Some(-3)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*classify(Arc::new(GoCell::new(Some(32)))).lock().unwrap().as_ref().unwrap())), format!("{}", (*classify(Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap())));
    println!("{} {} {}", format!("{}", (*weekday(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((24 as i64 * time::HOUR) as i64)))))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*weekday(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some((7 * 24 as i64 * time::HOUR) as i64)))))))).lock().unwrap().as_ref().unwrap())), format!("{}", (*weekday(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(1 as i64)))))))).lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", generic__int8(Arc::new(GoCell::new(Some(1 as i8))))), format!("{}", (*generic__time__duration(Arc::new(GoCell::new(Some(time::r#mod::Duration_(Arc::new(GoCell::new(Some(5 as i64)))))))).lock().unwrap().as_ref().unwrap())));
    let mut ch = GoChannel::<i64>::new_buffered(({ let __tmp_x = 1; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize);
    { let __send_chan = &ch; let __send_value = { let __tmp_x = 3; let __tmp_y = 1_000; __tmp_x * __tmp_y }; __send_chan.send(__send_value); }
    println!("{} {} {} {} {} {}", format!("{}", ch.recv().unwrap_or_default()), format!("{}", std::cmp::min(({ let __tmp_x = 2; let __tmp_y = 3; __tmp_x * __tmp_y } as i64), ({ let __v = (*x.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64))), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(std::cmp::max((2000000000 as i64), { let __named_value = (*{ let __v = (*y.lock().unwrap().as_ref().unwrap()).clone(); __v }.0.lock().unwrap().as_ref().unwrap()); __named_value })))))), format!("{}", { let __tmp_x = 0x10; let __tmp_y = 2; __tmp_x * __tmp_y }), { let __text = go_float_string((2000.0) as f64, false); __text }, format!("{}", { let __tmp_x = { let __tmp_x = ('x' as i32); let __tmp_y = ('a' as i32); __tmp_x - __tmp_y }; let __tmp_y = ('A' as i32); __tmp_x + __tmp_y }));
    pairs();
    const local: i64 = 5 as i64 * time::SECOND;

    println!("{} {} {}", format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some(local as i64))))), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some((2 as i64 * local as i64) as i64))))), format!("{}", time::r#mod::Duration_(Arc::new(GoCell::new(Some((local as i64 + time::SECOND) as i64))))));
}