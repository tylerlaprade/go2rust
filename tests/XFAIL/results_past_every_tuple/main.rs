#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
use std::error::Error as StdError;
use std::fmt::{Display};
use std::rc::{Rc};

/// A Go slice: an offset, a length and a capacity over a backing array that
/// every slice made from it shares. Every name below that a binding uses
/// starts with __, so no package-level variable of the program shadows it.
pub struct GoSlice<T> {
    backing: std::sync::Arc<std::cell::UnsafeCell<GoSliceStore<T>>>,
    off: usize,
    len: usize,
    cap: usize,
    /// Whether this is the nil slice. A slice variable's nil is the None in
    /// its cell; this one is for slices held bare, such as the elements of
    /// a [][]byte, whose zero value is nil too.
    nil: bool,
}

/// A slice's backing array: one the slices own, or the elements of a Go
/// array held in a cell, which a[lo:hi] slices in place. The cell is kept
/// alive by the slice, so the elements do not move while it is held.
#[allow(dead_code)]
pub enum GoSliceStore<T> {
    Owned(std::vec::Vec<T>),
    Array { ptr: *mut T, len: usize, owner: Box<dyn std::any::Any> },
}

unsafe impl<T: Send> Send for GoSlice<T> {}
unsafe impl<T: Send + Sync> Sync for GoSlice<T> {}

/// The prelude's Vec and vec! are Go slices in generated code.
pub type Vec<T> = GoSlice<T>;

impl<T> Clone for GoSlice<T> {
    /// Copies the header. The copy shares the elements, as a Go slice
    /// assignment does.
    fn clone(&self) -> Self {
        GoSlice { backing: self.backing.clone(), off: self.off, len: self.len, cap: self.cap, nil: self.nil }
    }
}

impl<T> GoSlice<T> {
    pub fn new() -> Self {
        Self::from(std::vec::Vec::new())
    }

    pub fn with_capacity(__cap: usize) -> Self {
        GoSlice { backing: std::sync::Arc::from(std::cell::UnsafeCell::new(GoSliceStore::Owned(std::vec::Vec::with_capacity(__cap)))), off: 0, len: 0, cap: __cap, nil: false }
    }

    /// The nil slice: no elements, no backing array of its own.
    pub fn nil() -> Self {
        GoSlice { backing: std::sync::Arc::from(std::cell::UnsafeCell::new(GoSliceStore::Owned(std::vec::Vec::new()))), off: 0, len: 0, cap: 0, nil: true }
    }

    /// Go's s == nil.
    pub fn is_nil(&self) -> bool {
        self.nil
    }

    fn backing_ref(&self) -> &[T] {
        match unsafe { &*self.backing.get() } {
            GoSliceStore::Owned(__elems) => __elems,
            GoSliceStore::Array { ptr, len, .. } => unsafe { std::slice::from_raw_parts(*ptr, *len) },
        }
    }

    #[allow(clippy::mut_from_ref)]
    fn backing_mut(&self) -> &mut [T] {
        match unsafe { &mut *self.backing.get() } {
            GoSliceStore::Owned(__elems) => __elems,
            GoSliceStore::Array { ptr, len, .. } => unsafe { std::slice::from_raw_parts_mut(*ptr, *len) },
        }
    }

    /// The backing Vec, which can grow; None for an array's elements, which
    /// hold every element up to the capacity already.
    #[allow(clippy::mut_from_ref)]
    fn backing_vec(&self) -> Option<&mut std::vec::Vec<T>> {
        match unsafe { &mut *self.backing.get() } {
            GoSliceStore::Owned(__elems) => Some(__elems),
            GoSliceStore::Array { .. } => None,
        }
    }

    pub fn as_slice(&self) -> &[T] {
        &self.backing_ref()[self.off..self.off + self.len]
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        let (__off, __len) = (self.off, self.len);
        &mut self.backing_mut()[__off..__off + __len]
    }

    /// Go's cap(s).
    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Whether two slices share their backing array.
    pub fn shares_backing_with(&self, __other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.backing, &__other.backing)
    }

    /// Go's s[lo:hi].
    pub fn reslice(&self, __lo: usize, __hi: usize) -> Self {
        if __lo > __hi || __hi > self.cap {
            panic!("runtime error: slice bounds out of range [{}:{}] with capacity {}", __lo, __hi, self.cap);
        }
        if self.off + __hi > self.backing_ref().len() {
            panic!("slice [{}:{}] reaches past the elements GoSlice has stored", __lo, __hi);
        }
        GoSlice { backing: self.backing.clone(), off: self.off + __lo, len: __hi - __lo, cap: self.cap - __lo, nil: self.nil }
    }

    /// Go's s[lo:hi:max].
    pub fn reslice3(&self, __lo: usize, __hi: usize, __max: usize) -> Self {
        if __max > self.cap || __hi > __max {
            panic!("runtime error: slice bounds out of range [{}:{}:{}] with capacity {}", __lo, __hi, __max, self.cap);
        }
        let mut __slice = self.reslice(__lo, __hi);
        __slice.cap = __max - __lo;
        __slice
    }

    /// Go's s = s[:n] when n is at most len(s).
    pub fn truncate(&mut self, __n: usize) {
        if __n < self.len {
            self.len = __n;
        }
    }

    /// Go's s = s[:0].
    pub fn clear(&mut self) {
        self.len = 0;
    }

    #[allow(unused_variables)]
    pub fn reserve(&mut self, __additional: usize) {}

    /// Keeps the elements the predicate accepts, in order, at the front.
    pub fn retain<F: FnMut(&T) -> bool>(&mut self, mut __keep: F) {
        let mut __kept = 0;
        {
            let __window = self.as_mut_slice();
            for __index in 0..__window.len() {
                if __keep(&__window[__index]) {
                    __window.swap(__kept, __index);
                    __kept += 1;
                }
            }
        }
        self.len = __kept;
    }

    /// Moves the slice's elements out when no other slice shares them.
    fn take_unique(&mut self) -> Option<std::vec::Vec<T>> {
        let (__off, __len) = (self.off, self.len);
        let __backing = std::sync::Arc::get_mut(&mut self.backing)?;
        let mut __elems = match __backing.get_mut() {
            GoSliceStore::Owned(__elems) => std::mem::take(__elems),
            GoSliceStore::Array { .. } => return None,
        };
        __elems.truncate(__off + __len);
        __elems.drain(..__off);
        Some(__elems)
    }

    fn fresh(__elems: std::vec::Vec<T>, __cap: usize) -> Self {
        let __len = __elems.len();
        GoSlice { backing: std::sync::Arc::from(std::cell::UnsafeCell::new(GoSliceStore::Owned(__elems))), off: 0, len: __len, cap: __cap.max(__len), nil: false }
    }

    /// The capacity Go's append gives a slice that must grow to hold
    /// __needed elements.
    fn grown_cap(&self, __needed: usize) -> usize {
        let __old = self.cap;
        let __doubled = __old + __old;
        if __needed > __doubled {
            return __needed;
        }
        if __old < 256 {
            return __doubled.max(1);
        }
        let mut __grown = __old;
        while __grown < __needed {
            __grown += (__grown + 3 * 256) / 4;
        }
        __grown
    }

    /// Stores a value at index len(s) of the backing array: the in-place
    /// half of Go's append. The backing Vec has room for the capacity, so
    /// pushing onto it never moves elements other slices are reading.
    fn store_at_end(&mut self, __value: T) {
        let __at = self.off + self.len;
        let __backing = self.backing_mut();
        if __at < __backing.len() {
            __backing[__at] = __value;
        } else {
            self.backing_vec().expect("an array's slice stores within the array").push(__value);
        }
        self.len += 1;
        self.nil = false;
    }

    /// append for elements that cannot be copied: when the slice is full and
    /// shares its backing array, the value goes at the end of that array.
    fn push_without_copy(&mut self, __value: T) {
        if self.len < self.cap {
            self.store_at_end(__value);
            return;
        }
        let __cap = self.grown_cap(self.len + 1);
        if let Some(mut __elems) = self.take_unique() {
            __elems.reserve(__cap.saturating_sub(__elems.len()));
            __elems.push(__value);
            *self = Self::fresh(__elems, __cap);
            return;
        }
        self.store_at_end(__value);
        self.cap = self.len;
    }
}

impl<T: 'static> GoSlice<T> {
    /// Go's a[lo:hi:max] of an array a held in a single-threaded cell: a
    /// slice over a's own elements, so a write through either one is seen
    /// through the other.
    pub fn from_array_rc_cell<const N: usize>(__cell: &std::rc::Rc<std::cell::RefCell<Option<[T; N]>>>, __lo: usize, __hi: usize, __max: usize) -> Self {
        let __ptr = match unsafe { &mut *__cell.as_ptr() } {
            Some(__array) => __array.as_mut_ptr(),
            None => panic!("runtime error: invalid memory address or nil pointer dereference"),
        };
        Self::over_array(__ptr, N, Box::new(__cell.clone()), __lo, __hi, __max)
    }

    /// Go's a[lo:hi:max] of an array a held in a goroutine-safe cell.
    pub fn from_array_arc_cell<const N: usize>(__cell: &std::sync::Arc<std::sync::Mutex<Option<[T; N]>>>, __lo: usize, __hi: usize, __max: usize) -> Self {
        let __ptr = match __cell.lock().unwrap_or_else(|__poisoned| __poisoned.into_inner()).as_mut() {
            Some(__array) => __array.as_mut_ptr(),
            None => panic!("runtime error: invalid memory address or nil pointer dereference"),
        };
        Self::over_array(__ptr, N, Box::new(__cell.clone()), __lo, __hi, __max)
    }

    fn over_array(__ptr: *mut T, __len: usize, __owner: Box<dyn std::any::Any>, __lo: usize, __hi: usize, __max: usize) -> Self {
        if __hi > __max || __max > __len {
            panic!("runtime error: slice bounds out of range [:{}] with length {}", __hi.max(__max), __len);
        }
        if __lo > __hi {
            panic!("runtime error: slice bounds out of range [{}:{}]", __lo, __hi);
        }
        GoSlice {
            backing: std::sync::Arc::from(std::cell::UnsafeCell::new(GoSliceStore::Array { ptr: __ptr, len: __len, owner: __owner })),
            off: __lo,
            len: __hi - __lo,
            cap: __max - __lo,
            nil: false,
        }
    }
}

impl<T: Clone + Default> GoSlice<T> {
    /// Go's s[lo:hi:max] for an element type with a zero value. Up to the
    /// capacity the backing array may not have stored the elements, after an
    /// append grew it; in Go they are zero, so the zeros are stored first.
    pub fn reslice3_zeroed(&self, __lo: usize, __hi: usize, __max: usize) -> Self {
        if __hi <= self.cap && __max <= self.cap {
            let __need = self.off + __hi;
            if let Some(__backing) = self.backing_vec() {
                if __need > __backing.len() {
                    __backing.resize(__need, T::default());
                }
            }
        }
        self.reslice3(__lo, __hi, __max)
    }
}

