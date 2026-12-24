//! Go's arithmetic: wrapping integers, division and shifts with Go's
//! rules, conversions, and complex numbers.

use crate::iface::GoHash;
use crate::mem::Zero;
use crate::panic::{divide_by_zero, negative_shift};

/// Integer operations with Go's semantics.
pub trait GoInt: Copy {
    /// `a / b`: panics on zero, wraps on overflow.
    fn go_div(self, b: Self) -> Self;
    fn go_rem(self, b: Self) -> Self;
    /// `a << s` and `a >> s` for a shift count already known not to be
    /// negative: a count of the width or more shifts every bit out.
    fn go_shl(self, s: u64) -> Self;
    fn go_shr(self, s: u64) -> Self;
}

macro_rules! go_int {
    ($t:ty, $bits:expr) => {
        impl GoInt for $t {
            #[inline]
            fn go_div(self, b: Self) -> Self {
                if b == 0 {
                    divide_by_zero()
                }
                self.wrapping_div(b)
            }
            #[inline]
            fn go_rem(self, b: Self) -> Self {
                if b == 0 {
                    divide_by_zero()
                }
                self.wrapping_rem(b)
            }
            #[inline]
            fn go_shl(self, s: u64) -> Self {
                if s >= $bits {
                    0
                } else {
                    self.wrapping_shl(s as u32)
                }
            }
            #[inline]
            #[allow(unused_comparisons)]
            fn go_shr(self, s: u64) -> Self {
                if s >= $bits {
                    if self < 0 {
                        !0
                    } else {
                        0
                    }
                } else {
                    self.wrapping_shr(s as u32)
                }
            }
        }
    };
}
go_int!(i8, 8);
go_int!(i16, 16);
go_int!(i32, 32);
go_int!(i64, 64);
go_int!(u8, 8);
go_int!(u16, 16);
go_int!(u32, 32);
go_int!(u64, 64);
go_int!(isize, 64);
go_int!(usize, 64);

pub trait GoDivideBy: Copy {
    fn go_div_by<const D: u32>(self) -> Self;
    fn go_rem_by<const D: u32>(self) -> Self;
}

struct Reciprocal {
    multiplier: u64,
    addend: u64,
    shift: u32,
}

impl Reciprocal {
    const fn of(d: u32) -> Self {
        assert!(d > 2 && !d.is_power_of_two());
        let d = d as u64;
        let excess = d.ilog2();
        let shift = 32 + excess;
        let down = (1 << shift) / d;
        let up = down + 1;
        if up * d - (1 << shift) <= 1 << excess {
            Reciprocal { multiplier: up, addend: 0, shift }
        } else {
            Reciprocal { multiplier: down, addend: down, shift }
        }
    }

    #[inline]
    const fn quotient(self, n: u32) -> u32 {
        ((n as u64 * self.multiplier + self.addend) >> self.shift) as u32
    }
}

#[inline]
fn unspeculated<T>(mut n: T) -> T
where
    T: std::ops::BitXorAssign<T> + From<bool>,
{
    static NO: bool = false;
    n ^= T::from(unsafe { std::ptr::read_volatile(&NO) });
    n
}

macro_rules! divide_by {
    ($($t:ty),*) => { $(
        impl GoDivideBy for $t {
            #[inline]
            fn go_div_by<const D: u32>(self) -> Self {
                if self as u64 <= u32::MAX as u64 {
                    const { Reciprocal::of(D) }.quotient(self as u32) as $t
                } else {
                    unspeculated(self).wrapping_div(D as $t)
                }
            }
            #[inline]
            fn go_rem_by<const D: u32>(self) -> Self {
                if self as u64 <= u32::MAX as u64 {
                    let n = self as u32;
                    n.wrapping_sub(const { Reciprocal::of(D) }.quotient(n).wrapping_mul(D)) as $t
                } else {
                    unspeculated(self).wrapping_rem(D as $t)
                }
            }
        }
    )* };
}
divide_by!(i64, u64, isize, usize);

/// A shift count of a signed type: a negative one panics.
#[inline]
pub fn shift_count(s: i64) -> u64 {
    if s < 0 {
        negative_shift()
    }
    s as u64
}

/// Float to integer conversions as Go on amd64 does them: a value out of
/// range, or NaN, is the most negative integer.
macro_rules! float_to_int {
    ($name:ident, $f:ty, $i:ty) => {
        #[inline]
        pub fn $name(x: $f) -> $i {
            if x.is_nan() || x >= -(<$i>::MIN as $f) || x < <$i>::MIN as $f {
                <$i>::MIN
            } else {
                x as $i
            }
        }
    };
}
float_to_int!(f64_to_i64, f64, i64);
float_to_int!(f32_to_i64, f32, i64);

#[inline]
pub fn f64_to_u64(x: f64) -> u64 {
    // Go: values below 2^63 convert as int64, the rest by subtracting 2^63.
    if x < 9223372036854775808.0 {
        f64_to_i64(x) as u64
    } else {
        (f64_to_i64(x - 9223372036854775808.0) as u64) ^ (1u64 << 63)
    }
}

/// complex128.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct C128 {
    pub re: f64,
    pub im: f64,
}

/// complex64.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct C64 {
    pub re: f32,
    pub im: f32,
}

