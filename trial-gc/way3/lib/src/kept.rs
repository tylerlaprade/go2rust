use std::mem::{ManuallyDrop, transmute_copy};
use std::sync::Arc;

pub struct Kept<T: ?Sized>([usize; 2], std::marker::PhantomData<Arc<T>>);

impl<T: ?Sized> Kept<T> {
    pub const NONE: Kept<T> = Kept([0, 0], std::marker::PhantomData);

    pub fn new(owner: Arc<T>) -> Kept<T> {
        const { assert!(size_of::<Arc<T>>() == size_of::<[usize; 2]>()) };
        let owner = ManuallyDrop::new(owner);
        Kept(unsafe { transmute_copy(&owner) }, std::marker::PhantomData)
    }

    pub fn owner(&self) -> Option<&Arc<T>> {
        (self.0[0] != 0).then(|| unsafe { &*(&raw const self.0).cast() })
    }

    pub fn take(&mut self) -> Option<Arc<T>> {
        let words = std::mem::replace(&mut self.0, [0, 0]);
        (words[0] != 0).then(|| unsafe { transmute_copy(&words) })
    }
}

impl<T: ?Sized> Clone for Kept<T> {
    fn clone(&self) -> Kept<T> {
        self.owner().map_or(Kept::NONE, |owner| Kept::new(owner.clone()))
    }
}

impl<T: ?Sized> Drop for Kept<T> {
    fn drop(&mut self) {
        drop(self.take());
    }
}