impl<T: Clone> GoSlice<T> {
    /// Go's s = append(s, v): in place while there is capacity, else into a
    /// new backing array.
    pub fn push(&mut self, __value: T) {
        if self.len < self.cap {
            self.store_at_end(__value);
            return;
        }
        let __cap = self.grown_cap(self.len + 1);
        let mut __elems = match self.take_unique() {
            Some(__elems) => __elems,
            None => self.as_slice().to_vec(),
        };
        __elems.reserve(__cap.saturating_sub(__elems.len()));
        __elems.push(__value);
        *self = Self::fresh(__elems, __cap);
    }

    /// Go's append(s, v), leaving s as it was.
    pub fn appended(&self, __value: T) -> Self {
        let mut __result = self.clone();
        __result.push(__value);
        __result
    }

    /// Go's s = append(s, xs...).
    pub fn extend_from_slice(&mut self, __values: &[T]) {
        if self.len + __values.len() <= self.cap {
            for __value in __values {
                self.store_at_end(__value.clone());
            }
            return;
        }
        let __cap = self.grown_cap(self.len + __values.len());
        let mut __elems = match self.take_unique() {
            Some(__elems) => __elems,
            None => self.as_slice().to_vec(),
        };
        __elems.reserve(__cap.saturating_sub(__elems.len()));
        __elems.extend_from_slice(__values);
        *self = Self::fresh(__elems, __cap);
    }

    /// Go's s = append(s, xs...) from values.
    pub fn extend<I: IntoIterator<Item = T>>(&mut self, __values: I) {
        let __values: std::vec::Vec<T> = __values.into_iter().collect();
        self.extend_from_slice(&__values);
    }

    /// Removes and returns the last element: Go's v := s[len(s)-1];
    /// s = s[:len(s)-1].
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let __last = self.as_slice()[self.len - 1].clone();
        self.len -= 1;
        Some(__last)
    }

    pub fn insert(&mut self, __index: usize, __value: T) {
        if __index > self.len {
            panic!("insertion index (is {}) should be <= len (is {})", __index, self.len);
        }
        self.push(__value);
        self.as_mut_slice()[__index..].rotate_right(1);
    }

    pub fn remove(&mut self, __index: usize) -> T {
        let __removed = self.as_slice()[__index].clone();
        self.as_mut_slice()[__index..].rotate_left(1);
        self.len -= 1;
        __removed
    }

    pub fn split_off(&mut self, __at: usize) -> Self {
        let __tail = Self::from(self.as_slice()[__at..].to_vec());
        self.len = __at;
        __tail
    }

    pub fn drain<R: std::ops::RangeBounds<usize>>(&mut self, __range: R) -> std::vec::IntoIter<T> {
        let mut __elems = self.as_slice().to_vec();
        let __drained: std::vec::Vec<T> = __elems.drain(__range).collect();
        let __cap = self.cap;
        *self = Self::fresh(__elems, __cap);
        __drained.into_iter()
    }

    pub fn resize(&mut self, __new_len: usize, __value: T) {
        if __new_len <= self.len {
            self.len = __new_len;
        } else {
            let __more = std::vec::from_elem(__value, __new_len - self.len);
            self.extend_from_slice(&__more);
        }
    }

    pub fn resize_with<F: FnMut() -> T>(&mut self, __new_len: usize, mut __make: F) {
        if __new_len <= self.len {
            self.len = __new_len;
        } else {
            let __more: std::vec::Vec<T> = (self.len..__new_len).map(|_| __make()).collect();
            self.extend_from_slice(&__more);
        }
    }

    pub fn into_std_vec(self) -> std::vec::Vec<T> {
        self.as_slice().to_vec()
    }

    pub fn into_boxed_slice(self) -> Box<[T]> {
        self.as_slice().to_vec().into_boxed_slice()
    }
}

/// The values appended by append(s, xs...) to a slice of interface values:
/// always a slice built for the append, which nothing else holds.
pub trait GoSliceBoxedValues<T> {
    fn into_boxed_values(self) -> std::vec::Vec<T>;
}

impl<T> GoSliceBoxedValues<T> for std::vec::Vec<T> {
    fn into_boxed_values(self) -> std::vec::Vec<T> {
        self
    }
}

impl<T> GoSliceBoxedValues<T> for GoSlice<T> {
    fn into_boxed_values(mut self) -> std::vec::Vec<T> {
        match self.take_unique() {
            Some(__elems) => __elems,
            None => panic!("append of interface values held by another slice"),
        }
    }
}

/// Go's append for interface values, which have no Clone. When the slice
/// is full and shares its backing array, the new element goes at the end of
/// that array instead of into a copy.
pub trait GoSliceAppendBoxed<T> {
    fn push(&mut self, __value: T);
    fn extend<I: GoSliceBoxedValues<T>>(&mut self, __values: I);
}

impl GoSliceAppendBoxed<Box<dyn std::any::Any>> for GoSlice<Box<dyn std::any::Any>> {
    fn push(&mut self, __value: Box<dyn std::any::Any>) {
        self.push_without_copy(__value);
    }
    fn extend<I: GoSliceBoxedValues<Box<dyn std::any::Any>>>(&mut self, __values: I) {
        for __value in __values.into_boxed_values() {
            self.push_without_copy(__value);
        }
    }
}

impl GoSliceAppendBoxed<Box<dyn std::any::Any + Send + Sync>> for GoSlice<Box<dyn std::any::Any + Send + Sync>> {
    fn push(&mut self, __value: Box<dyn std::any::Any + Send + Sync>) {
        self.push_without_copy(__value);
    }
    fn extend<I: GoSliceBoxedValues<Box<dyn std::any::Any + Send + Sync>>>(&mut self, __values: I) {
        for __value in __values.into_boxed_values() {
            self.push_without_copy(__value);
        }
    }
}

/// Reads the header of a slice value, whichever form the value has.
pub trait GoSliceHeader<T> {
    fn go_slice_header(&self) -> Option<GoSlice<T>>;
}

impl<T> GoSliceHeader<T> for GoSlice<T> {
    fn go_slice_header(&self) -> Option<GoSlice<T>> {
        Some(self.clone())
    }
}

impl<T> GoSliceHeader<T> for Option<GoSlice<T>> {
    fn go_slice_header(&self) -> Option<GoSlice<T>> {
        self.clone()
    }
}

impl<T> GoSliceHeader<T> for std::rc::Rc<std::cell::RefCell<Option<GoSlice<T>>>> {
    fn go_slice_header(&self) -> Option<GoSlice<T>> {
        self.borrow().clone()
    }
}

impl<T> GoSliceHeader<T> for std::sync::Arc<std::sync::Mutex<Option<GoSlice<T>>>> {
    fn go_slice_header(&self) -> Option<GoSlice<T>> {
        self.lock().unwrap().clone()
    }
}

/// Copies a Rust slice into a new Go slice.
pub trait GoSliceFromSlice<T> {
    fn to_go_slice(&self) -> GoSlice<T>;
}

impl<T: Clone> GoSliceFromSlice<T> for [T] {
    fn to_go_slice(&self) -> GoSlice<T> {
        GoSlice::from(self.to_vec())
    }
}

impl<T> Default for GoSlice<T> {
    /// A slice's zero value is nil.
    fn default() -> Self {
        Self::nil()
    }
}

impl<T> From<std::vec::Vec<T>> for GoSlice<T> {
    fn from(__elems: std::vec::Vec<T>) -> Self {
        let __len = __elems.len();
        GoSlice { backing: std::sync::Arc::from(std::cell::UnsafeCell::new(GoSliceStore::Owned(__elems))), off: 0, len: __len, cap: __len, nil: false }
    }
}

impl<T: Clone> From<&[T]> for GoSlice<T> {
    fn from(__elems: &[T]) -> Self {
        Self::from(__elems.to_vec())
    }
}

impl<T: Clone> From<&mut [T]> for GoSlice<T> {
    fn from(__elems: &mut [T]) -> Self {
        Self::from(__elems.to_vec())
    }
}

impl<T, const N: usize> From<[T; N]> for GoSlice<T> {
    fn from(__elems: [T; N]) -> Self {
        Self::from(std::vec::Vec::from(__elems))
    }
}

impl From<&str> for GoSlice<u8> {
    fn from(__text: &str) -> Self {
        Self::from(__text.as_bytes().to_vec())
    }
}

impl From<String> for GoSlice<u8> {
    fn from(__text: String) -> Self {
        Self::from(__text.into_bytes())
    }
}

impl<T: Clone> From<GoSlice<T>> for std::vec::Vec<T> {
    fn from(__slice: GoSlice<T>) -> Self {
        __slice.as_slice().to_vec()
    }
}

