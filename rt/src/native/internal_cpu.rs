//! internal/cpu: no processor feature is reported, so every package takes
//! its portable path.

use crate::iface::GoHash;
use crate::mem::Zero;

#[derive(Clone, PartialEq)]
#[repr(C)]
pub struct CacheLinePad {
    pub pad: [u8; 64],
}
impl Zero for CacheLinePad {
    fn zero() -> Self {
        CacheLinePad { pad: [0; 64] }
    }
}
impl GoHash for CacheLinePad {
    fn go_hash(&self, _h: &mut dyn std::hash::Hasher) {}
}
