//! crypto/internal/fips140's runtime hooks.

use crate::string::GoString;

/// The running goroutine's FIPS 140 service indicator.
pub fn getIndicator() -> u8 {
    crate::sched::local().fips_indicator.get()
}

pub fn setIndicator(v: u8) {
    crate::sched::local().fips_indicator.set(v)
}

pub fn fatal(s: GoString) {
    super::fatal(&s)
}
