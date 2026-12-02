use crate::{GoSlice, GoSliceAppendBoxed, GoSliceFromSlice, GoSliceHeader, Vec};

use std::cell::{RefCell};
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::rc::{Rc};

#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
#[derive(Debug, Clone, Default)]
pub struct siblingError {
}

impl siblingError {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for siblingError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().borrow().as_ref().unwrap()))
    }
}


impl siblingError {
    pub fn error(&self) -> Rc<RefCell<Option<String>>> {
        if false {
        return Rc::new(RefCell::new(Some("sibling-nil".to_string())));
    }
        Rc::new(RefCell::new(Some("sibling".to_string())))
    }
}

impl StdError for siblingError {}


pub fn __go_nil_recv_sibling_error_error(receiver: Rc<RefCell<Option<siblingError>>>) -> Rc<RefCell<Option<String>>> {
    if { let __nil_result = (*receiver.borrow()).is_none(); __nil_result } {
        return Rc::new(RefCell::new(Some("sibling-nil".to_string())));
    }
    Rc::new(RefCell::new(Some("sibling".to_string())))
}