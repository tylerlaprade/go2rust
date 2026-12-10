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
pub fn runtime_pollOpen(_fd: usize) -> (usize, isize) {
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
pub fn runtime_pollClose(_ctx: usize) {
    no_poller("runtime_pollClose")
}
pub fn runtime_pollWait(_ctx: usize, _mode: isize) -> isize {
    no_poller("runtime_pollWait")
}
pub fn runtime_pollWaitCanceled(_ctx: usize, _mode: isize) {
    no_poller("runtime_pollWaitCanceled")
}
pub fn runtime_pollReset(_ctx: usize, _mode: isize) -> isize {
    no_poller("runtime_pollReset")
}
pub fn runtime_pollSetDeadline(_ctx: usize, _d: i64, _mode: isize) {
    no_poller("runtime_pollSetDeadline")
}
pub fn runtime_pollUnblock(_ctx: usize) {
    no_poller("runtime_pollUnblock")
}
pub fn runtime_isPollServerDescriptor(_fd: usize) -> bool {
    false
}
