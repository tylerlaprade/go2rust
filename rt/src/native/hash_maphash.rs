
use crate::types::Uintptr;
use crate::mem::UPtr;

pub fn runtime_rand() -> u64 {
    super::rand64()
}

pub fn runtime_memhash(p: UPtr, Uintptr(seed): Uintptr, Uintptr(len): Uintptr) -> Uintptr {
    Uintptr(unsafe { (crate::map::runtime().memhash)(p.p, seed, len) })
}
