#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
include!("__go2rust_helpers.rs");
mod methods;
mod types;
use methods::*;
use types::*;

use std::cell::{RefCell};
use std::error::Error as StdError;
use std::rc::{Rc};

fn main() {
    go_install_panic_exit();
    let mut pointer = Rc::new(RefCell::new(Some(splitError { code: Rc::new(RefCell::new(Some(7))), ..Default::default() })));
    let mut err: Rc<RefCell<Option<Rc<dyn StdError>>>> = Rc::new(RefCell::new(Some(Rc::new((*pointer.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)));
    let (mut asserted, mut ok) = ({
        let val = err.clone();
        let guard = val.borrow();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<splitError>() {
                (Rc::new(RefCell::new(Some(typed_val.clone()))), true)
            } else {
                (Rc::new(RefCell::new(None::<splitError>)), false)
            }
        } else {
            (Rc::new(RefCell::new(None::<splitError>)), false)
        }
    });
    println!("{} {} {} {}", format!("{}", { let __left = err.clone(); let __right = (Rc::new(RefCell::new(Some(Rc::new((*pointer.borrow().as_ref().unwrap()).clone()) as Rc<dyn StdError>)))).clone(); let __same_handle = Rc::ptr_eq(&__left, &__right); let __eq = if __same_handle { true } else { let __left_guard = __left.borrow(); let __right_guard = __right.borrow(); match (__left_guard.as_ref(), __right_guard.as_ref()) { (Some(__l), Some(__r)) => std::ptr::addr_eq(&**__l, &**__r), (None, None) => true, _ => false } }; __eq }), format!("{}", ok), format!("{}", { let __left = asserted.clone(); let __right = pointer.clone(); let __both_nil = (*__left.borrow()).is_none() && (*__right.borrow()).is_none(); let __eq = __both_nil || Rc::ptr_eq(&__left, &__right) || { let __left_id = __left.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.code) as *const () as usize); let __right_id = __right.borrow().as_ref().map(|__v| Rc::as_ptr(&__v.code) as *const () as usize); __left_id.is_some() && __left_id == __right_id }; __eq }), format!("{}", (*Rc::new(RefCell::new(Some(format!("{}", err.borrow().as_ref().unwrap())))).borrow().as_ref().unwrap())));
}