//! internal/runtime/sys, as crypto/subtle uses it: data-independent
//! timing, which amd64 does not have, so it is never enabled (as Go's
//! own non-arm64 version says).

pub fn EnableDIT() -> bool {
    false
}

pub fn DITEnabled() -> bool {
    false
}

pub fn DisableDIT() {}

/// The package variable DITSupported: false on amd64.
pub fn DITSupported() -> crate::mem::Ptr<bool> {
    static V: std::sync::OnceLock<crate::mem::Ptr<bool>> = std::sync::OnceLock::new();
    V.get_or_init(|| crate::mem::Ptr::new(false)).clone()
}
