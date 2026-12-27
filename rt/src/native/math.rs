//! math's assembly routines, with Go's results.

#[cfg(target_arch = "aarch64")]
pub use arm64::FMA;
#[cfg(target_arch = "x86_64")]
pub use x86_64::FMA;

#[inline]
fn quieted(nan: f64) -> f64 {
    f64::from_bits(nan.to_bits() | 1 << 51)
}

#[inline(never)]
pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

macro_rules! only_known_when_running {
    ($float:expr) => {{
        let mut float = $float;
        unsafe {
            #[cfg(target_arch = "aarch64")]
            std::arch::asm!("/* {0:v} */", inout(vreg) float, options(pure, nomem, nostack, preserves_flags));
            #[cfg(target_arch = "x86_64")]
            std::arch::asm!("/* {0} */", inout(xmm_reg) float, options(pure, nomem, nostack, preserves_flags));
        }
        float
    }};
}

macro_rules! rounding {
    ($name:ident, $rounded:ident) => {
        #[inline]
        pub fn $name(x: f64) -> f64 {
            if cfg!(target_arch = "x86_64") && x.is_nan() {
                quieted(x)
            } else {
                x.$rounded()
            }
        }
    };
}
rounding!(archFloor, floor);
rounding!(archCeil, ceil);
rounding!(archTrunc, trunc);
rounding!(RoundToEven, round_ties_even);

#[inline]
pub fn Round(x: f64) -> f64 {
    if cfg!(target_arch = "x86_64") && x.is_nan() {
        x
    } else {
        x.round()
    }
}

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
    only_known_when_running!(f32::from_bits(bits))
}

#[inline]
pub fn Float64bits(x: f64) -> u64 {
    x.to_bits()
}

#[inline]
pub fn Float64frombits(bits: u64) -> f64 {
    only_known_when_running!(f64::from_bits(bits))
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
    #[cold]
    #[inline(never)]
    pub(super) fn fma_without_the_instruction(x: f64, y: f64, z: f64) -> f64 {
        if x == 0.0 || y == 0.0 || !x.is_finite() || !y.is_finite() {
            x * y + z
        } else if !z.is_finite() {
            z
        } else {
            x.mul_add(y, z)
        }
    }

    #[inline]
    pub fn FMA(x: f64, y: f64, z: f64) -> f64 {
        if !std::arch::is_x86_feature_detected!("fma") {
            return fma_without_the_instruction(x, y, z);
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

    #[test]
    fn rounding_quiets_the_nans_that_go_s_instructions_quiet() {
        for signaling in [0x7FF0_0000_0000_0001, 0xFFF0_0000_0000_0123] {
            let of = |rounded: fn(f64) -> f64| rounded(std::hint::black_box(f64::from_bits(signaling))).to_bits();
            let quiet = signaling | 1 << 51;
            for rounded in [archFloor, archCeil, archTrunc, RoundToEven, sqrt] {
                assert_eq!(of(rounded), quiet);
            }
            assert_eq!(of(Round), if cfg!(target_arch = "x86_64") { signaling } else { quiet });
        }
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests_of_fma {
    use super::FMA;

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

    fn assert_same(ours: f64, instruction: f64, of: &[f64]) {
        assert!(ours.to_bits() == instruction.to_bits() || ours.is_nan() && instruction.is_nan(), "{of:?}: {ours:?} and {instruction:?}");
    }

    #[test]
    fn multiplying_and_adding_without_the_instruction_gives_the_same_digits() {
        assert!(std::arch::is_x86_feature_detected!("fma"));
        let without = super::x86_64::fma_without_the_instruction;
        for x in edges() {
            for y in edges() {
                for z in edges() {
                    assert_same(without(x, y, z), FMA(x, y, z), &[x, y, z]);
                }
            }
        }
        let state = &mut 88172645463325252;
        for (exponent, of_the_sum) in [(1023, 1023), (512, 24), (520, 60), (1500, 1980), (30, 40)] {
            for _ in 0..1_000_000 {
                let (x, y, z) = (near(state, exponent, 24), near(state, exponent, 24), near(state, of_the_sum, 20));
                assert_same(without(x, y, z), FMA(x, y, z), &[x, y, z]);
                let z = -(x * y);
                assert_same(without(x, y, z), FMA(x, y, z), &[x, y, z]);
            }
        }
    }
}
