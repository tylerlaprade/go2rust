use crate::bubble::{self, Bubble};
use crate::func::Func;
use crate::iface::Iface;
use crate::mem::{UPtr, Zero};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub fn Run(f: Func<dyn Fn() + Send + Sync>) {
    bubble::run(f)
}

pub fn Wait() {
    bubble::wait()
}

pub fn IsInBubble() -> bool {
    bubble::current().is_some()
}

pub fn isInBubble() -> bool {
    IsInBubble()
}

pub fn activeBubbles() -> super::internal_runtime_atomic::Int32 {
    super::internal_runtime_atomic::Int32 { v: 1 }
}

pub fn acquire() -> Iface {
    match bubble::current() {
        Some(b) => {
            b.acquire();
            Iface::new(UPtr { p: b as *const Bubble as *mut u8 })
        }
        None => Zero::zero(),
    }
}

fn acquired(b: &Iface) -> &'static Bubble {
    let p = b.val().downcast_ref::<UPtr>().expect("go2rust: a synctest bubble acquire did not make");
    unsafe { &*(p.p as *const Bubble) }
}

pub fn release(b: Iface) {
    acquired(&b).release()
}

pub fn inBubble(b: Iface, f: Func<dyn Fn() + Send + Sync>) {
    bubble::within(acquired(&b), f)
}

type Associations = HashMap<usize, (crate::gc::Weak, u32)>;
static ASSOCIATIONS: LazyLock<Mutex<Associations>> = LazyLock::new(Default::default);

pub fn associate(p: UPtr) -> isize {
    if !crate::gc::on_heap(p.p) {
        return 0;
    }
    let id = bubble::current_id();
    let mut table = ASSOCIATIONS.lock().unwrap_or_else(|e| e.into_inner());
    table.retain(|_, (weak, _)| !weak.get().is_null());
    let (_, owner) = table.entry(!(p.p as usize)).or_insert_with(|| (crate::gc::Weak::new(p.p), id));
    if *owner == id { 1 } else { 2 }
}

pub fn disassociate(p: UPtr) {
    ASSOCIATIONS.lock().unwrap_or_else(|e| e.into_inner()).remove(&!(p.p as usize));
}

pub fn isAssociated(p: UPtr) -> bool {
    let table = ASSOCIATIONS.lock().unwrap_or_else(|e| e.into_inner());
    table.get(&!(p.p as usize)).is_some_and(|(weak, id)| weak.get() == p.p && *id == bubble::current_id())
}
