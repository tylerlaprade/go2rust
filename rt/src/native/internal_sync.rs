//! internal/sync's runtime hooks: the semaphores sync.Mutex sleeps on.

use crate::mem::Ptr;
use crate::string::GoString;

pub fn runtime_SemacquireMutex(sema: Ptr<u32>, _lifo: bool, _skip: isize) {
    super::sync::semacquire(&sema)
}
pub fn runtime_Semrelease(sema: Ptr<u32>, _handoff: bool, _skip: isize) {
    super::sync::semrelease(&sema)
}
/// Spinning only pays with other processors running goroutines; a waiter
/// here sleeps at once.
pub fn runtime_canSpin(_i: isize) -> bool {
    false
}
pub fn runtime_doSpin() {
    std::hint::spin_loop()
}
pub fn runtime_nanotime() -> i64 {
    super::nanotime()
}
pub fn runtime_rand() -> u64 {
    super::rand64()
}
pub fn fatal(s: GoString) {
    super::fatal(&s)
}
pub fn throw(s: GoString) {
    super::fatal(&s)
}
