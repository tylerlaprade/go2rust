#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
mod counter_step;
mod counter_value;
mod iface;
use counter_step::*;
use counter_value::*;
use iface::*;

use std::cell::{RefCell};
use std::rc::{Rc};

pub fn run(s: Rc<RefCell<Option<Box<dyn Stepper>>>>) -> i64 {
    { let __recv = s.clone(); let __recv_ptr: *mut Box<dyn Stepper> = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Stepper> }; let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    { let __recv = s.clone(); let __recv_ptr: *mut Box<dyn Stepper> = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Box<dyn Stepper> }; let __result = unsafe { &mut *__recv_ptr }.step(); __result };
    { let __recv = (*s.borrow().as_ref().unwrap()).__go_clone_box_stepper(); let __result = __recv.value(); __result }
}

fn main() {
    go_install_panic_exit();
    println!("{}", format!("{}", run(Rc::new(RefCell::new(Some(Box::new(crate::counter_step::CounterPtr(Rc::new(RefCell::new(Some(Counter { n: Rc::new(RefCell::new(Some(0))) }))).clone())) as Box<dyn Stepper>))))));
}