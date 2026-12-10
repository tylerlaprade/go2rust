//! internal/poll's runtime hooks. There is no network poller: every
//! goroutine is a thread, so files stay in blocking mode, as Go keeps
//! files the poller cannot watch.

use crate::mem::Ptr;

pub fn runtime_Semacquire(sema: Ptr<u32>) {
    super::sync::semacquire(&sema)
}
pub fn runtime_Semrelease(sema: Ptr<u32>) {
    super::sync::semrelease(&sema)
}

pub fn runtime_pollServerInit() {}

/// Registering a descriptor fails, with EPERM as epoll gives for a
/// regular file, so internal/poll uses it in blocking mode.
pub fn runtime_pollOpen(_fd: u64) -> (u64, i64) {
    (0, 1)
}

pub fn runtimeNano() -> i64 {
    super::nanotime()
}

fn no_poller(what: &str) -> ! {
    super::fatal(&crate::string::GoString::from_str(&format!("internal/poll: {what} without a poller")))
}

// No descriptor is ever registered (runtime_pollOpen fails), and
// internal/poll calls these only for registered ones.
pub fn runtime_pollClose(_ctx: u64) {
    no_poller("runtime_pollClose")
}
pub fn runtime_pollWait(_ctx: u64, _mode: i64) -> i64 {
    no_poller("runtime_pollWait")
}
pub fn runtime_pollWaitCanceled(_ctx: u64, _mode: i64) {
    no_poller("runtime_pollWaitCanceled")
}
pub fn runtime_pollReset(_ctx: u64, _mode: i64) -> i64 {
    no_poller("runtime_pollReset")
}
pub fn runtime_pollSetDeadline(_ctx: u64, _d: i64, _mode: i64) {
    no_poller("runtime_pollSetDeadline")
}
pub fn runtime_pollUnblock(_ctx: u64) {
    no_poller("runtime_pollUnblock")
}
pub fn runtime_isPollServerDescriptor(_fd: u64) -> bool {
    false
}
