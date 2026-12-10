//! internal/godebug's runtime hooks.

use crate::func::Func;
use crate::mem::UPtr;
use crate::string::GoString;

/// The runtime reads metrics through these; nothing reads them here.
pub fn registerMetric(_name: GoString, _read: Func<dyn Fn() -> u64 + Send + Sync>) {}

pub fn setNewIncNonDefault(_newInc: Func<dyn Fn(GoString) -> Func<dyn Fn() + Send + Sync> + Send + Sync>) {}

/// Go's runtime hands the GODEBUG settings to `update` as soon as it is
/// registered: the built-in defaults, then the environment's.
pub fn setUpdate(update: Func<dyn Fn(GoString, GoString) + Send + Sync>) {
    let env = std::env::var_os("GODEBUG").map(|v| v.into_encoded_bytes()).unwrap_or_default();
    update.get()(GoString::lit(""), GoString::from_vec(env));
}

pub fn write(fd: usize, p: UPtr, n: i32) -> i32 {
    use super::internal_runtime_syscall::{call, nr};
    match call(nr::WRITE, &[fd, p.p as usize, n as usize]) {
        Ok(r) => r as i32,
        Err(e) => -(e as i32),
    }
}
