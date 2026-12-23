//! internal/godebug's runtime hooks.

use crate::func::Func;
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

pub use crate::platform::debug_write as write;
