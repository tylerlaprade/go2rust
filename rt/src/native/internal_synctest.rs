use crate::bubble::{self, Bubble};
use crate::func::Func;
use crate::iface::Iface;
use crate::mem::{UPtr, Zero};
use crate::string::GoString;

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

fn only_sync() -> ! {
    super::fatal(&GoString::lit("go2rust: internal/synctest's associations are sync's alone"))
}

pub fn associate(_p: UPtr) -> isize {
    only_sync()
}

pub fn disassociate(_p: UPtr) {
    only_sync()
}

pub fn isAssociated(_p: UPtr) -> bool {
    only_sync()
}