impl<T> std::ops::Deref for GoSlice<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> std::ops::DerefMut for GoSlice<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T> AsRef<[T]> for GoSlice<T> {
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> AsMut<[T]> for GoSlice<T> {
    fn as_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T> std::borrow::Borrow<[T]> for GoSlice<T> {
    fn borrow(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T> std::borrow::BorrowMut<[T]> for GoSlice<T> {
    fn borrow_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T> std::iter::FromIterator<T> for GoSlice<T> {
    fn from_iter<I: IntoIterator<Item = T>>(__values: I) -> Self {
        Self::from(__values.into_iter().collect::<std::vec::Vec<T>>())
    }
}

impl<T: Clone> IntoIterator for GoSlice<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(mut self) -> Self::IntoIter {
        match self.take_unique() {
            Some(__elems) => __elems.into_iter(),
            None => self.as_slice().to_vec().into_iter(),
        }
    }
}

impl<'a, T> IntoIterator for &'a GoSlice<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<'a, T> IntoIterator for &'a mut GoSlice<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_mut_slice().iter_mut()
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for GoSlice<T> {
    fn fmt(&self, __f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_slice().fmt(__f)
    }
}

/// Go's %v of a slice: the elements' %v between brackets.
impl<T: std::fmt::Display> std::fmt::Display for GoSlice<T> {
    fn fmt(&self, __f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        __f.write_str("[")?;
        for (__index, __value) in self.as_slice().iter().enumerate() {
            if __index > 0 {
                __f.write_str(" ")?;
            }
            write!(__f, "{}", __value)?;
        }
        __f.write_str("]")
    }
}

impl<T: PartialEq> PartialEq for GoSlice<T> {
    fn eq(&self, __other: &Self) -> bool {
        self.as_slice() == __other.as_slice()
    }
}

impl<T: PartialEq> PartialEq<[T]> for GoSlice<T> {
    fn eq(&self, __other: &[T]) -> bool {
        self.as_slice() == __other
    }
}

impl<T: PartialEq> PartialEq<std::vec::Vec<T>> for GoSlice<T> {
    fn eq(&self, __other: &std::vec::Vec<T>) -> bool {
        self.as_slice() == __other.as_slice()
    }
}

impl<T: Eq> Eq for GoSlice<T> {}

impl<T: PartialOrd> PartialOrd for GoSlice<T> {
    fn partial_cmp(&self, __other: &Self) -> Option<std::cmp::Ordering> {
        self.as_slice().partial_cmp(__other.as_slice())
    }
}

impl<T: Ord> Ord for GoSlice<T> {
    fn cmp(&self, __other: &Self) -> std::cmp::Ordering {
        self.as_slice().cmp(__other.as_slice())
    }
}

impl<T: std::hash::Hash> std::hash::Hash for GoSlice<T> {
    fn hash<H: std::hash::Hasher>(&self, __state: &mut H) {
        self.as_slice().hash(__state)
    }
}

impl std::io::Write for GoSlice<u8> {
    fn write(&mut self, __bytes: &[u8]) -> std::io::Result<usize> {
        self.extend_from_slice(__bytes);
        Ok(__bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}


fn format_any(value: &dyn Any) -> String {
    if let Some(v) = value.downcast_ref::<i32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<f64>() {
        go_float_string(*v, false)
    } else if let Some(v) = value.downcast_ref::<f32>() {
        go_float_string(*v as f64, true)
    } else if let Some(v) = value.downcast_ref::<String>() {
        v.clone()
    } else if let Some(v) = value.downcast_ref::<&str>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<bool>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<i16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<isize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u8>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u16>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u32>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<u64>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<usize>() {
        v.to_string()
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn StdError>>>>>() {
        match (*v.borrow()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

/// A panic the runtime raised: recover gives it as an error value, as Go
/// gives its runtime.Error, rather than as its text.
#[derive(Clone, Debug)]
struct GoRuntimeError(pub String);

impl std::fmt::Display for GoRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GoRuntimeError {}

fn go_runtime_error_payload(__text: String) -> Box<dyn Any + Send + Sync> {
    // The text of a runtime error: Go's starts with "runtime error: ", but
    // for a failed type assertion's *runtime.TypeAssertionError and the few
    // its runtime raises as plain errors.
    if __text.starts_with("runtime error: ") || __text.starts_with("interface conversion: ") || matches!(__text.as_str(), "assignment to entry in nil map" | "close of closed channel" | "send on closed channel" | "close of nil channel" | "makechan: size out of range") {
        Box::new(GoRuntimeError(__text))
    } else {
        Box::new(__text)
    }
}

thread_local! {
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send>>> = RefCell::new(None);
    // The value a panic of anything but a string was raised with, which is
    // not Send and so can't be the panic's payload: the payload is its
    // text, and recover() gives back the value itself.
    static __GO_PANIC_VALUE: RefCell<Option<(String, Box<dyn Any>)>> = RefCell::new(None);
}

fn go_panic_value(__value: Box<dyn Any>, __text: String) -> ! {
    __GO_PANIC_VALUE.with(|slot| *slot.borrow_mut() = Some((__text.clone(), __value)));
    std::panic::panic_any(__text)
}

fn go_recover() -> Rc<RefCell<Option<Box<dyn Any>>>> {
    let __payload = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take());
    Rc::new(RefCell::new(__payload.map(|__payload| {
        // A value raised with go_panic_value comes back as itself.
        if let Some((__text, __value)) = __GO_PANIC_VALUE.with(|slot| slot.borrow_mut().take()) {
            let __raised = __payload.downcast_ref::<String>().map(|__payload| *__payload == __text).unwrap_or(false)
                || __payload.downcast_ref::<GoRuntimeError>().map(|__payload| __payload.0 == __text).unwrap_or(false);
            if __raised {
                return __value;
            }
        }
        // A runtime error is recovered as an error value, as Go's runtime.Error.
        match __payload.downcast::<GoRuntimeError>() {
            Ok(__err) => Box::new(Rc::new(RefCell::new(Some(Rc::new(*__err) as Rc<dyn std::error::Error>)))) as Box<dyn Any>,
            Err(__payload) => __payload as Box<dyn Any>,
        }
    })))
}

fn go_store_panic_payload(mut __payload: Box<dyn Any + Send>) {
    // A payload raised again by go_resume_unrecovered_panic arrives boxed
    // once more.
    loop {
        match __payload.downcast::<Box<dyn Any + Send>>() {
            Ok(__inner) => __payload = *__inner,
            Err(__outer) => {
                __payload = __outer;
                break;
            }
        }
    }
    let __payload: Box<dyn Any + Send> = match __payload.downcast::<&'static str>() {
        Ok(__text) => go_runtime_error_payload(go_runtime_error_text(__text.to_string())),
        Err(__payload) => match __payload.downcast::<String>() {
            Ok(__text) => go_runtime_error_payload(go_runtime_error_text_of_string(*__text)),
            Err(__payload) => __payload,
        },
    };
    __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(__payload));
}

thread_local! {
    static __GO_PANIC_HOOK_SILENCE: std::cell::Cell<usize> = std::cell::Cell::new(0);
}

fn go_silence_panic_hook() -> usize {
    static __GO_PANIC_HOOK: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_HOOK.call_once(|| {
        let __previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |__info| {
            if __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.get()) == 0 {
                __previous(__info);
            }
        }));
    });
    __GO_PANIC_HOOK_SILENCE.with(|__depth| {
        let __previous = __depth.get();
        __depth.set(__previous + 1);
        __previous
    })
}

fn go_restore_panic_hook(__previous: usize) {
    __GO_PANIC_HOOK_SILENCE.with(|__depth| __depth.set(__previous));
}

fn go_take_panic_payload() -> Option<Box<dyn Any + Send>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send>>) {
    if let Some(__payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match __payload.downcast::<String>() {
            Ok(__text) => std::panic::panic_any(*__text),
            // panic_any, not resume_unwind: the panic hook must see a panic
            // that nothing recovers, to end the program as Go does.
            Err(__payload) => match __payload.downcast::<GoRuntimeError>() {
                Ok(__err) => std::panic::panic_any(__err.0),
                Err(__payload) => std::panic::panic_any(__payload),
            },
        }
    }
    // This function's panic was recovered. The panic its caller was
    // handling when it ran, if any, is still being handled.
    if __outer.is_some() {
        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = __outer);
    }
}

fn go_install_panic_exit() {
    // Go lets a program call main again; the hook goes in once, so a
    // later call keeps the hook that go_silence_panic_hook wrapped around it.
    static __GO_PANIC_EXIT: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_EXIT.call_once(|| {
        std::panic::set_hook(Box::new(|__info| {
            let __text = go_panic_payload_text(__info.payload());
            {
                use std::io::Write;
                std::io::stdout().flush().ok();
            }
            eprintln!("panic: {}", __text);
            std::process::exit(2);
        }));
    });
}

fn go_panic_payload_text(__payload: &dyn Any) -> String {
    if let Some(__text) = __payload.downcast_ref::<&'static str>() {
        return go_runtime_error_text(__text.to_string());
    }
    if let Some(__text) = __payload.downcast_ref::<String>() {
        return go_runtime_error_text_of_string(__text.clone());
    }
    go_panic_value_text(__payload)
}

fn go_panic_value_text(__payload: &dyn Any) -> String {
    // A boxed payload holds the Go value itself, so its string is printed
    // as it is.
    if let Some(__text) = __payload.downcast_ref::<String>() {
        return __text.clone();
    }
    if let Some(__text) = __payload.downcast_ref::<&'static str>() {
        return __text.to_string();
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send + Sync>>() {
        let __text = go_panic_value_text(&**__inner);
        return __text;
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__err) = __payload.downcast_ref::<std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>>>>() {
        return __err.lock().unwrap().as_ref().map(|__err| __err.to_string()).unwrap_or_else(|| String::from("nil"));
    }
    macro_rules! go_panic_display_text {
        ($($t:ty),*) => {
            $(if let Some(__value) = __payload.downcast_ref::<$t>() {
                return __value.to_string();
            })*
        };
    }
    go_panic_display_text!(i64, i32, i16, i8, u64, u32, u16, u8, usize, isize, bool, char);
    let __float = __payload
        .downcast_ref::<f64>()
        .map(|__value| (format!("{:e}", __value), __value.to_string()))
        .or_else(|| __payload.downcast_ref::<f32>().map(|__value| (format!("{:e}", __value), __value.to_string())));
    if let Some((__scientific, __plain)) = __float {
        let Some((__digits, __exponent)) = __scientific.split_once('e') else {
            return __plain.replace("inf", "Inf").replacen("Inf", if __plain.starts_with('-') { "Inf" } else { "+Inf" }, 1);
        };
        let __exponent: i32 = __exponent.parse().unwrap();
        if (-4..6).contains(&__exponent) {
            return __plain;
        }
        return format!("{}e{}{:02}", __digits, if __exponent < 0 { '-' } else { '+' }, __exponent.abs());
    }
    String::from(GO_UNPRINTABLE_PANIC_VALUE)
}

const GO_UNPRINTABLE_PANIC_VALUE: &str = "(unprintable panic value)";

fn go_runtime_error_text(__text: String) -> String {
    if __text == "attempt to divide by zero" || __text == "attempt to calculate the remainder with a divisor of zero" {
        return "runtime error: integer divide by zero".to_string();
    }
    if let Some(__rest) = __text.strip_prefix("index out of bounds: the len is ") {
        if let Some((__len, __index)) = __rest.split_once(" but the index is ") {
            return format!("runtime error: index out of range [{}] with length {}", __index, __len);
        }
    }
    // A nil pointer's cell is empty, so reading through it unwraps None.
    if __text == "called `Option::unwrap()` on a `None` value" || __text == "nil pointer dereference" || __text == "invalid memory address or nil pointer dereference" {
        return "runtime error: invalid memory address or nil pointer dereference".to_string();
    }
    __text
}

fn go_runtime_error_text_of_string(__text: String) -> String {
    // panic(s) in Go raises a String, and so does a runtime error whose text
    // Rust formats: an index out of range, or a nil pointer read through
    // expect(). The constant runtime errors arrive as a &'static str, so a
    // Go string that reads like one keeps its text.
    if __text.starts_with("index out of bounds: ") || __text == "nil pointer dereference" || __text == "invalid memory address or nil pointer dereference" {
        return go_runtime_error_text(__text);
    }
    __text
}

fn go_float_string(__value: f64, __single: bool) -> String {
    // The names are prefixed: this helper is at the crate root, where a Go
    // package variable of the same name would be a static it cannot shadow.
    if __value.is_nan() {
        return "NaN".to_string();
    }
    if __value.is_infinite() {
        return if __value < 0.0 { "-Inf".to_string() } else { "+Inf".to_string() };
    }
    let __sign = if __value.is_sign_negative() { "-" } else { "" };
    let __shortest = if __single { format!("{:e}", __value.abs() as f32) } else { format!("{:e}", __value.abs()) };
    let (__mantissa, __exponent_text) = __shortest.split_once('e').unwrap();
    let __digits: String = __mantissa.chars().filter(|__c| __c.is_ascii_digit()).collect();
    let __exponent: i32 = __exponent_text.parse().unwrap();
    if __exponent < -4 || __exponent >= 6 {
        let mut __text = String::from(__sign);
        __text.push_str(&__digits[..1]);
        if __digits.len() > 1 {
            __text.push('.');
            __text.push_str(&__digits[1..]);
        }
        __text.push('e');
        __text.push(if __exponent < 0 { '-' } else { '+' });
        __text.push_str(&format!("{:02}", __exponent.abs()));
        return __text;
    }
    if __exponent < 0 {
        return format!("{}0.{}{}", __sign, "0".repeat((-__exponent - 1) as usize), __digits);
    }
    let __whole = (__exponent + 1) as usize;
    if __digits.len() <= __whole {
        return format!("{}{}{}", __sign, __digits, "0".repeat(__whole - __digits.len()));
    }
    format!("{}{}.{}", __sign, &__digits[..__whole], &__digits[__whole..])
}

// A value inside a slice or a map prints as fmt prints it: a float through
// go_float_string, anything else through its Display. The element type may
// borrow, so it is recognized by name rather than by TypeId.
fn go_display_value<T: Display>(__value: &T) -> String {
    let __name = std::any::type_name::<T>();
    if __name == "f64" {
        // T is f64.
        return go_float_string(unsafe { *(__value as *const T as *const f64) }, false);
    }
    if __name == "f32" {
        // T is f32.
        return go_float_string(unsafe { *(__value as *const T as *const f32) } as f64, true);
    }
    __value.to_string()
}

pub fn done() {
    {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.borrow()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            println!("{} {}", format!("{}", "recovered".to_string()), format!("{}", match r.borrow().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }));;
        }
    }
}

