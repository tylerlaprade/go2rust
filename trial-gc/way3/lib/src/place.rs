use std::cell::UnsafeCell;

#[derive(Default)]
pub struct Place<T>(UnsafeCell<T>);

unsafe impl<T: Send> Send for Place<T> {}
unsafe impl<T: Send> Sync for Place<T> {}

impl<T> Place<T> {
    pub fn new(value: T) -> Place<T> {
        Place(UnsafeCell::new(value))
    }

    pub fn at(&self) -> *mut T {
        self.0.get()
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        unsafe { (*self.at()).clone() }
    }

    pub fn set(&self, value: T) {
        drop(unsafe { std::ptr::replace(self.at(), value) });
    }
}
