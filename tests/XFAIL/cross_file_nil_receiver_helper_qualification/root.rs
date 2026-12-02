use crate::{GoSlice, GoSliceAppendBoxed, GoSliceFromSlice, GoSliceHeader, Vec};

use std::cell::{RefCell};
use std::fmt::{Display, Formatter};
use std::rc::{Rc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
#[derive(Debug, Clone, Default)]
pub struct rootError {
}

impl rootError {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for rootError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


pub fn call_root(receiver: Rc<RefCell<Option<rootError>>>) -> Rc<RefCell<Option<String>>> {
    { let __recv = receiver.clone(); let __recv_ptr: *const rootError = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const rootError }; let __result = unsafe { &*__recv_ptr }.error(); __result }
}