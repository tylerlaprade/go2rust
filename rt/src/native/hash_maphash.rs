
use crate::mem::UPtr;

pub fn runtime_rand() -> u64 {
    super::rand64()
}

#[cfg(go127)]
pub fn runtime_memhash(p: UPtr, seed: usize, len: usize) -> usize {
    unsafe { (crate::map::runtime().memhash)(p.p, seed, len) }
}
