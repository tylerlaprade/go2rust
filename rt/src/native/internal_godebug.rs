//! internal/godebug's runtime hooks.

use crate::func::Func;
use crate::mem::UPtr;
use crate::string::GoString;
use crate::types::Uintptr;

pub fn registerMetric(name: GoString, read: Func<dyn Fn() -> u64 + Send + Sync>) {
    crate::godebug::count_with(name, read);
}

pub fn setNewIncNonDefault(newInc: Func<dyn Fn(GoString) -> Func<dyn Fn() + Send + Sync> + Send + Sync>) {
    crate::godebug::count_panics_with_nil(newInc.get()(GoString::lit("panicnil")));
    if super::runtime::a_limit_is_ignored() {
        newInc.get()(GoString::lit("containermaxprocs")).get()();
    }
}

pub fn setUpdate(update: Func<dyn Fn(GoString, GoString) + Send + Sync>) {
    crate::godebug::tell(update);
}

pub fn write(Uintptr(fd): Uintptr, p: UPtr, n: i32) -> i32 {
    crate::platform::debug_write(fd, p, n)
}