pub fn next(n: Rc<RefCell<Option<i64>>>) -> i64 {
    { let mut guard = n.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1); }
    { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v }
}

pub fn unnamed32(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("unnamed32"));
    }
        {
        let __return_value = ({ let __arg_value = (*n.borrow().as_ref().unwrap()); __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 1; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 2; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 3; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 4; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 5; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 6; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 7; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 8; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 9; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 10; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 11; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 12; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 13; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 14; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 15; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 16; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 17; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 18; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 19; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 20; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 21; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 22; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 23; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 24; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 25; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 26; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 27; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 28; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 29; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 30; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 31; __arg_value });
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            (0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64)
        }
    }
}

pub fn named32(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut r0: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r1: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r2: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r3: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r4: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r5: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r6: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r7: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r8: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r9: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r10: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r11: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r12: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r13: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r14: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r15: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r16: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r17: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r18: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r19: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r20: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r21: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r22: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r23: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r24: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r25: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r26: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r27: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r28: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r29: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r30: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r31: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        { let new_val = 100; *r1.borrow_mut() = Some(new_val); };
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("named32"));
    }
        if (*n.borrow().as_ref().unwrap()) == 0 {
        { let new_val = 7; *r31.borrow_mut() = Some(new_val); };
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()));
    }
    }
        {
        { let new_val = next(n.clone()); *r0.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 1; *r1.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 2; *r2.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 3; *r3.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 4; *r4.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 5; *r5.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 6; *r6.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 7; *r7.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 8; *r8.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 9; *r9.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 10; *r10.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 11; *r11.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 12; *r12.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 13; *r13.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 14; *r14.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 15; *r15.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 16; *r16.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 17; *r17.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 18; *r18.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 19; *r19.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 20; *r20.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 21; *r21.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 22; *r22.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 23; *r23.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 24; *r24.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 25; *r25.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 26; *r26.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 27; *r27.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 28; *r28.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 29; *r29.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 30; *r30.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 31; *r31.borrow_mut() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()));
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()))
        }
    }
}

pub fn changed32(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut r0: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r1: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r2: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r3: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r4: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r5: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r6: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r7: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r8: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r9: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r10: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r11: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r12: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r13: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r14: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r15: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r16: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r17: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r18: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r19: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r20: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r21: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r22: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r23: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r24: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r25: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r26: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r27: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r28: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r29: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r30: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r31: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut r2_defer_captured = r2.clone(); let mut r31_defer_captured = r31.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        let mut r2_defer_captured = r2_defer_captured.clone();
        let mut r31_defer_captured = r31_defer_captured.clone();
        {
            let __tmp_0 = (*r31_defer_captured.borrow().as_ref().unwrap()).clone();
            let __tmp_1 = (*r2_defer_captured.borrow().as_ref().unwrap()).clone();
            *r2_defer_captured.borrow_mut() = Some(__tmp_0);
            *r31_defer_captured.borrow_mut() = Some(__tmp_1);
        };
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("changed32"));
    }
        {
        { let new_val = n.borrow().as_ref().unwrap().clone(); *r0.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 1; *r1.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 2; *r2.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 3; *r3.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 4; *r4.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 5; *r5.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 6; *r6.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 7; *r7.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 8; *r8.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 9; *r9.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 10; *r10.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 11; *r11.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 12; *r12.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 13; *r13.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 14; *r14.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 15; *r15.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 16; *r16.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 17; *r17.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 18; *r18.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 19; *r19.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 20; *r20.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 21; *r21.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 22; *r22.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 23; *r23.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 24; *r24.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 25; *r25.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 26; *r26.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 27; *r27.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 28; *r28.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 29; *r29.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 30; *r30.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 31; *r31.borrow_mut() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()));
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()))
        }
    }
}

pub fn passed_on32(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut r0: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r1: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r2: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r3: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r4: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r5: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r6: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r7: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r8: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r9: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r10: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r11: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r12: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r13: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r14: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r15: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r16: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r17: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r18: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r19: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r20: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r21: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r22: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r23: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r24: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r25: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r26: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r27: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r28: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r29: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r30: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r31: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("passedOn32"));
    }
        {
        let (mut __return_0, mut __return_1, mut __return_2, mut __return_3, mut __return_4, mut __return_5, mut __return_6, mut __return_7, mut __return_8, mut __return_9, mut __return_10, mut __return_11, mut __return_12, mut __return_13, mut __return_14, mut __return_15, mut __return_16, mut __return_17, mut __return_18, mut __return_19, mut __return_20, mut __return_21, mut __return_22, mut __return_23, mut __return_24, mut __return_25, mut __return_26, mut __return_27, mut __return_28, mut __return_29, mut __return_30, mut __return_31) = unnamed32(Rc::new(RefCell::new(Some({ let __arg_value = (*n.borrow().as_ref().unwrap()) + 1; __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = fail.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        *r0.borrow_mut() = Some(__return_0);
        *r1.borrow_mut() = Some(__return_1);
        *r2.borrow_mut() = Some(__return_2);
        *r3.borrow_mut() = Some(__return_3);
        *r4.borrow_mut() = Some(__return_4);
        *r5.borrow_mut() = Some(__return_5);
        *r6.borrow_mut() = Some(__return_6);
        *r7.borrow_mut() = Some(__return_7);
        *r8.borrow_mut() = Some(__return_8);
        *r9.borrow_mut() = Some(__return_9);
        *r10.borrow_mut() = Some(__return_10);
        *r11.borrow_mut() = Some(__return_11);
        *r12.borrow_mut() = Some(__return_12);
        *r13.borrow_mut() = Some(__return_13);
        *r14.borrow_mut() = Some(__return_14);
        *r15.borrow_mut() = Some(__return_15);
        *r16.borrow_mut() = Some(__return_16);
        *r17.borrow_mut() = Some(__return_17);
        *r18.borrow_mut() = Some(__return_18);
        *r19.borrow_mut() = Some(__return_19);
        *r20.borrow_mut() = Some(__return_20);
        *r21.borrow_mut() = Some(__return_21);
        *r22.borrow_mut() = Some(__return_22);
        *r23.borrow_mut() = Some(__return_23);
        *r24.borrow_mut() = Some(__return_24);
        *r25.borrow_mut() = Some(__return_25);
        *r26.borrow_mut() = Some(__return_26);
        *r27.borrow_mut() = Some(__return_27);
        *r28.borrow_mut() = Some(__return_28);
        *r29.borrow_mut() = Some(__return_29);
        *r30.borrow_mut() = Some(__return_30);
        *r31.borrow_mut() = Some(__return_31);
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()));
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()))
        }
    }
}

