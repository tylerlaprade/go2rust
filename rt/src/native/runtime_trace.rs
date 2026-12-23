//! runtime/trace's runtime hooks. The package is translated from its Go
//! source. The execution tracer is not implemented (runtime.StartTrace
//! fails), so user annotations are dropped, as Go drops them while
//! tracing is off.

use crate::string::GoString;

pub fn userTaskCreate(_id: u64, _parent_id: u64, _task_type: GoString) {}

pub fn userTaskEnd(_id: u64) {}

pub fn userRegion(_id: u64, _mode: u64, _region_type: GoString) {}

pub fn userLog(_id: u64, _category: GoString, _message: GoString) {}

pub fn runtime_traceClockNow() -> u64 {
    super::nanotime() as u64 / 64
}

pub fn runtime_traceClockUnitsPerSecond() -> u64 {
    1_000_000_000 / 64
}

pub fn runtime_traceAdvance(_stop_trace: bool) {}
