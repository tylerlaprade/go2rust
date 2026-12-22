//! math's assembly routines, with Go's results.

pub fn archFloor(x: f64) -> f64 {
    x.floor()
}
pub fn archCeil(x: f64) -> f64 {
    x.ceil()
}
pub fn archTrunc(x: f64) -> f64 {
    x.trunc()
}
#[cfg(target_arch = "x86_64")]
pub fn archExp(x: f64) -> f64 {
    x.exp()
}
#[cfg(target_arch = "aarch64")]
pub use arm64::{archExp, archExp2, archModf};
pub fn archLog(x: f64) -> f64 {
    x.ln()
}
pub fn archHypot(p: f64, q: f64) -> f64 {
    if p.is_infinite() || q.is_infinite() {
        return f64::INFINITY;
    }
    if p.is_nan() || q.is_nan() {
        return f64::NAN;
    }
    p.hypot(q)
}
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
