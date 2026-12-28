use super::place::Place;

pub struct Ptr<T> {
    at: *mut T,
}

unsafe impl<T: Send> Send for Ptr<T> {}
unsafe impl<T: Send> Sync for Ptr<T> {}

impl<T> Clone for Ptr<T> {
    fn clone(&self) -> Ptr<T> {
        Ptr { at: self.at }
    }
}

impl<T> Default for Ptr<T> {
    fn default() -> Ptr<T> {
        Ptr {
            at: std::ptr::null_mut(),
        }
    }
}

impl<T> PartialEq for Ptr<T> {
    fn eq(&self, other: &Ptr<T>) -> bool {
        self.at == other.at
    }
}

impl<T: Send + 'static> Ptr<T> {
    pub fn new(value: T) -> Ptr<T> {
        Ptr {
            at: Box::leak(Box::new(Place::new(value))).at(),
        }
    }
}

impl<T> Ptr<T> {
    pub(crate) fn into(at: *mut T) -> Ptr<T> {
        Ptr { at }
    }

    pub fn is_nil(&self) -> bool {
        self.at.is_null()
    }

    pub fn at(&self) -> *mut T {
        assert!(!self.is_nil(), "invalid memory address or nil pointer dereference");
        self.at
    }

    pub fn share(&self) -> Ptr<T> {
        self.clone()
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

impl<T> std::fmt::Pointer for Ptr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.at.fmt(f)
    }
}

#[macro_export]
macro_rules! get {
    ($p:ident.$field:ident) => {
        unsafe { (*$p.at()).$field.clone() }
    };
    ($p:ident.$field:ident[$i:expr]) => {
        unsafe { (*$p.at()).$field[$i].clone() }
    };
}

#[macro_export]
macro_rules! set {
    ($p:ident.$field:ident = $value:expr) => {{
        let value = $value;
        unsafe { (*$p.at()).$field = value }
    }};
    ($p:ident.$field:ident[$i:expr] = $value:expr) => {{
        let value = $value;
        unsafe { (*$p.at()).$field[$i] = value }
    }};
}
