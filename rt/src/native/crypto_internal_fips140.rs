//! crypto/internal/fips140's runtime hooks.

use std::cell::Cell;

use crate::string::GoString;

thread_local! {
    /// The goroutine's FIPS 140 service indicator.
    static INDICATOR: Cell<u8> = const { Cell::new(0) };
}

pub fn getIndicator() -> u8 {
    INDICATOR.with(|i| i.get())
}

pub fn setIndicator(v: u8) {
    INDICATOR.with(|i| i.set(v))
}

pub fn fatal(s: GoString) {
    super::fatal(&s)
}
