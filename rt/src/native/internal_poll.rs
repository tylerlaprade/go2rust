#[cfg(unix)]
pub use super::internal_poll_unix::*;
#[cfg(windows)]
pub use super::internal_poll_windows::*;
use crate::mem::Ptr;

pub fn runtime_Semacquire(sema: Ptr<u32>) {
    super::sync::runtime_Semacquire(sema)
}
pub fn runtime_Semrelease(sema: Ptr<u32>) {
    super::sync::runtime_Semrelease(sema, false, 0)
}

pub fn runtimeNano() -> i64 {
    super::nanotime()
}

// internal/poll's pollErr results.
pub(super) const POLL_NO_ERROR: isize = 0;
pub(super) const POLL_ERR_CLOSING: isize = 1;
pub(super) const POLL_ERR_TIMEOUT: isize = 2;
