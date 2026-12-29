pub use super::sync::{fatal, runtime_SemacquireRWMutex as runtime_SemacquireMutex, runtime_Semrelease, throw};

pub fn runtime_canSpin(i: isize) -> bool {
    crate::sched::can_spin(i as usize)
}

pub fn runtime_doSpin() {
    crate::sched::do_spin()
}

pub fn runtime_nanotime() -> i64 {
    super::nanotime()
}

pub fn runtime_rand() -> u64 {
    super::rand64()
}
