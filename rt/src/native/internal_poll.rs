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
