//! time's runtime hooks: the clocks.

pub fn runtimeNano() -> i64 {
    super::nanotime()
}

/// The wall clock as seconds and nanoseconds, and the monotonic clock.
pub fn runtimeNow() -> (i64, i32, i64) {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (d.as_secs() as i64, d.subsec_nanos() as i32, super::nanotime())
}
