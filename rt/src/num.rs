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

/// A shift count of a signed type: a negative one panics.
#[inline]
pub fn shift_count(s: i64) -> u64 {
    if s < 0 {
        negative_shift()
    }
    s as u64
}

macro_rules! float_to_int {
    ($f:ty, $to_i32:ident, $to_i64:ident, $to_u64:ident, $load:ident, $cvtt_i32:ident, $cvtt_i64:ident) => {
        #[cfg(target_arch = "x86_64")]
        #[inline]
        pub fn $to_i32(x: $f) -> i32 {
            use std::arch::x86_64::*;
            unsafe { $cvtt_i32($load(x)) }
        }

        #[cfg(target_arch = "x86_64")]
        #[inline]
        pub fn $to_i64(x: $f) -> i64 {
            use std::arch::x86_64::*;
            unsafe { $cvtt_i64($load(x)) }
        }

        #[cfg(target_arch = "x86_64")]
        #[inline]
        pub fn $to_u64(x: $f) -> u64 {
            const HALF: $f = (1u64 << 63) as $f;
            if x < HALF {
                $to_i64(x) as u64
            } else {
                $to_i64(x - HALF) as u64 | 1 << 63
            }
        }

        #[cfg(target_arch = "aarch64")]
        #[inline]
        pub fn $to_i32(x: $f) -> i32 {
            x as i32
        }

        #[cfg(target_arch = "aarch64")]
        #[inline]
        pub fn $to_i64(x: $f) -> i64 {
            x as i64
        }

        #[cfg(target_arch = "aarch64")]
        #[inline]
        pub fn $to_u64(x: $f) -> u64 {
            x as u64
        }
    };
}
float_to_int!(f64, f64_to_i32, f64_to_i64, f64_to_u64, _mm_set_sd, _mm_cvttsd_si32, _mm_cvttsd_si64);
float_to_int!(f32, f32_to_i32, f32_to_i64, f32_to_u64, _mm_set_ss, _mm_cvttss_si32, _mm_cvttss_si64);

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
            pub fn neg(self) -> Self {
                $c { re: -self.re, im: -self.im }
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
    pub fn mul(self, o: Self) -> Self {
        C128 { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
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
                return C128 { re: f64::INFINITY.copysign(c) * a, im: f64::INFINITY.copysign(c) * b };
            }
            if (a.is_infinite() || b.is_infinite()) && c.is_finite() && d.is_finite() {
                a = f64::from(a.is_infinite()).copysign(a);
                b = f64::from(b.is_infinite()).copysign(b);
                return C128 { re: f64::INFINITY * (a * c + b * d), im: f64::INFINITY * (b * c - a * d) };
            }
            if (c.is_infinite() || d.is_infinite()) && a.is_finite() && b.is_finite() {
                c = f64::from(c.is_infinite()).copysign(c);
                d = f64::from(d.is_infinite()).copysign(d);
                return C128 { re: 0.0 * (a * c + b * d), im: 0.0 * (b * c - a * d) };
            }
        }
        C128 { re: e, im: f }
    }
}

impl C64 {
    /// complex64(c) of a complex128.
    pub fn from_other(c: C128) -> C64 {
        C64 { re: c.re as f32, im: c.im as f32 }
    }
    pub fn mul(self, o: Self) -> Self {
        C64::from_other(C128::from_other(self).mul(C128::from_other(o)))
    }
    pub fn div(self, m: Self) -> Self {
        C64::from_other(C128::from_other(self).div(C128::from_other(m)))
    }
}

/// The NaN that min and max give for floats with a NaN among them, as
/// each processor's instructions make it. An ARM one is the first
/// signaling NaN, or else the first NaN, made quiet. An Intel one is the
/// bits of both floats, since gc merges the two answers that MINSD gives
/// with them either way around; max is min of the negated floats, negated.
macro_rules! nans {
    ($($nans:ident, $t:ident, $bits:ident, $mantissa:literal;)*) => { $(pub(crate) mod $nans {
        #[cfg(target_arch = "aarch64")]
        #[cold]
        pub(crate) fn least(a: $t, b: $t) -> $t {
            const QUIET: $bits = 1 << ($mantissa - 1);
            let signaling = |v: $t| v.is_nan() && v.to_bits() & QUIET == 0;
            let nan = if signaling(a) || (a.is_nan() && !signaling(b)) { a } else { b };
            $t::from_bits(nan.to_bits() | QUIET)
        }
        #[cfg(target_arch = "aarch64")]
        pub(crate) use least as greatest;

        #[cfg(target_arch = "x86_64")]
        #[cold]
        pub(crate) fn least(a: $t, b: $t) -> $t {
            $t::from_bits(a.to_bits() | b.to_bits())
        }
        #[cfg(target_arch = "x86_64")]
        #[cold]
        pub(crate) fn greatest(a: $t, b: $t) -> $t {
            -least(-a, -b)
        }
    })* };
}
nans!(nans_of_f64, f64, u64, 52; nans_of_f32, f32, u32, 23;);
