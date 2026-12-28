use super::key::as_compiled;
use std::path::Path;

pub fn whole(file: &Path) -> u64 {
    fnv1a(as_compiled(file).bytes())
}

pub fn fnv1a(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}