macro_rules! complex {
    ($c:ident, $f:ty) => {
        impl Zero for $c {
            fn zero() -> Self {
                $c { re: 0.0, im: 0.0 }
            }
            const NO_POINTERS: bool = true;
        }
        impl GoHash for $c {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                self.re.go_hash(h);
                self.im.go_hash(h);
            }
        }
        impl $c {
            /// A const fn, so that a Go complex constant is a Rust const.
            pub const fn new(re: $f, im: $f) -> Self {
                $c { re, im }
            }
            pub fn add(self, o: Self) -> Self {
                $c { re: self.re + o.re, im: self.im + o.im }
            }
            pub fn sub(self, o: Self) -> Self {
                $c { re: self.re - o.re, im: self.im - o.im }
            }
            pub fn mul(self, o: Self) -> Self {
                $c { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
            }
            pub fn neg(self) -> Self {
                $c { re: -self.re, im: -self.im }
            }
            /// runtime.complex128div.
            pub fn div(self, m: Self) -> Self {
                let (n, m2) = (self, m);
                let (e, f);
                if m2.re.abs() >= m2.im.abs() {
                    let ratio = m2.im / m2.re;
                    let denom = m2.re + ratio * m2.im;
                    e = (n.re + n.im * ratio) / denom;
                    f = (n.im - n.re * ratio) / denom;
                } else {
                    let ratio = m2.re / m2.im;
                    let denom = m2.im + ratio * m2.re;
                    e = (n.re * ratio + n.im) / denom;
                    f = (n.im * ratio - n.re) / denom;
                }
                if e.is_nan() && f.is_nan() {
                    let (mut a, mut b) = (n.re, n.im);
                    let (mut c, mut d) = (m2.re, m2.im);
                    if c == 0.0 && d == 0.0 && (!a.is_nan() || !b.is_nan()) {
                        return $c { re: (<$f>::INFINITY).copysign(c) * a, im: (<$f>::INFINITY).copysign(c) * b };
                    }
                    if (a.is_infinite() || b.is_infinite()) && c.is_finite() && d.is_finite() {
                        a = (if a.is_infinite() { 1.0 } else { 0.0 } as $f).copysign(a);
                        b = (if b.is_infinite() { 1.0 } else { 0.0 } as $f).copysign(b);
                        return $c { re: <$f>::INFINITY * (a * c + b * d), im: <$f>::INFINITY * (b * c - a * d) };
                    }
                    if (c.is_infinite() || d.is_infinite()) && a.is_finite() && b.is_finite() {
                        c = (if c.is_infinite() { 1.0 } else { 0.0 } as $f).copysign(c);
                        d = (if d.is_infinite() { 1.0 } else { 0.0 } as $f).copysign(d);
                        return $c { re: 0.0 * (a * c + b * d), im: 0.0 * (b * c - a * d) };
                    }
                }
                $c { re: e, im: f }
            }
        }
    };
}
complex!(C128, f64);
complex!(C64, f32);

/// Go's complex operators: + - * / and unary -, the division as the
/// runtime's complex128div.
macro_rules! complex_ops {
    ($($c:ident),*) => {$(
        impl std::ops::Add for $c {
            type Output = $c;
            fn add(self, o: $c) -> $c {
                $c::add(self, o)
            }
        }
        impl std::ops::Sub for $c {
            type Output = $c;
            fn sub(self, o: $c) -> $c {
                $c::sub(self, o)
            }
        }
        impl std::ops::Mul for $c {
            type Output = $c;
            fn mul(self, o: $c) -> $c {
                $c::mul(self, o)
            }
        }
        impl std::ops::Div for $c {
            type Output = $c;
            fn div(self, o: $c) -> $c {
                $c::div(self, o)
            }
        }
        impl std::ops::Neg for $c {
            type Output = $c;
            fn neg(self) -> $c {
                $c::neg(self)
            }
        }
    )*};
}
complex_ops!(C128, C64);

impl C128 {
    /// complex128(c) of a complex64.
    pub fn from_other(c: C64) -> C128 {
        C128 { re: c.re as f64, im: c.im as f64 }
    }
}

impl C64 {
    /// complex64(c) of a complex128.
    pub fn from_other(c: C128) -> C64 {
        C64 { re: c.re as f32, im: c.im as f32 }
    }
}

/// The builtin min and max of ordered values.
#[inline]
pub fn go_min<T: PartialOrd>(a: T, b: T) -> T {
    if b < a {
        b
    } else {
        a
    }
}

#[inline]
pub fn go_max<T: PartialOrd>(a: T, b: T) -> T {
    if b > a {
        b
    } else {
        a
    }
}

/// min of floats: NaN wins, and -0 is less than +0.
pub fn go_min_float<T: Into<f64> + Copy + PartialOrd>(a: T, b: T) -> T {
    let (x, y): (f64, f64) = (a.into(), b.into());
    if x.is_nan() {
        return a;
    }
    if y.is_nan() {
        return b;
    }
    if x == y && x == 0.0 {
        return if x.is_sign_negative() { a } else { b };
    }
    if y < x {
        b
    } else {
        a
    }
}

pub fn go_max_float<T: Into<f64> + Copy + PartialOrd>(a: T, b: T) -> T {
    let (x, y): (f64, f64) = (a.into(), b.into());
    if x.is_nan() {
        return a;
    }
    if y.is_nan() {
        return b;
    }
    if x == y && x == 0.0 {
        return if x.is_sign_negative() { b } else { a };
    }
    if y > x {
        b
    } else {
        a
    }
}
