//! math's assembly routines, with Go's results.

#[cfg(target_arch = "aarch64")]
pub use arm64::{archCeil, archFloor, archTrunc, sqrt, Round, RoundToEven, FMA};
#[cfg(target_arch = "x86_64")]
pub use x86_64::{archCeil, archFloor, archTrunc, sqrt, Round, RoundToEven, FMA};

#[inline]
pub fn Abs(x: f64) -> f64 {
    x.abs()
}

#[inline]
pub fn Float32bits(x: f32) -> u32 {
    x.to_bits()
}

#[inline]
pub fn Float32frombits(bits: u32) -> f32 {
    f32::from_bits(bits)
}

#[inline]
pub fn Float64bits(x: f64) -> u64 {
    x.to_bits()
}

#[inline]
pub fn Float64frombits(bits: u64) -> f64 {
    f64::from_bits(bits)
}

#[cfg(any(target_arch = "x86_64", test))]
mod portable {
    const SIGN: u64 = 1 << 63;
    const INFINITY: u64 = 0x7FF << 52;
    const FRACTION: u64 = (1 << 52) - 1;
    const BIAS: u64 = 1023;

    fn exponent(bits: u64) -> u64 {
        (bits >> 52) & 0x7FF
    }

    #[inline]
    pub fn round(x: f64) -> f64 {
        let mut bits = x.to_bits();
        let e = exponent(bits);
        if e < BIAS {
            bits &= SIGN;
            if e == BIAS - 1 {
                bits |= BIAS << 52;
            }
        } else if e < BIAS + 52 {
            let whole = e - BIAS;
            bits = bits.wrapping_add((1 << 51) >> whole) & !(FRACTION >> whole);
        }
        f64::from_bits(bits)
    }

    #[inline]
    pub fn round_to_even(x: f64) -> f64 {
        let mut bits = x.to_bits();
        let e = exponent(bits);
        if e >= BIAS + 52 {
            return x;
        }
        if e >= BIAS {
            let whole = e - BIAS;
            let odd = (bits >> (52 - whole)) & 1;
            bits = bits.wrapping_add(((1 << 51) - 1 + odd) >> whole) & !(FRACTION >> whole);
        } else if e == BIAS - 1 && bits & FRACTION != 0 {
            bits = bits & SIGN | BIAS << 52;
        } else {
            bits &= SIGN;
        }
        f64::from_bits(bits)
    }

    fn split(bits: u64) -> (u64, i32, u64) {
        let (e, fraction) = (exponent(bits) as i32, bits & FRACTION);
        if e == 0 {
            let shift = fraction.leading_zeros() - 11;
            (bits >> 63, 1 - shift as i32, fraction << shift)
        } else {
            (bits >> 63, e, fraction | 1 << 52)
        }
    }

    fn shifted_right_keeping_a_lost_bit(x: u128, by: u32) -> u128 {
        match x.checked_shr(by) {
            Some(kept) => kept | (kept << by != x) as u128,
            None => (x != 0) as u128,
        }
    }

    pub fn fma(x: f64, y: f64, z: f64) -> f64 {
        if x == 0.0 || y == 0.0 || !x.is_finite() || !y.is_finite() {
            return x * y + z;
        }
        if z == 0.0 {
            return x * y;
        }
        if !z.is_finite() {
            return z;
        }
        let (xs, xe, xm) = split(x.to_bits());
        let (ys, ye, ym) = split(y.to_bits());
        let (zs, ze, zm) = split(z.to_bits());
        let product = (xm as u128) * (ym as u128) << 21;
        let short = (!(product >> 126) & 1) as i32;
        let mut large = (xs ^ ys, xe + ye - BIAS as i32 + 1 - short, product << short);
        let mut small = (zs, ze, (zm as u128) << 74);
        if (large.1, large.2) < (small.1, small.2) {
            std::mem::swap(&mut large, &mut small);
        }
        let (sign, mut e, m) = large;
        let other = shifted_right_keeping_a_lost_bit(small.2, (e - small.1) as u32);
        let sum = if sign == small.0 { m + other } else { m - other };
        if sum == 0 {
            return 0.0;
        }
        let shift = sum.leading_zeros() as i32 - 1;
        e -= shift;
        let sum = if shift < 0 { shifted_right_keeping_a_lost_bit(sum, 1) } else { sum << shift };
        let mut m = shifted_right_keeping_a_lost_bit(sum, 64) as u64;
        if e <= 0 {
            m = shifted_right_keeping_a_lost_bit(m as u128, (1 - e) as u32) as u64;
            e = 0;
        } else {
            e -= 1;
        }
        let rounded = (m + (1 << 9)) >> 10;
        let tie_to_even = (m & 1023 == 512) as u64;
        let bits = ((e as u64) << 52) + (rounded & !tie_to_even);
        f64::from_bits(sign << 63 | bits.min(INFINITY))
    }
}

