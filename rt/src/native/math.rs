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
pub fn archExp(x: f64) -> f64 {
    x.exp()
}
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
