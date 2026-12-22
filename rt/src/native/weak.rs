use std::collections::HashMap;
use std::sync::Mutex;

use crate::gc::Weak;
use crate::mem::UPtr;

struct Handles {
    by_address: HashMap<usize, Weak>,
    sweep_at: usize,
}

static HANDLES: Mutex<Option<Handles>> = Mutex::new(None);

pub fn runtime_registerWeakPointer(p: UPtr) -> UPtr {
    let mut handles = HANDLES.lock().unwrap_or_else(|e| e.into_inner());
    let handles = handles.get_or_insert_with(|| Handles { by_address: HashMap::new(), sweep_at: 1024 });
    let hidden = !(p.p as usize);
    if let Some(handle) = handles.by_address.get(&hidden).filter(|handle| !handle.get().is_null()) {
        return handle.raw();
    }
    if handles.by_address.len() >= handles.sweep_at {
        handles.by_address.retain(|_, handle| !handle.get().is_null());
        handles.sweep_at = 1024.max(2 * handles.by_address.len());
    }
    let handle = Weak::new(p.p);
    let raw = handle.raw();
    handles.by_address.insert(hidden, handle);
    raw
}

pub fn runtime_makeStrongFromWeak(handle: UPtr) -> UPtr {
    UPtr { p: Weak::from_raw(handle).upgrade() }
}
