#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
mod types;
use types::*;

use std::cell::{RefCell};
use std::rc::{Rc};

pub fn take_reloc(k: Rc<RefCell<Option<RelocKind>>>) -> i64 {
    (*Rc::new(RefCell::new(Some((*(*k.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap())
}

fn main() {
    go_install_panic_exit();
    let mut e: Rc<RefCell<Option<Encoder>>> = Rc::new(RefCell::new(Some(Default::default())));
    println!("{}", format!("{}", take_reloc(Rc::new(RefCell::new(Some(RelocKind(Rc::new(RefCell::new(Some(RELOC_META as i32))))))))));
    println!("{}", format!("{}", { let __recv = e.clone(); let __recv_ptr: *const Encoder = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const Encoder }; let __result = unsafe { &*__recv_ptr }.sync(Rc::new(RefCell::new(Some(SyncMarker(Rc::new(RefCell::new(Some(SYNC_BOOL as i64)))))))); __result }));
    println!("{}", format!("{}", { let __recv = e.clone(); let __recv_ptr: *const Encoder = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const Encoder }; let __result = unsafe { &*__recv_ptr }.call_sync(); __result }));
}