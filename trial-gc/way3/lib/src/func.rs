use std::ops::Deref;
use std::sync::Arc;

use super::kept::Kept;

pub struct Func<F: ?Sized>(Kept<F>);

impl<F: ?Sized> Func<F> {
    pub fn of(function: Arc<F>) -> Func<F> {
        Func(Kept::new(function))
    }

    pub fn is_nil(&self) -> bool {
        self.0.owner().is_none()
    }
}

impl<F: ?Sized> Deref for Func<F> {
    type Target = F;

    fn deref(&self) -> &F {
        self.0.owner().expect("invalid memory address or nil pointer dereference")
    }
}

impl<F: ?Sized> Clone for Func<F> {
    fn clone(&self) -> Func<F> {
        Func(self.0.clone())
    }
}

impl<F: ?Sized> Default for Func<F> {
    fn default() -> Func<F> {
        Func(Kept::NONE)
    }
}