pub fn in_range32(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        done();
    }));
        let fail_closure_clone = fail.clone(); let mut __rf_done_1: Rc<RefCell<Option<bool>>> = Rc::new(RefCell::new(Some(false)));
        let mut __rf_result_1_0: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_1: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_2: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_3: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_4: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_5: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_6: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_7: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_8: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_9: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_10: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_11: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_12: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_13: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_14: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_15: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_16: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_17: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_18: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_19: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_20: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_21: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_22: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_23: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_24: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_25: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_26: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_27: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_28: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_29: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_30: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_1_31: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_done_1_closure_clone = __rf_done_1.clone(); let __rf_result_1_0_closure_clone = __rf_result_1_0.clone(); let __rf_result_1_1_closure_clone = __rf_result_1_1.clone(); let __rf_result_1_10_closure_clone = __rf_result_1_10.clone(); let __rf_result_1_11_closure_clone = __rf_result_1_11.clone(); let __rf_result_1_12_closure_clone = __rf_result_1_12.clone(); let __rf_result_1_13_closure_clone = __rf_result_1_13.clone(); let __rf_result_1_14_closure_clone = __rf_result_1_14.clone(); let __rf_result_1_15_closure_clone = __rf_result_1_15.clone(); let __rf_result_1_16_closure_clone = __rf_result_1_16.clone(); let __rf_result_1_17_closure_clone = __rf_result_1_17.clone(); let __rf_result_1_18_closure_clone = __rf_result_1_18.clone(); let __rf_result_1_19_closure_clone = __rf_result_1_19.clone(); let __rf_result_1_2_closure_clone = __rf_result_1_2.clone(); let __rf_result_1_20_closure_clone = __rf_result_1_20.clone(); let __rf_result_1_21_closure_clone = __rf_result_1_21.clone(); let __rf_result_1_22_closure_clone = __rf_result_1_22.clone(); let __rf_result_1_23_closure_clone = __rf_result_1_23.clone(); let __rf_result_1_24_closure_clone = __rf_result_1_24.clone(); let __rf_result_1_25_closure_clone = __rf_result_1_25.clone(); let __rf_result_1_26_closure_clone = __rf_result_1_26.clone(); let __rf_result_1_27_closure_clone = __rf_result_1_27.clone(); let __rf_result_1_28_closure_clone = __rf_result_1_28.clone(); let __rf_result_1_29_closure_clone = __rf_result_1_29.clone(); let __rf_result_1_3_closure_clone = __rf_result_1_3.clone(); let __rf_result_1_30_closure_clone = __rf_result_1_30.clone(); let __rf_result_1_31_closure_clone = __rf_result_1_31.clone(); let __rf_result_1_4_closure_clone = __rf_result_1_4.clone(); let __rf_result_1_5_closure_clone = __rf_result_1_5.clone(); let __rf_result_1_6_closure_clone = __rf_result_1_6.clone(); let __rf_result_1_7_closure_clone = __rf_result_1_7.clone(); let __rf_result_1_8_closure_clone = __rf_result_1_8.clone(); let __rf_result_1_9_closure_clone = __rf_result_1_9.clone(); let fail_closure_clone_closure_clone = fail_closure_clone.clone(); let n_closure_clone = n.clone(); { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move |r#yield: Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>| {
        { let __f: Rc<dyn Fn() -> bool> = r#yield.borrow().as_ref().unwrap().clone(); (__f)() };
        if (*fail_closure_clone_closure_clone.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("inRange32"));
    }
    }) as Rc<dyn Fn(Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>) -> ()>))); let __f: Rc<dyn Fn(Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>) -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)(Rc::new(RefCell::new(Some(Rc::new(move || -> bool {
        let mut __rf_done_1_closure_clone = __rf_done_1_closure_clone.clone();
        {
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()); (*__rf_result_1_0_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 1; (*__rf_result_1_1_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 2; (*__rf_result_1_2_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 3; (*__rf_result_1_3_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 4; (*__rf_result_1_4_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 5; (*__rf_result_1_5_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 6; (*__rf_result_1_6_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 7; (*__rf_result_1_7_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 8; (*__rf_result_1_8_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 9; (*__rf_result_1_9_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 10; (*__rf_result_1_10_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 11; (*__rf_result_1_11_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 12; (*__rf_result_1_12_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 13; (*__rf_result_1_13_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 14; (*__rf_result_1_14_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 15; (*__rf_result_1_15_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 16; (*__rf_result_1_16_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 17; (*__rf_result_1_17_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 18; (*__rf_result_1_18_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 19; (*__rf_result_1_19_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 20; (*__rf_result_1_20_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 21; (*__rf_result_1_21_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 22; (*__rf_result_1_22_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 23; (*__rf_result_1_23_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 24; (*__rf_result_1_24_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 25; (*__rf_result_1_25_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 26; (*__rf_result_1_26_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 27; (*__rf_result_1_27_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 28; (*__rf_result_1_28_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 29; (*__rf_result_1_29_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 30; (*__rf_result_1_30_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 31; (*__rf_result_1_31_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let new_val = true; *__rf_done_1_closure_clone.borrow_mut() = Some(new_val); };
    return false;
}
        true
    }) as Rc<dyn Fn() -> bool>)))) };
        if (*__rf_done_1.borrow().as_ref().unwrap()) {
        {
        let __return_value = ({ let __arg_value = (*__rf_result_1_0.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_1.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_2.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_3.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_4.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_5.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_6.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_7.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_8.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_9.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_10.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_11.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_12.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_13.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_14.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_15.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_16.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_17.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_18.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_19.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_20.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_21.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_22.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_23.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_24.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_25.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_26.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_27.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_28.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_29.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_30.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_1_31.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value });
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
    }
    }
        {
        let __return_value = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            (0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64)
        }
    }
}

pub fn unnamed33(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("unnamed33"));
    }
        {
        let __return_value = ({ let __arg_value = (*n.borrow().as_ref().unwrap()); __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 1; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 2; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 3; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 4; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 5; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 6; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 7; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 8; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 9; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 10; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 11; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 12; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 13; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 14; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 15; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 16; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 17; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 18; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 19; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 20; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 21; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 22; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 23; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 24; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 25; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 26; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 27; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 28; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 29; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 30; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 31; __arg_value }, { let __arg_value = (*n.borrow().as_ref().unwrap()) + 32; __arg_value });
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            (0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64)
        }
    }
}

pub fn named33(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut r0: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r1: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r2: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r3: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r4: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r5: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r6: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r7: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r8: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r9: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r10: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r11: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r12: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r13: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r14: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r15: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r16: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r17: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r18: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r19: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r20: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r21: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r22: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r23: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r24: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r25: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r26: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r27: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r28: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r29: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r30: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r31: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r32: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        { let new_val = 100; *r1.borrow_mut() = Some(new_val); };
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("named33"));
    }
        if (*n.borrow().as_ref().unwrap()) == 0 {
        { let new_val = 7; *r32.borrow_mut() = Some(new_val); };
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()), (*r32.borrow().as_ref().unwrap()));
    }
    }
        {
        { let new_val = next(n.clone()); *r0.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 1; *r1.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 2; *r2.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 3; *r3.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 4; *r4.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 5; *r5.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 6; *r6.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 7; *r7.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 8; *r8.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 9; *r9.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 10; *r10.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 11; *r11.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 12; *r12.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 13; *r13.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 14; *r14.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 15; *r15.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 16; *r16.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 17; *r17.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 18; *r18.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 19; *r19.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 20; *r20.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 21; *r21.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 22; *r22.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 23; *r23.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 24; *r24.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 25; *r25.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 26; *r26.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 27; *r27.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 28; *r28.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 29; *r29.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 30; *r30.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 31; *r31.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 32; *r32.borrow_mut() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()), (*r32.borrow().as_ref().unwrap()));
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()), (*r32.borrow().as_ref().unwrap()))
        }
    }
}

pub fn changed33(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut r0: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r1: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r2: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r3: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r4: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r5: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r6: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r7: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r8: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r9: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r10: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r11: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r12: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r13: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r14: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r15: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r16: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r17: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r18: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r19: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r20: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r21: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r22: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r23: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r24: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r25: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r26: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r27: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r28: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r29: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r30: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r31: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r32: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut r2_defer_captured = r2.clone(); let mut r32_defer_captured = r32.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        let mut r2_defer_captured = r2_defer_captured.clone();
        let mut r32_defer_captured = r32_defer_captured.clone();
        {
            let __tmp_0 = (*r32_defer_captured.borrow().as_ref().unwrap()).clone();
            let __tmp_1 = (*r2_defer_captured.borrow().as_ref().unwrap()).clone();
            *r2_defer_captured.borrow_mut() = Some(__tmp_0);
            *r32_defer_captured.borrow_mut() = Some(__tmp_1);
        };
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("changed33"));
    }
        {
        { let new_val = n.borrow().as_ref().unwrap().clone(); *r0.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 1; *r1.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 2; *r2.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 3; *r3.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 4; *r4.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 5; *r5.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 6; *r6.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 7; *r7.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 8; *r8.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 9; *r9.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 10; *r10.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 11; *r11.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 12; *r12.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 13; *r13.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 14; *r14.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 15; *r15.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 16; *r16.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 17; *r17.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 18; *r18.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 19; *r19.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 20; *r20.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 21; *r21.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 22; *r22.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 23; *r23.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 24; *r24.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 25; *r25.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 26; *r26.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 27; *r27.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 28; *r28.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 29; *r29.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 30; *r30.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 31; *r31.borrow_mut() = Some(new_val); };;
        { let new_val = (*n.borrow().as_ref().unwrap()) + 32; *r32.borrow_mut() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()), (*r32.borrow().as_ref().unwrap()));
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()), (*r32.borrow().as_ref().unwrap()))
        }
    }
}

pub fn passed_on33(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut r0: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r1: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r2: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r3: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r4: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r5: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r6: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r7: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r8: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r9: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r10: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r11: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r12: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r13: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r14: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r15: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r16: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r17: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r18: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r19: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r20: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r21: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r22: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r23: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r24: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r25: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r26: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r27: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r28: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r29: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r30: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r31: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut r32: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        done();
    }));
        if (*fail.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("passedOn33"));
    }
        {
        let (mut __return_0, mut __return_1, mut __return_2, mut __return_3, mut __return_4, mut __return_5, mut __return_6, mut __return_7, mut __return_8, mut __return_9, mut __return_10, mut __return_11, mut __return_12, mut __return_13, mut __return_14, mut __return_15, mut __return_16, mut __return_17, mut __return_18, mut __return_19, mut __return_20, mut __return_21, mut __return_22, mut __return_23, mut __return_24, mut __return_25, mut __return_26, mut __return_27, mut __return_28, mut __return_29, mut __return_30, mut __return_31, mut __return_32) = unnamed33(Rc::new(RefCell::new(Some({ let __arg_value = (*n.borrow().as_ref().unwrap()) + 1; __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = fail.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        *r0.borrow_mut() = Some(__return_0);
        *r1.borrow_mut() = Some(__return_1);
        *r2.borrow_mut() = Some(__return_2);
        *r3.borrow_mut() = Some(__return_3);
        *r4.borrow_mut() = Some(__return_4);
        *r5.borrow_mut() = Some(__return_5);
        *r6.borrow_mut() = Some(__return_6);
        *r7.borrow_mut() = Some(__return_7);
        *r8.borrow_mut() = Some(__return_8);
        *r9.borrow_mut() = Some(__return_9);
        *r10.borrow_mut() = Some(__return_10);
        *r11.borrow_mut() = Some(__return_11);
        *r12.borrow_mut() = Some(__return_12);
        *r13.borrow_mut() = Some(__return_13);
        *r14.borrow_mut() = Some(__return_14);
        *r15.borrow_mut() = Some(__return_15);
        *r16.borrow_mut() = Some(__return_16);
        *r17.borrow_mut() = Some(__return_17);
        *r18.borrow_mut() = Some(__return_18);
        *r19.borrow_mut() = Some(__return_19);
        *r20.borrow_mut() = Some(__return_20);
        *r21.borrow_mut() = Some(__return_21);
        *r22.borrow_mut() = Some(__return_22);
        *r23.borrow_mut() = Some(__return_23);
        *r24.borrow_mut() = Some(__return_24);
        *r25.borrow_mut() = Some(__return_25);
        *r26.borrow_mut() = Some(__return_26);
        *r27.borrow_mut() = Some(__return_27);
        *r28.borrow_mut() = Some(__return_28);
        *r29.borrow_mut() = Some(__return_29);
        *r30.borrow_mut() = Some(__return_30);
        *r31.borrow_mut() = Some(__return_31);
        *r32.borrow_mut() = Some(__return_32);
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()), (*r32.borrow().as_ref().unwrap()));
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            ((*r0.borrow().as_ref().unwrap()), (*r1.borrow().as_ref().unwrap()), (*r2.borrow().as_ref().unwrap()), (*r3.borrow().as_ref().unwrap()), (*r4.borrow().as_ref().unwrap()), (*r5.borrow().as_ref().unwrap()), (*r6.borrow().as_ref().unwrap()), (*r7.borrow().as_ref().unwrap()), (*r8.borrow().as_ref().unwrap()), (*r9.borrow().as_ref().unwrap()), (*r10.borrow().as_ref().unwrap()), (*r11.borrow().as_ref().unwrap()), (*r12.borrow().as_ref().unwrap()), (*r13.borrow().as_ref().unwrap()), (*r14.borrow().as_ref().unwrap()), (*r15.borrow().as_ref().unwrap()), (*r16.borrow().as_ref().unwrap()), (*r17.borrow().as_ref().unwrap()), (*r18.borrow().as_ref().unwrap()), (*r19.borrow().as_ref().unwrap()), (*r20.borrow().as_ref().unwrap()), (*r21.borrow().as_ref().unwrap()), (*r22.borrow().as_ref().unwrap()), (*r23.borrow().as_ref().unwrap()), (*r24.borrow().as_ref().unwrap()), (*r25.borrow().as_ref().unwrap()), (*r26.borrow().as_ref().unwrap()), (*r27.borrow().as_ref().unwrap()), (*r28.borrow().as_ref().unwrap()), (*r29.borrow().as_ref().unwrap()), (*r30.borrow().as_ref().unwrap()), (*r31.borrow().as_ref().unwrap()), (*r32.borrow().as_ref().unwrap()))
        }
    }
}

pub fn in_range33(n: Rc<RefCell<Option<i64>>>, fail: Rc<RefCell<Option<bool>>>) -> (i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        done();
    }));
        let fail_closure_clone = fail.clone(); let mut __rf_done_2: Rc<RefCell<Option<bool>>> = Rc::new(RefCell::new(Some(false)));
        let mut __rf_result_2_0: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_1: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_2: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_3: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_4: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_5: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_6: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_7: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_8: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_9: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_10: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_11: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_12: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_13: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_14: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_15: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_16: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_17: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_18: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_19: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_20: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_21: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_22: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_23: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_24: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_25: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_26: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_27: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_28: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_29: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_30: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_31: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_result_2_32: Rc<RefCell<Option<[i64; 1]>>> = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 1, _>(|_| 0))));
        let mut __rf_done_2_closure_clone = __rf_done_2.clone(); let __rf_result_2_0_closure_clone = __rf_result_2_0.clone(); let __rf_result_2_1_closure_clone = __rf_result_2_1.clone(); let __rf_result_2_10_closure_clone = __rf_result_2_10.clone(); let __rf_result_2_11_closure_clone = __rf_result_2_11.clone(); let __rf_result_2_12_closure_clone = __rf_result_2_12.clone(); let __rf_result_2_13_closure_clone = __rf_result_2_13.clone(); let __rf_result_2_14_closure_clone = __rf_result_2_14.clone(); let __rf_result_2_15_closure_clone = __rf_result_2_15.clone(); let __rf_result_2_16_closure_clone = __rf_result_2_16.clone(); let __rf_result_2_17_closure_clone = __rf_result_2_17.clone(); let __rf_result_2_18_closure_clone = __rf_result_2_18.clone(); let __rf_result_2_19_closure_clone = __rf_result_2_19.clone(); let __rf_result_2_2_closure_clone = __rf_result_2_2.clone(); let __rf_result_2_20_closure_clone = __rf_result_2_20.clone(); let __rf_result_2_21_closure_clone = __rf_result_2_21.clone(); let __rf_result_2_22_closure_clone = __rf_result_2_22.clone(); let __rf_result_2_23_closure_clone = __rf_result_2_23.clone(); let __rf_result_2_24_closure_clone = __rf_result_2_24.clone(); let __rf_result_2_25_closure_clone = __rf_result_2_25.clone(); let __rf_result_2_26_closure_clone = __rf_result_2_26.clone(); let __rf_result_2_27_closure_clone = __rf_result_2_27.clone(); let __rf_result_2_28_closure_clone = __rf_result_2_28.clone(); let __rf_result_2_29_closure_clone = __rf_result_2_29.clone(); let __rf_result_2_3_closure_clone = __rf_result_2_3.clone(); let __rf_result_2_30_closure_clone = __rf_result_2_30.clone(); let __rf_result_2_31_closure_clone = __rf_result_2_31.clone(); let __rf_result_2_32_closure_clone = __rf_result_2_32.clone(); let __rf_result_2_4_closure_clone = __rf_result_2_4.clone(); let __rf_result_2_5_closure_clone = __rf_result_2_5.clone(); let __rf_result_2_6_closure_clone = __rf_result_2_6.clone(); let __rf_result_2_7_closure_clone = __rf_result_2_7.clone(); let __rf_result_2_8_closure_clone = __rf_result_2_8.clone(); let __rf_result_2_9_closure_clone = __rf_result_2_9.clone(); let fail_closure_clone_closure_clone = fail_closure_clone.clone(); let n_closure_clone = n.clone(); { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move |r#yield: Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>| {
        { let __f: Rc<dyn Fn() -> bool> = r#yield.borrow().as_ref().unwrap().clone(); (__f)() };
        if (*fail_closure_clone_closure_clone.borrow().as_ref().unwrap()) {
        std::panic::panic_any(format!("inRange33"));
    }
    }) as Rc<dyn Fn(Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>) -> ()>))); let __f: Rc<dyn Fn(Rc<RefCell<Option<Rc<dyn Fn() -> bool>>>>) -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)(Rc::new(RefCell::new(Some(Rc::new(move || -> bool {
        let mut __rf_done_2_closure_clone = __rf_done_2_closure_clone.clone();
        {
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()); (*__rf_result_2_0_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 1; (*__rf_result_2_1_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 2; (*__rf_result_2_2_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 3; (*__rf_result_2_3_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 4; (*__rf_result_2_4_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 5; (*__rf_result_2_5_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 6; (*__rf_result_2_6_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 7; (*__rf_result_2_7_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 8; (*__rf_result_2_8_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 9; (*__rf_result_2_9_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 10; (*__rf_result_2_10_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 11; (*__rf_result_2_11_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 12; (*__rf_result_2_12_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 13; (*__rf_result_2_13_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 14; (*__rf_result_2_14_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 15; (*__rf_result_2_15_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 16; (*__rf_result_2_16_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 17; (*__rf_result_2_17_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 18; (*__rf_result_2_18_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 19; (*__rf_result_2_19_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 20; (*__rf_result_2_20_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 21; (*__rf_result_2_21_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 22; (*__rf_result_2_22_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 23; (*__rf_result_2_23_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 24; (*__rf_result_2_24_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 25; (*__rf_result_2_25_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 26; (*__rf_result_2_26_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 27; (*__rf_result_2_27_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 28; (*__rf_result_2_28_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 29; (*__rf_result_2_29_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 30; (*__rf_result_2_30_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 31; (*__rf_result_2_31_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let __idx = (0) as usize; let __rhs = (*n_closure_clone.borrow().as_ref().unwrap()) + 32; (*__rf_result_2_32_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    { let new_val = true; *__rf_done_2_closure_clone.borrow_mut() = Some(new_val); };
    return false;
}
        true
    }) as Rc<dyn Fn() -> bool>)))) };
        if (*__rf_done_2.borrow().as_ref().unwrap()) {
        {
        let __return_value = ({ let __arg_value = (*__rf_result_2_0.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_1.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_2.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_3.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_4.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_5.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_6.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_7.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_8.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_9.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_10.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_11.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_12.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_13.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_14.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_15.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_16.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_17.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_18.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_19.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_20.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_21.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_22.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_23.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_24.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_25.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_26.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_27.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_28.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_29.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_30.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_31.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }, { let __arg_value = (*__rf_result_2_32.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value });
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
    }
    }
        {
        let __return_value = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return __return_value;
    }
    }));
    match __go_panic_result {
        Ok(__go_value) => {
            go_restore_panic_hook(__go_previous_panic_hook);
            __go_value
        }
        Err(__go_panic_payload) => {
            let __go_outer_panic = go_take_panic_payload();
            go_store_panic_payload(__go_panic_payload);
            while let Some(f) = __defer_stack.pop() {
                if let Err(__go_defer_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
                    go_store_panic_payload(__go_defer_panic);
                }
            }
            go_restore_panic_hook(__go_previous_panic_hook);
            go_resume_unrecovered_panic(__go_outer_panic);
            (0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64, 0 as i64)
        }
    }
}

fn main() {
    go_install_panic_exit();
    for fail in vec![false, true].iter().copied() {
        let (mut __go_mv_1_0, mut __go_mv_1_1, mut __go_mv_1_2, mut __go_mv_1_3, mut __go_mv_1_4, mut __go_mv_1_5, mut __go_mv_1_6, mut __go_mv_1_7, mut __go_mv_1_8, mut __go_mv_1_9, mut __go_mv_1_10, mut __go_mv_1_11, mut __go_mv_1_12, mut __go_mv_1_13, mut __go_mv_1_14, mut __go_mv_1_15, mut __go_mv_1_16, mut __go_mv_1_17, mut __go_mv_1_18, mut __go_mv_1_19, mut __go_mv_1_20, mut __go_mv_1_21, mut __go_mv_1_22, mut __go_mv_1_23, mut __go_mv_1_24, mut __go_mv_1_25, mut __go_mv_1_26, mut __go_mv_1_27, mut __go_mv_1_28, mut __go_mv_1_29, mut __go_mv_1_30, mut __go_mv_1_31) = unnamed32(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1), format!("{}", __go_mv_1_2), format!("{}", __go_mv_1_3), format!("{}", __go_mv_1_4), format!("{}", __go_mv_1_5), format!("{}", __go_mv_1_6), format!("{}", __go_mv_1_7), format!("{}", __go_mv_1_8), format!("{}", __go_mv_1_9), format!("{}", __go_mv_1_10), format!("{}", __go_mv_1_11), format!("{}", __go_mv_1_12), format!("{}", __go_mv_1_13), format!("{}", __go_mv_1_14), format!("{}", __go_mv_1_15), format!("{}", __go_mv_1_16), format!("{}", __go_mv_1_17), format!("{}", __go_mv_1_18), format!("{}", __go_mv_1_19), format!("{}", __go_mv_1_20), format!("{}", __go_mv_1_21), format!("{}", __go_mv_1_22), format!("{}", __go_mv_1_23), format!("{}", __go_mv_1_24), format!("{}", __go_mv_1_25), format!("{}", __go_mv_1_26), format!("{}", __go_mv_1_27), format!("{}", __go_mv_1_28), format!("{}", __go_mv_1_29), format!("{}", __go_mv_1_30), format!("{}", __go_mv_1_31));
        let (mut __go_mv_2_0, mut __go_mv_2_1, mut __go_mv_2_2, mut __go_mv_2_3, mut __go_mv_2_4, mut __go_mv_2_5, mut __go_mv_2_6, mut __go_mv_2_7, mut __go_mv_2_8, mut __go_mv_2_9, mut __go_mv_2_10, mut __go_mv_2_11, mut __go_mv_2_12, mut __go_mv_2_13, mut __go_mv_2_14, mut __go_mv_2_15, mut __go_mv_2_16, mut __go_mv_2_17, mut __go_mv_2_18, mut __go_mv_2_19, mut __go_mv_2_20, mut __go_mv_2_21, mut __go_mv_2_22, mut __go_mv_2_23, mut __go_mv_2_24, mut __go_mv_2_25, mut __go_mv_2_26, mut __go_mv_2_27, mut __go_mv_2_28, mut __go_mv_2_29, mut __go_mv_2_30, mut __go_mv_2_31) = named32(Rc::new(RefCell::new(Some(0))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_2_0), format!("{}", __go_mv_2_1), format!("{}", __go_mv_2_2), format!("{}", __go_mv_2_3), format!("{}", __go_mv_2_4), format!("{}", __go_mv_2_5), format!("{}", __go_mv_2_6), format!("{}", __go_mv_2_7), format!("{}", __go_mv_2_8), format!("{}", __go_mv_2_9), format!("{}", __go_mv_2_10), format!("{}", __go_mv_2_11), format!("{}", __go_mv_2_12), format!("{}", __go_mv_2_13), format!("{}", __go_mv_2_14), format!("{}", __go_mv_2_15), format!("{}", __go_mv_2_16), format!("{}", __go_mv_2_17), format!("{}", __go_mv_2_18), format!("{}", __go_mv_2_19), format!("{}", __go_mv_2_20), format!("{}", __go_mv_2_21), format!("{}", __go_mv_2_22), format!("{}", __go_mv_2_23), format!("{}", __go_mv_2_24), format!("{}", __go_mv_2_25), format!("{}", __go_mv_2_26), format!("{}", __go_mv_2_27), format!("{}", __go_mv_2_28), format!("{}", __go_mv_2_29), format!("{}", __go_mv_2_30), format!("{}", __go_mv_2_31));
        let (mut __go_mv_3_0, mut __go_mv_3_1, mut __go_mv_3_2, mut __go_mv_3_3, mut __go_mv_3_4, mut __go_mv_3_5, mut __go_mv_3_6, mut __go_mv_3_7, mut __go_mv_3_8, mut __go_mv_3_9, mut __go_mv_3_10, mut __go_mv_3_11, mut __go_mv_3_12, mut __go_mv_3_13, mut __go_mv_3_14, mut __go_mv_3_15, mut __go_mv_3_16, mut __go_mv_3_17, mut __go_mv_3_18, mut __go_mv_3_19, mut __go_mv_3_20, mut __go_mv_3_21, mut __go_mv_3_22, mut __go_mv_3_23, mut __go_mv_3_24, mut __go_mv_3_25, mut __go_mv_3_26, mut __go_mv_3_27, mut __go_mv_3_28, mut __go_mv_3_29, mut __go_mv_3_30, mut __go_mv_3_31) = named32(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_3_0), format!("{}", __go_mv_3_1), format!("{}", __go_mv_3_2), format!("{}", __go_mv_3_3), format!("{}", __go_mv_3_4), format!("{}", __go_mv_3_5), format!("{}", __go_mv_3_6), format!("{}", __go_mv_3_7), format!("{}", __go_mv_3_8), format!("{}", __go_mv_3_9), format!("{}", __go_mv_3_10), format!("{}", __go_mv_3_11), format!("{}", __go_mv_3_12), format!("{}", __go_mv_3_13), format!("{}", __go_mv_3_14), format!("{}", __go_mv_3_15), format!("{}", __go_mv_3_16), format!("{}", __go_mv_3_17), format!("{}", __go_mv_3_18), format!("{}", __go_mv_3_19), format!("{}", __go_mv_3_20), format!("{}", __go_mv_3_21), format!("{}", __go_mv_3_22), format!("{}", __go_mv_3_23), format!("{}", __go_mv_3_24), format!("{}", __go_mv_3_25), format!("{}", __go_mv_3_26), format!("{}", __go_mv_3_27), format!("{}", __go_mv_3_28), format!("{}", __go_mv_3_29), format!("{}", __go_mv_3_30), format!("{}", __go_mv_3_31));
        let (mut __go_mv_4_0, mut __go_mv_4_1, mut __go_mv_4_2, mut __go_mv_4_3, mut __go_mv_4_4, mut __go_mv_4_5, mut __go_mv_4_6, mut __go_mv_4_7, mut __go_mv_4_8, mut __go_mv_4_9, mut __go_mv_4_10, mut __go_mv_4_11, mut __go_mv_4_12, mut __go_mv_4_13, mut __go_mv_4_14, mut __go_mv_4_15, mut __go_mv_4_16, mut __go_mv_4_17, mut __go_mv_4_18, mut __go_mv_4_19, mut __go_mv_4_20, mut __go_mv_4_21, mut __go_mv_4_22, mut __go_mv_4_23, mut __go_mv_4_24, mut __go_mv_4_25, mut __go_mv_4_26, mut __go_mv_4_27, mut __go_mv_4_28, mut __go_mv_4_29, mut __go_mv_4_30, mut __go_mv_4_31) = changed32(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_4_0), format!("{}", __go_mv_4_1), format!("{}", __go_mv_4_2), format!("{}", __go_mv_4_3), format!("{}", __go_mv_4_4), format!("{}", __go_mv_4_5), format!("{}", __go_mv_4_6), format!("{}", __go_mv_4_7), format!("{}", __go_mv_4_8), format!("{}", __go_mv_4_9), format!("{}", __go_mv_4_10), format!("{}", __go_mv_4_11), format!("{}", __go_mv_4_12), format!("{}", __go_mv_4_13), format!("{}", __go_mv_4_14), format!("{}", __go_mv_4_15), format!("{}", __go_mv_4_16), format!("{}", __go_mv_4_17), format!("{}", __go_mv_4_18), format!("{}", __go_mv_4_19), format!("{}", __go_mv_4_20), format!("{}", __go_mv_4_21), format!("{}", __go_mv_4_22), format!("{}", __go_mv_4_23), format!("{}", __go_mv_4_24), format!("{}", __go_mv_4_25), format!("{}", __go_mv_4_26), format!("{}", __go_mv_4_27), format!("{}", __go_mv_4_28), format!("{}", __go_mv_4_29), format!("{}", __go_mv_4_30), format!("{}", __go_mv_4_31));
        let (mut __go_mv_5_0, mut __go_mv_5_1, mut __go_mv_5_2, mut __go_mv_5_3, mut __go_mv_5_4, mut __go_mv_5_5, mut __go_mv_5_6, mut __go_mv_5_7, mut __go_mv_5_8, mut __go_mv_5_9, mut __go_mv_5_10, mut __go_mv_5_11, mut __go_mv_5_12, mut __go_mv_5_13, mut __go_mv_5_14, mut __go_mv_5_15, mut __go_mv_5_16, mut __go_mv_5_17, mut __go_mv_5_18, mut __go_mv_5_19, mut __go_mv_5_20, mut __go_mv_5_21, mut __go_mv_5_22, mut __go_mv_5_23, mut __go_mv_5_24, mut __go_mv_5_25, mut __go_mv_5_26, mut __go_mv_5_27, mut __go_mv_5_28, mut __go_mv_5_29, mut __go_mv_5_30, mut __go_mv_5_31) = passed_on32(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(false))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_5_0), format!("{}", __go_mv_5_1), format!("{}", __go_mv_5_2), format!("{}", __go_mv_5_3), format!("{}", __go_mv_5_4), format!("{}", __go_mv_5_5), format!("{}", __go_mv_5_6), format!("{}", __go_mv_5_7), format!("{}", __go_mv_5_8), format!("{}", __go_mv_5_9), format!("{}", __go_mv_5_10), format!("{}", __go_mv_5_11), format!("{}", __go_mv_5_12), format!("{}", __go_mv_5_13), format!("{}", __go_mv_5_14), format!("{}", __go_mv_5_15), format!("{}", __go_mv_5_16), format!("{}", __go_mv_5_17), format!("{}", __go_mv_5_18), format!("{}", __go_mv_5_19), format!("{}", __go_mv_5_20), format!("{}", __go_mv_5_21), format!("{}", __go_mv_5_22), format!("{}", __go_mv_5_23), format!("{}", __go_mv_5_24), format!("{}", __go_mv_5_25), format!("{}", __go_mv_5_26), format!("{}", __go_mv_5_27), format!("{}", __go_mv_5_28), format!("{}", __go_mv_5_29), format!("{}", __go_mv_5_30), format!("{}", __go_mv_5_31));
        let (mut __go_mv_6_0, mut __go_mv_6_1, mut __go_mv_6_2, mut __go_mv_6_3, mut __go_mv_6_4, mut __go_mv_6_5, mut __go_mv_6_6, mut __go_mv_6_7, mut __go_mv_6_8, mut __go_mv_6_9, mut __go_mv_6_10, mut __go_mv_6_11, mut __go_mv_6_12, mut __go_mv_6_13, mut __go_mv_6_14, mut __go_mv_6_15, mut __go_mv_6_16, mut __go_mv_6_17, mut __go_mv_6_18, mut __go_mv_6_19, mut __go_mv_6_20, mut __go_mv_6_21, mut __go_mv_6_22, mut __go_mv_6_23, mut __go_mv_6_24, mut __go_mv_6_25, mut __go_mv_6_26, mut __go_mv_6_27, mut __go_mv_6_28, mut __go_mv_6_29, mut __go_mv_6_30, mut __go_mv_6_31) = in_range32(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_6_0), format!("{}", __go_mv_6_1), format!("{}", __go_mv_6_2), format!("{}", __go_mv_6_3), format!("{}", __go_mv_6_4), format!("{}", __go_mv_6_5), format!("{}", __go_mv_6_6), format!("{}", __go_mv_6_7), format!("{}", __go_mv_6_8), format!("{}", __go_mv_6_9), format!("{}", __go_mv_6_10), format!("{}", __go_mv_6_11), format!("{}", __go_mv_6_12), format!("{}", __go_mv_6_13), format!("{}", __go_mv_6_14), format!("{}", __go_mv_6_15), format!("{}", __go_mv_6_16), format!("{}", __go_mv_6_17), format!("{}", __go_mv_6_18), format!("{}", __go_mv_6_19), format!("{}", __go_mv_6_20), format!("{}", __go_mv_6_21), format!("{}", __go_mv_6_22), format!("{}", __go_mv_6_23), format!("{}", __go_mv_6_24), format!("{}", __go_mv_6_25), format!("{}", __go_mv_6_26), format!("{}", __go_mv_6_27), format!("{}", __go_mv_6_28), format!("{}", __go_mv_6_29), format!("{}", __go_mv_6_30), format!("{}", __go_mv_6_31));
        let (mut __go_mv_7_0, mut __go_mv_7_1, mut __go_mv_7_2, mut __go_mv_7_3, mut __go_mv_7_4, mut __go_mv_7_5, mut __go_mv_7_6, mut __go_mv_7_7, mut __go_mv_7_8, mut __go_mv_7_9, mut __go_mv_7_10, mut __go_mv_7_11, mut __go_mv_7_12, mut __go_mv_7_13, mut __go_mv_7_14, mut __go_mv_7_15, mut __go_mv_7_16, mut __go_mv_7_17, mut __go_mv_7_18, mut __go_mv_7_19, mut __go_mv_7_20, mut __go_mv_7_21, mut __go_mv_7_22, mut __go_mv_7_23, mut __go_mv_7_24, mut __go_mv_7_25, mut __go_mv_7_26, mut __go_mv_7_27, mut __go_mv_7_28, mut __go_mv_7_29, mut __go_mv_7_30, mut __go_mv_7_31, mut __go_mv_7_32) = unnamed33(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_7_0), format!("{}", __go_mv_7_1), format!("{}", __go_mv_7_2), format!("{}", __go_mv_7_3), format!("{}", __go_mv_7_4), format!("{}", __go_mv_7_5), format!("{}", __go_mv_7_6), format!("{}", __go_mv_7_7), format!("{}", __go_mv_7_8), format!("{}", __go_mv_7_9), format!("{}", __go_mv_7_10), format!("{}", __go_mv_7_11), format!("{}", __go_mv_7_12), format!("{}", __go_mv_7_13), format!("{}", __go_mv_7_14), format!("{}", __go_mv_7_15), format!("{}", __go_mv_7_16), format!("{}", __go_mv_7_17), format!("{}", __go_mv_7_18), format!("{}", __go_mv_7_19), format!("{}", __go_mv_7_20), format!("{}", __go_mv_7_21), format!("{}", __go_mv_7_22), format!("{}", __go_mv_7_23), format!("{}", __go_mv_7_24), format!("{}", __go_mv_7_25), format!("{}", __go_mv_7_26), format!("{}", __go_mv_7_27), format!("{}", __go_mv_7_28), format!("{}", __go_mv_7_29), format!("{}", __go_mv_7_30), format!("{}", __go_mv_7_31), format!("{}", __go_mv_7_32));
        let (mut __go_mv_8_0, mut __go_mv_8_1, mut __go_mv_8_2, mut __go_mv_8_3, mut __go_mv_8_4, mut __go_mv_8_5, mut __go_mv_8_6, mut __go_mv_8_7, mut __go_mv_8_8, mut __go_mv_8_9, mut __go_mv_8_10, mut __go_mv_8_11, mut __go_mv_8_12, mut __go_mv_8_13, mut __go_mv_8_14, mut __go_mv_8_15, mut __go_mv_8_16, mut __go_mv_8_17, mut __go_mv_8_18, mut __go_mv_8_19, mut __go_mv_8_20, mut __go_mv_8_21, mut __go_mv_8_22, mut __go_mv_8_23, mut __go_mv_8_24, mut __go_mv_8_25, mut __go_mv_8_26, mut __go_mv_8_27, mut __go_mv_8_28, mut __go_mv_8_29, mut __go_mv_8_30, mut __go_mv_8_31, mut __go_mv_8_32) = named33(Rc::new(RefCell::new(Some(0))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_8_0), format!("{}", __go_mv_8_1), format!("{}", __go_mv_8_2), format!("{}", __go_mv_8_3), format!("{}", __go_mv_8_4), format!("{}", __go_mv_8_5), format!("{}", __go_mv_8_6), format!("{}", __go_mv_8_7), format!("{}", __go_mv_8_8), format!("{}", __go_mv_8_9), format!("{}", __go_mv_8_10), format!("{}", __go_mv_8_11), format!("{}", __go_mv_8_12), format!("{}", __go_mv_8_13), format!("{}", __go_mv_8_14), format!("{}", __go_mv_8_15), format!("{}", __go_mv_8_16), format!("{}", __go_mv_8_17), format!("{}", __go_mv_8_18), format!("{}", __go_mv_8_19), format!("{}", __go_mv_8_20), format!("{}", __go_mv_8_21), format!("{}", __go_mv_8_22), format!("{}", __go_mv_8_23), format!("{}", __go_mv_8_24), format!("{}", __go_mv_8_25), format!("{}", __go_mv_8_26), format!("{}", __go_mv_8_27), format!("{}", __go_mv_8_28), format!("{}", __go_mv_8_29), format!("{}", __go_mv_8_30), format!("{}", __go_mv_8_31), format!("{}", __go_mv_8_32));
        let (mut __go_mv_9_0, mut __go_mv_9_1, mut __go_mv_9_2, mut __go_mv_9_3, mut __go_mv_9_4, mut __go_mv_9_5, mut __go_mv_9_6, mut __go_mv_9_7, mut __go_mv_9_8, mut __go_mv_9_9, mut __go_mv_9_10, mut __go_mv_9_11, mut __go_mv_9_12, mut __go_mv_9_13, mut __go_mv_9_14, mut __go_mv_9_15, mut __go_mv_9_16, mut __go_mv_9_17, mut __go_mv_9_18, mut __go_mv_9_19, mut __go_mv_9_20, mut __go_mv_9_21, mut __go_mv_9_22, mut __go_mv_9_23, mut __go_mv_9_24, mut __go_mv_9_25, mut __go_mv_9_26, mut __go_mv_9_27, mut __go_mv_9_28, mut __go_mv_9_29, mut __go_mv_9_30, mut __go_mv_9_31, mut __go_mv_9_32) = named33(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_9_0), format!("{}", __go_mv_9_1), format!("{}", __go_mv_9_2), format!("{}", __go_mv_9_3), format!("{}", __go_mv_9_4), format!("{}", __go_mv_9_5), format!("{}", __go_mv_9_6), format!("{}", __go_mv_9_7), format!("{}", __go_mv_9_8), format!("{}", __go_mv_9_9), format!("{}", __go_mv_9_10), format!("{}", __go_mv_9_11), format!("{}", __go_mv_9_12), format!("{}", __go_mv_9_13), format!("{}", __go_mv_9_14), format!("{}", __go_mv_9_15), format!("{}", __go_mv_9_16), format!("{}", __go_mv_9_17), format!("{}", __go_mv_9_18), format!("{}", __go_mv_9_19), format!("{}", __go_mv_9_20), format!("{}", __go_mv_9_21), format!("{}", __go_mv_9_22), format!("{}", __go_mv_9_23), format!("{}", __go_mv_9_24), format!("{}", __go_mv_9_25), format!("{}", __go_mv_9_26), format!("{}", __go_mv_9_27), format!("{}", __go_mv_9_28), format!("{}", __go_mv_9_29), format!("{}", __go_mv_9_30), format!("{}", __go_mv_9_31), format!("{}", __go_mv_9_32));
        let (mut __go_mv_10_0, mut __go_mv_10_1, mut __go_mv_10_2, mut __go_mv_10_3, mut __go_mv_10_4, mut __go_mv_10_5, mut __go_mv_10_6, mut __go_mv_10_7, mut __go_mv_10_8, mut __go_mv_10_9, mut __go_mv_10_10, mut __go_mv_10_11, mut __go_mv_10_12, mut __go_mv_10_13, mut __go_mv_10_14, mut __go_mv_10_15, mut __go_mv_10_16, mut __go_mv_10_17, mut __go_mv_10_18, mut __go_mv_10_19, mut __go_mv_10_20, mut __go_mv_10_21, mut __go_mv_10_22, mut __go_mv_10_23, mut __go_mv_10_24, mut __go_mv_10_25, mut __go_mv_10_26, mut __go_mv_10_27, mut __go_mv_10_28, mut __go_mv_10_29, mut __go_mv_10_30, mut __go_mv_10_31, mut __go_mv_10_32) = changed33(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_10_0), format!("{}", __go_mv_10_1), format!("{}", __go_mv_10_2), format!("{}", __go_mv_10_3), format!("{}", __go_mv_10_4), format!("{}", __go_mv_10_5), format!("{}", __go_mv_10_6), format!("{}", __go_mv_10_7), format!("{}", __go_mv_10_8), format!("{}", __go_mv_10_9), format!("{}", __go_mv_10_10), format!("{}", __go_mv_10_11), format!("{}", __go_mv_10_12), format!("{}", __go_mv_10_13), format!("{}", __go_mv_10_14), format!("{}", __go_mv_10_15), format!("{}", __go_mv_10_16), format!("{}", __go_mv_10_17), format!("{}", __go_mv_10_18), format!("{}", __go_mv_10_19), format!("{}", __go_mv_10_20), format!("{}", __go_mv_10_21), format!("{}", __go_mv_10_22), format!("{}", __go_mv_10_23), format!("{}", __go_mv_10_24), format!("{}", __go_mv_10_25), format!("{}", __go_mv_10_26), format!("{}", __go_mv_10_27), format!("{}", __go_mv_10_28), format!("{}", __go_mv_10_29), format!("{}", __go_mv_10_30), format!("{}", __go_mv_10_31), format!("{}", __go_mv_10_32));
        let (mut __go_mv_11_0, mut __go_mv_11_1, mut __go_mv_11_2, mut __go_mv_11_3, mut __go_mv_11_4, mut __go_mv_11_5, mut __go_mv_11_6, mut __go_mv_11_7, mut __go_mv_11_8, mut __go_mv_11_9, mut __go_mv_11_10, mut __go_mv_11_11, mut __go_mv_11_12, mut __go_mv_11_13, mut __go_mv_11_14, mut __go_mv_11_15, mut __go_mv_11_16, mut __go_mv_11_17, mut __go_mv_11_18, mut __go_mv_11_19, mut __go_mv_11_20, mut __go_mv_11_21, mut __go_mv_11_22, mut __go_mv_11_23, mut __go_mv_11_24, mut __go_mv_11_25, mut __go_mv_11_26, mut __go_mv_11_27, mut __go_mv_11_28, mut __go_mv_11_29, mut __go_mv_11_30, mut __go_mv_11_31, mut __go_mv_11_32) = passed_on33(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(false))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_11_0), format!("{}", __go_mv_11_1), format!("{}", __go_mv_11_2), format!("{}", __go_mv_11_3), format!("{}", __go_mv_11_4), format!("{}", __go_mv_11_5), format!("{}", __go_mv_11_6), format!("{}", __go_mv_11_7), format!("{}", __go_mv_11_8), format!("{}", __go_mv_11_9), format!("{}", __go_mv_11_10), format!("{}", __go_mv_11_11), format!("{}", __go_mv_11_12), format!("{}", __go_mv_11_13), format!("{}", __go_mv_11_14), format!("{}", __go_mv_11_15), format!("{}", __go_mv_11_16), format!("{}", __go_mv_11_17), format!("{}", __go_mv_11_18), format!("{}", __go_mv_11_19), format!("{}", __go_mv_11_20), format!("{}", __go_mv_11_21), format!("{}", __go_mv_11_22), format!("{}", __go_mv_11_23), format!("{}", __go_mv_11_24), format!("{}", __go_mv_11_25), format!("{}", __go_mv_11_26), format!("{}", __go_mv_11_27), format!("{}", __go_mv_11_28), format!("{}", __go_mv_11_29), format!("{}", __go_mv_11_30), format!("{}", __go_mv_11_31), format!("{}", __go_mv_11_32));
        let (mut __go_mv_12_0, mut __go_mv_12_1, mut __go_mv_12_2, mut __go_mv_12_3, mut __go_mv_12_4, mut __go_mv_12_5, mut __go_mv_12_6, mut __go_mv_12_7, mut __go_mv_12_8, mut __go_mv_12_9, mut __go_mv_12_10, mut __go_mv_12_11, mut __go_mv_12_12, mut __go_mv_12_13, mut __go_mv_12_14, mut __go_mv_12_15, mut __go_mv_12_16, mut __go_mv_12_17, mut __go_mv_12_18, mut __go_mv_12_19, mut __go_mv_12_20, mut __go_mv_12_21, mut __go_mv_12_22, mut __go_mv_12_23, mut __go_mv_12_24, mut __go_mv_12_25, mut __go_mv_12_26, mut __go_mv_12_27, mut __go_mv_12_28, mut __go_mv_12_29, mut __go_mv_12_30, mut __go_mv_12_31, mut __go_mv_12_32) = in_range33(Rc::new(RefCell::new(Some(1))), Rc::new(RefCell::new(Some(fail.clone()))));
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", __go_mv_12_0), format!("{}", __go_mv_12_1), format!("{}", __go_mv_12_2), format!("{}", __go_mv_12_3), format!("{}", __go_mv_12_4), format!("{}", __go_mv_12_5), format!("{}", __go_mv_12_6), format!("{}", __go_mv_12_7), format!("{}", __go_mv_12_8), format!("{}", __go_mv_12_9), format!("{}", __go_mv_12_10), format!("{}", __go_mv_12_11), format!("{}", __go_mv_12_12), format!("{}", __go_mv_12_13), format!("{}", __go_mv_12_14), format!("{}", __go_mv_12_15), format!("{}", __go_mv_12_16), format!("{}", __go_mv_12_17), format!("{}", __go_mv_12_18), format!("{}", __go_mv_12_19), format!("{}", __go_mv_12_20), format!("{}", __go_mv_12_21), format!("{}", __go_mv_12_22), format!("{}", __go_mv_12_23), format!("{}", __go_mv_12_24), format!("{}", __go_mv_12_25), format!("{}", __go_mv_12_26), format!("{}", __go_mv_12_27), format!("{}", __go_mv_12_28), format!("{}", __go_mv_12_29), format!("{}", __go_mv_12_30), format!("{}", __go_mv_12_31), format!("{}", __go_mv_12_32));
    }
}