#[cfg(target_arch = "aarch64")]
pub use arm64::{archExp, archExp2, archModf};
#[cfg(target_arch = "x86_64")]
pub use x86_64::{archExp, archHypot, archLog};
/// Go's Max: +Inf wins, then NaN, and +0 is greater than -0.
pub fn archMax(x: f64, y: f64) -> f64 {
    if x == f64::INFINITY || y == f64::INFINITY {
        return f64::INFINITY;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 && x == y {
        return if x.is_sign_negative() { y } else { x };
    }
    if x > y {
        x
    } else {
        y
    }
}
/// Go's Min: -Inf wins, then NaN, and -0 is less than +0.
pub fn archMin(x: f64, y: f64) -> f64 {
    if x == f64::NEG_INFINITY || y == f64::NEG_INFINITY {
        return f64::NEG_INFINITY;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 && x == y {
        return if x.is_sign_negative() { x } else { y };
    }
    if x < y {
        x
    } else {
        y
    }
}

#[cfg(target_arch = "aarch64")]
mod arm64 {
    macro_rules! instruction {
        ($name:ident, $instruction:literal) => {
            #[inline]
            pub fn $name(x: f64) -> f64 {
                let result: f64;
                unsafe {
                    std::arch::asm!(concat!($instruction, " {0:d}, {1:d}"), lateout(vreg) result, in(vreg) x, options(pure, nomem, nostack, preserves_flags));
                }
                result
            }
        };
    }
    instruction!(sqrt, "fsqrt");
    instruction!(archFloor, "frintm");
    instruction!(archCeil, "frintp");
    instruction!(archTrunc, "frintz");
    instruction!(Round, "frinta");
    instruction!(RoundToEven, "frintn");

    #[inline]
    pub fn FMA(x: f64, y: f64, z: f64) -> f64 {
        let result: f64;
        unsafe {
            std::arch::asm!("fmadd {0:d}, {1:d}, {2:d}, {3:d}", lateout(vreg) result, in(vreg) y, in(vreg) x, in(vreg) z, options(pure, nomem, nostack, preserves_flags));
        }
        result
    }

    const LN2_HI: f64 = 6.93147180369123816490e-01;
    const LN2_LO: f64 = 1.90821492927058770002e-10;
    const LOG2_E: f64 = 1.44269504088896338700e+00;
    const NEAR_ZERO: f64 = 1.0 / (1u64 << 28) as f64;

    pub fn archExp(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        if x > 7.09782712893383973096e+02 {
            return f64::INFINITY;
        }
        if x < -7.45133219101941108420e+02 {
            return 0.0;
        }
        if x.abs() < NEAR_ZERO {
            return 1.0 + x;
        }
        let k = x.mul_add(LOG2_E, if x < 0.0 { -0.5 } else { 0.5 }).trunc();
        exp_reduced((-k).mul_add(LN2_HI, x), k * LN2_LO, k as i64)
    }

    pub fn archExp2(x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        if x > 1.0239999999999999e+03 {
            return f64::INFINITY;
        }
        if x < -1.0740e+03 {
            return 0.0;
        }
        let k = (x + if x < 0.0 { -0.5 } else { 0.5 }).trunc();
        let t = x - k;
        exp_reduced(t * LN2_HI, -(t * LN2_LO), k as i64)
    }

    fn exp_reduced(hi: f64, lo: f64, k: i64) -> f64 {
        const P1: f64 = 1.66666666666666657415e-01;
        const P2: f64 = -2.77777777770155933842e-03;
        const P3: f64 = 6.61375632143793436117e-05;
        const P4: f64 = -1.65339022054652515390e-06;
        const P5: f64 = 4.13813679705723846039e-08;
        const FRACTION: u64 = 0x000f_ffff_ffff_ffff;
        let r = hi - lo;
        let t = r * r;
        let p = t.mul_add(t.mul_add(t.mul_add(t.mul_add(P5, P4), P3), P2), P1);
        let c = (-t).mul_add(p, r);
        let y = 1.0 - ((lo - (r * c) / (2.0 - c)) - hi);
        let mut exponent = (y.to_bits() >> 52) as i64 + k;
        let mut scale = 1.0;
        if exponent < 1 {
            exponent += 52;
            scale = f64::EPSILON;
        }
        scale * f64::from_bits((exponent as u64) << 52 | y.to_bits() & FRACTION)
    }

    pub fn archModf(f: f64) -> (f64, f64) {
        let int = f.trunc();
        let sign = f.to_bits() & 1 << 63;
        (int, f64::from_bits((f - int).to_bits() | sign))
    }
}

#[cfg(target_arch = "x86_64")]
mod x86_64 {
    use super::portable;

    #[inline]
    pub fn sqrt(x: f64) -> f64 {
        let result: f64;
        unsafe {
            std::arch::asm!("sqrtsd {0}, {0}", inout(xmm_reg) x => result, options(pure, nomem, nostack, preserves_flags));
        }
        result
    }

    macro_rules! rounding {
        ($name:ident, $mode:literal, $portable:expr) => {
            #[inline]
            pub fn $name(x: f64) -> f64 {
                if !std::arch::is_x86_feature_detected!("sse4.1") {
                    return without_the_instruction(|[x]| $portable(x), [x]);
                }
                let result: f64;
                unsafe {
                    std::arch::asm!(concat!("roundsd {0}, {0}, ", $mode), inout(xmm_reg) x => result, options(pure, nomem, nostack, preserves_flags));
                }
                result
            }
        };
    }
    fn unless_nan(x: f64, rounded: fn(f64) -> f64) -> f64 {
        if x.is_nan() {
            x
        } else {
            rounded(x)
        }
    }
    rounding!(archFloor, "9", |x| unless_nan(x, f64::floor));
    rounding!(archCeil, "10", |x| unless_nan(x, f64::ceil));
    rounding!(archTrunc, "11", |x| unless_nan(x, f64::trunc));
    rounding!(RoundToEven, "8", portable::round_to_even);

    #[cold]
    #[inline(never)]
    fn without_the_instruction<const N: usize>(portable: fn([f64; N]) -> f64, of: [f64; N]) -> f64 {
        portable(of)
    }
    pub use portable::round as Round;

    #[inline]
    pub fn FMA(x: f64, y: f64, z: f64) -> f64 {
        if !std::arch::is_x86_feature_detected!("fma") {
            return without_the_instruction(|[x, y, z]| portable::fma(x, y, z), [x, y, z]);
        }
        let mut result = z;
        unsafe {
            std::arch::asm!("vfmadd231sd {0}, {1}, {2}", inout(xmm_reg) result, in(xmm_reg) x, in(xmm_reg) y, options(pure, nomem, nostack, preserves_flags));
        }
        result
    }

    const FRACTION: u64 = 0x000f_ffff_ffff_ffff;
    const BIAS: i32 = 0x3ff;
    const NAN: f64 = f64::from_bits(0x7ff8_0000_0000_0001);

    pub fn archExp(x: f64) -> f64 {
        #[target_feature(enable = "avx,fma")]
        fn fused(x: f64) -> f64 {
            exp::<true>(x)
        }
        if std::arch::is_x86_feature_detected!("avx") && std::arch::is_x86_feature_detected!("fma") {
            return unsafe { fused(x) };
        }
        exp::<false>(x)
    }

    #[inline(always)]
    fn multiply_add<const FUSED: bool>(a: f64, b: f64, c: f64) -> f64 {
        if FUSED {
            a.mul_add(b, c)
        } else {
            a * b + c
        }
    }

    #[inline(always)]
    fn exp<const FUSED: bool>(x: f64) -> f64 {
        const LOG2_E: f64 = 1.4426950408889634073599246810018920;
        const LN2_HI: f64 = 0.69314718055966295651160180568695068359375;
        const LN2_LO: f64 = 0.28235290563031577122588448175013436025525412068e-12;
        const OVERFLOW: f64 = 7.09782712893384e+02;
        const TAYLOR: [f64; 8] = [2.4801587301587301587e-5, 1.9841269841269841270e-4, 1.3888888888888888889e-3, 8.3333333333333333333e-3, 4.1666666666666666667e-2, 1.6666666666666666667e-1, 0.5, 1.0];
        if x == f64::NEG_INFINITY {
            return 0.0;
        }
        if !x.is_finite() {
            return x;
        }
        if x > OVERFLOW {
            return f64::INFINITY;
        }
        let exponent = (x * LOG2_E).round_ties_even() as i32;
        let k = f64::from(exponent);
        let reduced = multiply_add::<FUSED>(-k, LN2_LO, multiply_add::<FUSED>(-k, LN2_HI, x)) * 0.0625;
        let mut series = TAYLOR[0];
        for term in &TAYLOR[1..] {
            series = multiply_add::<FUSED>(series, reduced, *term);
        }
        let mut y = reduced * series;
        for _ in 0..3 {
            y *= y + 2.0;
        }
        y = multiply_add::<FUSED>(y, y + 2.0, 1.0);
        let power_of_two = |biased: i32| f64::from_bits((biased as u64) << 52);
        match exponent + BIAS {
            ..-52 => 0.0,
            biased @ -52..=0 => y * power_of_two(biased + BIAS - 1) * power_of_two(1),
            biased @ 1..0x7ff => y * power_of_two(biased),
            0x7ff.. => f64::INFINITY,
        }
    }

    pub fn archLog(x: f64) -> f64 {
        const LN2_HI: f64 = 6.93147180369123816490e-01;
        const LN2_LO: f64 = 1.90821492927058770002e-10;
        const L1: f64 = 6.666666666666735130e-01;
        const L2: f64 = 3.999999999940941908e-01;
        const L3: f64 = 2.857142874366239149e-01;
        const L4: f64 = 2.222219843214978396e-01;
        const L5: f64 = 1.818357216161805012e-01;
        const L6: f64 = 1.531383769920937332e-01;
        const L7: f64 = 1.479819860511658591e-01;
        if x == 0.0 {
            return f64::NEG_INFINITY;
        }
        if x.is_sign_negative() {
            return NAN;
        }
        if !x.is_finite() {
            return x;
        }
        let mut fraction = f64::from_bits(x.to_bits() & FRACTION | 0.5f64.to_bits());
        let mut k = ((x.to_bits() >> 52) as i32 - (BIAS - 1)) as f64;
        if fraction <= std::f64::consts::FRAC_1_SQRT_2 {
            k -= 1.0;
            fraction *= 2.0;
        }
        let f = fraction - 1.0;
        let s = f / (2.0 + f);
        let s2 = s * s;
        let s4 = s2 * s2;
        let t1 = s2 * (L1 + s4 * (L3 + s4 * (L5 + s4 * L7)));
        let t2 = s4 * (L2 + s4 * (L4 + s4 * L6));
        let half_square = 0.5 * f * f;
        k * LN2_HI - ((half_square - (s * (half_square + (t1 + t2)) + k * LN2_LO)) - f)
    }

    pub fn archHypot(p: f64, q: f64) -> f64 {
        let (p, q) = (p.abs(), q.abs());
        if p.is_infinite() || q.is_infinite() {
            return f64::INFINITY;
        }
        if p.is_nan() || q.is_nan() {
            return NAN;
        }
        if p == 0.0 && q == 0.0 {
            return 0.0;
        }
        let (large, small) = (p.max(q), p.min(q));
        let ratio = small / large;
        large * (ratio * ratio + 1.0).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDGES: [u64; 24] = [
        0,
        1,
        0x000F_FFFF_FFFF_FFFF,
        0x0010_0000_0000_0000,
        0x3CA0_0000_0000_0000,
        0x3FDF_FFFF_FFFF_FFFF,
        0x3FE0_0000_0000_0000,
        0x3FE0_0000_0000_0001,
        0x3FEF_FFFF_FFFF_FFFF,
        0x3FF0_0000_0000_0000,
        0x3FF0_0000_0000_0001,
        0x3FF8_0000_0000_0000,
        0x4004_0000_0000_0000,
        0x400C_0000_0000_0000,
        0x431F_FFFF_FFFF_FFFF,
        0x432F_FFFF_FFFF_FFFF,
        0x4330_0000_0000_0000,
        0x4330_0000_0000_0001,
        0x4340_0000_0000_0000,
        0x7FE0_0000_0000_0000,
        0x7FEF_FFFF_FFFF_FFFF,
        0x7FF0_0000_0000_0000,
        0x7FF8_0000_0000_0000,
        0x7FF8_0000_0000_0123,
    ];

    fn edges() -> impl Iterator<Item = f64> + Clone {
        EDGES.iter().flat_map(|&bits| [f64::from_bits(bits), f64::from_bits(bits | 1 << 63)])
    }

    fn random(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    fn near(state: &mut u64, exponent: u64, spread: u64) -> f64 {
        let bits = random(state);
        let e = exponent - spread + random(state) % (2 * spread);
        let fraction = match bits & 3 {
            0 => bits >> 12 & !0xFFFF_FFFF,
            1 => bits >> 12 & 0xFF,
            _ => bits >> 12,
        };
        f64::from_bits(bits & 1 << 63 | e << 52 | fraction)
    }

    fn assert_same(portable: f64, instruction: f64, of: &[f64]) {
        assert!(portable.to_bits() == instruction.to_bits() || portable.is_nan() && instruction.is_nan(), "{of:?}: {portable:?} and {instruction:?}");
    }

    #[test]
    fn rounding_without_the_instruction_gives_the_same_digits() {
        let state = &mut 88172645463325252;
        let some = (0..1_000_000).map(|_| near(state, 1040, 24));
        for x in edges().chain(some) {
            assert_same(portable::round(x), x.round(), &[x]);
            assert_same(portable::round(x), Round(x), &[x]);
            assert_same(portable::round_to_even(x), x.round_ties_even(), &[x]);
            assert_same(portable::round_to_even(x), RoundToEven(x), &[x]);
            assert_same(x.floor(), archFloor(x), &[x]);
            assert_same(x.ceil(), archCeil(x), &[x]);
            assert_same(x.trunc(), archTrunc(x), &[x]);
            assert_same(x.sqrt(), sqrt(x), &[x]);
        }
    }

    #[test]
    fn multiplying_and_adding_without_the_instruction_gives_the_same_digits() {
        for x in edges() {
            for y in edges() {
                for z in edges() {
                    assert_same(portable::fma(x, y, z), x.mul_add(y, z), &[x, y, z]);
                    assert_same(portable::fma(x, y, z), FMA(x, y, z), &[x, y, z]);
                }
            }
        }
        let state = &mut 88172645463325252;
        for (exponent, of_the_sum) in [(1023, 1023), (512, 24), (520, 60), (1500, 1980), (30, 40)] {
            for _ in 0..1_000_000 {
                let (x, y, z) = (near(state, exponent, 24), near(state, exponent, 24), near(state, of_the_sum, 20));
                assert_same(portable::fma(x, y, z), x.mul_add(y, z), &[x, y, z]);
                assert_same(portable::fma(x, y, z), FMA(x, y, z), &[x, y, z]);
                let z = -(x * y);
                assert_same(portable::fma(x, y, z), FMA(x, y, z), &[x, y, z]);
            }
        }
    }
}
