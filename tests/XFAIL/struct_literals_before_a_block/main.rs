#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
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


fn go_any_eq(left: &Rc<RefCell<Option<Box<dyn Any>>>>, right: &Rc<RefCell<Option<Box<dyn Any>>>>) -> bool {
    if Rc::ptr_eq(left, right) {
        let guard = left.borrow();
        return match guard.as_ref() {
            None => true,
            Some(value) => go_any_values_eq(value.as_ref(), value.as_ref()),
        };
    }
    let left_guard = left.borrow();
    let right_guard = right.borrow();
    match (left_guard.as_ref(), right_guard.as_ref()) {
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => false,
        (Some(left), Some(right)) => go_any_values_eq(left.as_ref(), right.as_ref()),
    }
}

fn go_any_values_eq(left: &dyn Any, right: &dyn Any) -> bool {
    if left.type_id() != right.type_id() {
        return false;
    }
    if let Some(v) = left.downcast_ref::<i32>() { return right.downcast_ref::<i32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i64>() { return right.downcast_ref::<i64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i8>() { return right.downcast_ref::<i8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<i16>() { return right.downcast_ref::<i16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u32>() { return right.downcast_ref::<u32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u64>() { return right.downcast_ref::<u64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u8>() { return right.downcast_ref::<u8>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<u16>() { return right.downcast_ref::<u16>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<usize>() { return right.downcast_ref::<usize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<isize>() { return right.downcast_ref::<isize>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f64>() { return right.downcast_ref::<f64>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<f32>() { return right.downcast_ref::<f32>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<String>() { return right.downcast_ref::<String>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<&str>() { return right.downcast_ref::<&str>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<bool>() { return right.downcast_ref::<bool>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<char>() { return right.downcast_ref::<char>().map_or(false, |r| v == r); }
    if let Some(v) = left.downcast_ref::<AnonymousStruct1>() { return right.downcast_ref::<AnonymousStruct1>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<point>() { return right.downcast_ref::<point>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    panic!("interface comparison with uncomparable dynamic type")
}

struct GoAnyEqProbe<'a, T>(&'a T, &'a T);

trait GoAnyEqByPartialEq {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T: PartialEq> GoAnyEqByPartialEq for GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { self.0 == self.1 }
}

#[allow(dead_code)]
trait GoAnyEqUncomparable {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T> GoAnyEqUncomparable for &GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { panic!("interface comparison with uncomparable dynamic type") }
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct point {
    pub x: Rc<RefCell<Option<i64>>>,
    pub y: Rc<RefCell<Option<i64>>>,
}

impl point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for point {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        let __go_default_0_1 = Rc::new(RefCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.y.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default, PartialEq)]
pub struct empty {
}

impl empty {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for empty {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct flag {
    pub on: Rc<RefCell<Option<bool>>>,
}

impl flag {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.on.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            on: __go_clone_0_0,
        }
    }
}


impl Default for flag {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(false)));
        Self {
            on: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for flag {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.on.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct truth(pub Rc<RefCell<Option<bool>>>);

impl Clone for truth {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        truth(Rc::new(RefCell::new(__value)))
    }
}

impl Default for truth {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for truth {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for truth {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for truth {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for truth {}

impl Ord for truth {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct pair__string {
    pub a: Rc<RefCell<Option<String>>>,
    pub b: Rc<RefCell<Option<String>>>,
}

impl pair__string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for pair__string {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(String::new())));
        let __go_default_0_1 = Rc::new(RefCell::new(Some(String::new())));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for pair__string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct pair__int {
    pub a: Rc<RefCell<Option<i64>>>,
    pub b: Rc<RefCell<Option<i64>>>,
}

impl pair__int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for pair__int {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        let __go_default_0_1 = Rc::new(RefCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for pair__int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct line {
    pub from: Rc<RefCell<Option<point>>>,
    pub to: Rc<RefCell<Option<point>>>,
}

impl line {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.from.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_0_1 = { let __guard = self.to.borrow(); Rc::new(RefCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            from: __go_clone_0_0,
            to: __go_clone_0_1,
        }
    }
}


impl Default for line {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(point::default())));
        let __go_default_0_1 = Rc::new(RefCell::new(Some(point::default())));
        Self {
            from: __go_default_0_0,
            to: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for line {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.from.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.to.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl point {
    pub fn sum(&self) -> i64 {
        return (*self.x.borrow().as_ref().unwrap()) + (*self.y.borrow().as_ref().unwrap());
    }

    pub fn list(&self) -> Rc<RefCell<Option<Vec<i64>>>> {
        Rc::new(RefCell::new(Some(vec![{ let __selector_holder = self.x.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }, { let __selector_holder = self.y.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }])))
    }
}

pub fn ifs(p: Rc<RefCell<Option<point>>>, e: Rc<RefCell<Option<empty>>>, v: Rc<RefCell<Option<Box<dyn Any>>>>) {
    if ((*p.borrow().as_ref().unwrap()) != point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }) {
        println!("{} {}", format!("{}", "whole".to_string()), format!("{}", (*p.borrow().as_ref().unwrap())));
    }
    if ((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) && (*(*p.borrow().as_ref().unwrap()).x.borrow().as_ref().unwrap()) > 0 as i64 {
        println!("{}", format!("{}", "half".to_string()));
    }
    if ((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) {
        println!("{}", format!("{}", "twice".to_string()));
    }
    if ((*e.borrow().as_ref().unwrap()) == empty {  }) {
        println!("{}", format!("{}", "empty".to_string()));
    }
    if (*p.borrow().as_ref().unwrap()) == (point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) {
        println!("{}", format!("{}", "one side".to_string()));
    } else if ((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(3))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() }) {
        println!("{}", format!("{}", "else".to_string()));
    } else {
        let mut q = Rc::new(RefCell::new(Some((point { x: Rc::new(RefCell::new(Some(5))), y: Rc::new(RefCell::new(Some(6))), ..Default::default() }))));;
        if ((*p.borrow().as_ref().unwrap()) != point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) } && (*q.borrow().as_ref().unwrap()) != point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }) {
            println!("{} {}", format!("{}", "init".to_string()), format!("{}", (*q.borrow().as_ref().unwrap())));;
        }
    }
    if ((*flag { on: Rc::new(RefCell::new(Some(true))), ..Default::default() }.on.borrow().as_ref().unwrap())) {
        println!("{}", format!("{}", "field".to_string()));
    }
    if (*(flag { on: Rc::new(RefCell::new(Some(true))), ..Default::default() }).on.borrow().as_ref().unwrap()) {
        println!("{}", format!("{}", "field of parentheses".to_string()));
    }
    if !((*flag { on: Rc::new(RefCell::new(Some(false))) }.on.borrow().as_ref().unwrap())) {
        println!("{}", format!("{}", "not".to_string()));
    }
    if (!(*flag { on: Rc::new(RefCell::new(Some(false))) }.on.borrow().as_ref().unwrap())) {
        println!("{}", format!("{}", "not, whole".to_string()));
    }
    if (point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }.sum() == 3) {
        println!("{}", format!("{}", "method".to_string()));
    }
    if ({ let __right_holder = Rc::new(RefCell::new(Some(Box::new(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Any>))); go_any_eq(&v, &__right_holder) }) {
        println!("{}", format!("{}", "interface".to_string()));
    }
    if go_any_eq(&v, &Rc::new(RefCell::new(Some(Box::new(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Any>)))) {
        println!("{}", format!("{}", "converted".to_string()));
    }
    if { let __right_holder = Rc::new(RefCell::new(Some(Box::new((AnonymousStruct1 { x: Rc::new(RefCell::new(Some(1))) })) as Box<dyn Any>))); go_any_eq(&v, &__right_holder) } {
        println!("{}", format!("{}", "unnamed interface".to_string()));
    }
    if AnonymousStruct1 { x: Rc::new(RefCell::new(Some({ let __selector_holder = (*p.borrow().as_ref().unwrap()).x.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))) } == AnonymousStruct1 { x: Rc::new(RefCell::new(Some(1))) } {
        println!("{}", format!("{}", "unnamed".to_string()));
    }
    if (*truth(Rc::new(RefCell::new(Some((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() })))).0.borrow().as_ref().unwrap()) {
        println!("{}", format!("{}", "a type of its own".to_string()));
    }
    if (*Rc::new(RefCell::new(Some((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))).borrow().as_ref().unwrap()) {
        println!("{}", format!("{}", "converted to its own type".to_string()));
    }
    if ((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() } && true) {
        println!("{}", format!("{}", "beside a parenthesis".to_string()));
    }
    if ((*truth(Rc::new(RefCell::new(Some((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() })))).0.borrow().as_ref().unwrap()) && (*truth(Rc::new(RefCell::new(Some((*e.borrow().as_ref().unwrap()) == empty {  })))).0.borrow().as_ref().unwrap())) {
        println!("{}", format!("{}", "two of them".to_string()));
    }
    if (*Rc::new(RefCell::new(Some([point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }, point { ..Default::default() }]))).borrow().as_ref().unwrap())[(0) as usize].clone() == (*p.borrow().as_ref().unwrap()) {
        println!("{}", format!("{}", "in an array".to_string()));
    }
    if (*Rc::new(RefCell::new(Some([point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }]))).borrow().as_ref().unwrap()).clone() == (*Rc::new(RefCell::new(Some([(*p.borrow().as_ref().unwrap()).__go_value_clone()]))).borrow().as_ref().unwrap()).clone() {
        println!("{}", format!("{}", "arrays".to_string()));
    }
    if (line { from: Rc::new(RefCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), to: Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), ..Default::default() } == line { to: Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), from: Rc::new(RefCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))), ..Default::default() }) {
        println!("{}", format!("{}", "nested".to_string()));
    }
    if (*(*(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() })))).borrow().as_ref().unwrap()).x.borrow().as_ref().unwrap()) == 1 {
        println!("{}", format!("{}", "pointer".to_string()));
    }
    if ({ let __v = (*Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))).borrow().as_ref().unwrap()).__go_value_clone(); __v } == (*p.borrow().as_ref().unwrap())) {
        println!("{}", format!("{}", "through a pointer".to_string()));
    }
    if ((*{ let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || -> Rc<RefCell<Option<point>>> {
        Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() })))
    }) as Rc<dyn Fn() -> Rc<RefCell<Option<point>>>>))); let __f: Rc<dyn Fn() -> Rc<RefCell<Option<point>>>> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() }.borrow().as_ref().unwrap()).clone() == (*p.borrow().as_ref().unwrap()).__go_value_clone()) {
        println!("{}", format!("{}", "function".to_string()));
    }
    if ({ let __map_holder = Rc::new(RefCell::new(Some(BTreeMap::<point, Rc<RefCell<Option<i64>>>>::from([(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }, Rc::new(RefCell::new(Some(7i64))))])))).clone(); let __map_guard = __map_holder.borrow(); __map_guard.as_ref().and_then(|__map| __map.get(&point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() })).map(|__v| __v.borrow().as_ref().unwrap().clone()).unwrap_or_else(|| 0) } == 7) {
        println!("{}", format!("{}", "map".to_string()));
    }
}

pub fn fors(mut p: Rc<RefCell<Option<point>>>) {
    while ((*p.borrow().as_ref().unwrap()) != point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }) {
        { let new_val = point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }; *p.borrow_mut() = Some(new_val); };
        println!("{}", format!("{}", "for".to_string()));
    }
    let mut i = Rc::new(RefCell::new(Some((point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))));
    while ((*i.borrow().as_ref().unwrap()) != point { x: Rc::new(RefCell::new(Some(2))), y: Rc::new(RefCell::new(Some(0))), ..Default::default() }) {
        println!("{} {}", format!("{}", "three parts".to_string()), format!("{}", (*i.borrow().as_ref().unwrap())));
        {
            let __tmp_0 = (*(*i.borrow().as_ref().unwrap()).x.borrow().as_ref().unwrap()) + 1 as i64;
            let __tmp_1 = (*(*i.borrow().as_ref().unwrap()).y.borrow().as_ref().unwrap()) - 1 as i64;
            *(*i.borrow().as_ref().unwrap()).x.borrow_mut() = Some(__tmp_0);
            *(*i.borrow().as_ref().unwrap()).y.borrow_mut() = Some(__tmp_1);
        };
    }
    { let __range_holder = (point { x: Rc::new(RefCell::new(Some(8))), y: Rc::new(RefCell::new(Some(9))), ..Default::default() }).list().clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for (__range_index, n) in __range_values.iter().copied().enumerate() {
        let i = __range_index as i64;
        println!("{} {} {}", format!("{}", "range".to_string()), format!("{}", i), format!("{}", n));
    } }
    for i in 0..(({ let __range_len = ((*point { x: Rc::new(RefCell::new(Some(2))), y: Rc::new(RefCell::new(Some(0))), ..Default::default() }.x.borrow().as_ref().unwrap())); __range_len }) as i64) {
        println!("{} {}", format!("{}", "count".to_string()), format!("{}", i));
    }
    for q in &[point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(1))), ..Default::default() }, point { x: Rc::new(RefCell::new(Some(2))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }] {
        let q = &q.__go_value_clone();
        println!("{} {}", format!("{}", "array".to_string()), format!("{}", q));
    }
}

pub fn switches(p: Rc<RefCell<Option<point>>>) {
    { let _switch_val = ((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() });
    if _switch_val == (true) {
            println!("{}", format!("{}", "tag".to_string()));
        }
    }
    { let _switch_val = (point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() });
    if _switch_val == ((*p.borrow().as_ref().unwrap()).__go_value_clone()) {
            println!("{}", format!("{}", "literal tag".to_string()));
        } else if _switch_val == (point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }) {
            println!("{}", format!("{}", "no".to_string()));
        }
    }
    let mut q = Rc::new(RefCell::new(Some((point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))));
    { let _switch_val = (*q.borrow().as_ref().unwrap()).__go_value_clone();
    if _switch_val == ((*p.borrow().as_ref().unwrap()).__go_value_clone()) {
            println!("{}", format!("{}", "init".to_string()));
        }
    }
    {
        let _switch_val = ((*point { x: Rc::new(RefCell::new(Some({ let __selector_holder = (*p.borrow().as_ref().unwrap()).x.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), y: Rc::new(RefCell::new(Some(0))), ..Default::default() }.x.borrow().as_ref().unwrap()));
        let mut _fallthrough = false;
        let mut _matched = false;
        if !_matched && (_switch_val == (*point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }.x.borrow().as_ref().unwrap())) || _fallthrough {
            _matched = true;
            _fallthrough = false;
            println!("{}", format!("{}", "field".to_string()));
            _fallthrough = true;
        }
        if !_matched && (_switch_val == ((*point { x: Rc::new(RefCell::new(Some(4))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() }.x.borrow().as_ref().unwrap()))) || _fallthrough {
            _matched = true;
            _fallthrough = false;
            println!("{}", format!("{}", "fell".to_string()));
        }
    }
    {
    let _ts_subject = Rc::new(RefCell::new(Some(Box::new(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Any>))).clone();
    let _ts_guard = _ts_subject.borrow();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<point>()).is_some() {
        let v = Rc::new(RefCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<point>()).unwrap().__go_value_clone())));
        std::mem::drop(_ts_guard);
        println!("{} {}", format!("{}", "type".to_string()), format!("{}", (*v.borrow().as_ref().unwrap())));;
    }
    }
    { let _switch_val = Rc::new(RefCell::new(Some(Box::new((*p.borrow().as_ref().unwrap()).clone()) as Box<dyn Any>))).clone();
    if { let __right_holder = Rc::new(RefCell::new(Some(Box::new(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Any>))).clone(); go_any_eq(&_switch_val, &__right_holder) } {
            println!("{}", format!("{}", "converted case".to_string()));
        }
    }
}

pub fn pairs__string(mut p: Rc<RefCell<Option<pair__string>>>, a: Rc<RefCell<Option<String>>>) {
    if (*p.borrow().as_ref().unwrap()) == (pair__string { a: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), b: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) {
        println!("{}", format!("{}", "generic".to_string()));
    }
    while (*p.borrow().as_ref().unwrap()) == (pair__string { a: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), b: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) {
        let mut zero: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(Some(String::new())));

        { let new_val = pair__string { b: Rc::new(RefCell::new(Some({ let __arg_holder = zero.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }; *p.borrow_mut() = Some(new_val); };
    }
}

pub fn pairs__int(mut p: Rc<RefCell<Option<pair__int>>>, a: Rc<RefCell<Option<i64>>>) {
    if (*p.borrow().as_ref().unwrap()) == (pair__int { a: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), b: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) {
        println!("{}", format!("{}", "generic".to_string()));
    }
    while (*p.borrow().as_ref().unwrap()) == (pair__int { a: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), b: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) {
        let mut zero: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

        { let new_val = pair__int { b: Rc::new(RefCell::new(Some({ let __arg_holder = zero.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }; *p.borrow_mut() = Some(new_val); };
    }
}

pub fn tagged(p: Rc<RefCell<Option<point>>>) -> Rc<RefCell<Option<String>>> {
    { let _switch_val = (*p.borrow().as_ref().unwrap()).__go_value_clone();
    if _switch_val == (point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }) {
            return Rc::new(RefCell::new(Some("zero".to_string())));
        } else if _switch_val == (point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) || _switch_val == (point { x: Rc::new(RefCell::new(Some(2))), y: Rc::new(RefCell::new(Some(1))), ..Default::default() }) {
            return Rc::new(RefCell::new(Some("three".to_string())));
        } else if _switch_val == ((point { x: Rc::new(RefCell::new(Some(3))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() })) {
            return Rc::new(RefCell::new(Some("seven".to_string())));
        }
    }
    Rc::new(RefCell::new(Some("other".to_string())))
}

pub fn untagged(p: Rc<RefCell<Option<point>>>, n: Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<String>>> {
    if (*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() } && (*n.borrow().as_ref().unwrap()) > 0 {
            return Rc::new(RefCell::new(Some("one, two".to_string())));
        } else if point { x: Rc::new(RefCell::new(Some(5))), y: Rc::new(RefCell::new(Some(5))), ..Default::default() } == (*p.borrow().as_ref().unwrap()) {
            return Rc::new(RefCell::new(Some("fives".to_string())));
        } else if (*n.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(2))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }.sum() {
            return Rc::new(RefCell::new(Some("four".to_string())));
        } else if (*n.borrow().as_ref().unwrap()) == (*point { y: Rc::new(RefCell::new(Some(9))), ..Default::default() }.y.borrow().as_ref().unwrap()) {
            return Rc::new(RefCell::new(Some("nine".to_string())));
        } else if (*n.borrow().as_ref().unwrap()) == (*(*Rc::new(RefCell::new(Some([point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(1))), ..Default::default() }, point { x: Rc::new(RefCell::new(Some(6))), y: Rc::new(RefCell::new(Some(0))), ..Default::default() }]))).borrow().as_ref().unwrap())[(1) as usize].clone().x.borrow().as_ref().unwrap()) {
            return Rc::new(RefCell::new(Some("six".to_string())));
        }
    Rc::new(RefCell::new(Some("other".to_string())))
}

pub fn boxed(v: Rc<RefCell<Option<Box<dyn Any>>>>) -> Rc<RefCell<Option<String>>> {
    { let _switch_val = v.clone();
    if { let __right_holder = Rc::new(RefCell::new(Some(Box::new(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Any>))); go_any_eq(&_switch_val, &__right_holder) } {
            return Rc::new(RefCell::new(Some("point".to_string())));
        } else if { let __right_holder = Rc::new(RefCell::new(Some(Box::new(AnonymousStruct1 { x: Rc::new(RefCell::new(Some(1))) }) as Box<dyn Any>))); go_any_eq(&_switch_val, &__right_holder) } {
            return Rc::new(RefCell::new(Some("unnamed".to_string())));
        }
    }
    Rc::new(RefCell::new(Some("other".to_string())))
}

pub fn equal__string(p: Rc<RefCell<Option<pair__string>>>, a: Rc<RefCell<Option<String>>>) -> bool {
    { let _switch_val = (*p.borrow().as_ref().unwrap()).__go_value_clone();
    if _switch_val == (pair__string { a: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), b: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) {
            return true;
        }
    }
    false
}

pub fn equal__int(p: Rc<RefCell<Option<pair__int>>>, a: Rc<RefCell<Option<i64>>>) -> bool {
    { let _switch_val = (*p.borrow().as_ref().unwrap()).__go_value_clone();
    if _switch_val == (pair__int { a: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), b: Rc::new(RefCell::new(Some({ let __arg_holder = a.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() }) {
            return true;
        }
    }
    false
}

fn main() {
    go_install_panic_exit();
    ifs(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))), Rc::new(RefCell::new(Some(empty {  }))), Rc::new(RefCell::new(Some(Box::new(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Any>))));
    ifs(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(3))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() }))), Rc::new(RefCell::new(Some(empty {  }))), Rc::new(RefCell::new(Some(Box::new(AnonymousStruct1 { x: Rc::new(RefCell::new(Some(1))) }) as Box<dyn Any>))));
    ifs(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(7))), y: Rc::new(RefCell::new(Some(7))), ..Default::default() }))), Rc::new(RefCell::new(Some(empty {  }))), Rc::new(RefCell::new(None::<Box<dyn Any>>)));
    fors(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))));
    switches(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))));
    pairs__string(Rc::new(RefCell::new(Some(pair__string { a: Rc::new(RefCell::new(Some("a".to_string()))), b: Rc::new(RefCell::new(Some("a".to_string()))), ..Default::default() }))), Rc::new(RefCell::new(Some("a".to_string()))));
    pairs__int(Rc::new(RefCell::new(Some(pair__int { a: Rc::new(RefCell::new(Some(1))), b: Rc::new(RefCell::new(Some(1))), ..Default::default() }))), Rc::new(RefCell::new(Some(1))));
    println!("{} {} {} {}", format!("{}", (*tagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) })))).borrow().as_ref().unwrap())), format!("{}", (*tagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(2))), y: Rc::new(RefCell::new(Some(1))), ..Default::default() })))).borrow().as_ref().unwrap())), format!("{}", (*tagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(3))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() })))).borrow().as_ref().unwrap())), format!("{}", (*tagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(9))), y: Rc::new(RefCell::new(Some(9))), ..Default::default() })))).borrow().as_ref().unwrap())));
    println!("{} {} {} {} {} {}", format!("{}", (*untagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))), Rc::new(RefCell::new(Some(1)))).borrow().as_ref().unwrap())), format!("{}", (*untagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(5))), y: Rc::new(RefCell::new(Some(5))), ..Default::default() }))), Rc::new(RefCell::new(Some(0)))).borrow().as_ref().unwrap())), format!("{}", (*untagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(Some(4)))).borrow().as_ref().unwrap())), format!("{}", (*untagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(Some(9)))).borrow().as_ref().unwrap())), format!("{}", (*untagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(Some(6)))).borrow().as_ref().unwrap())), format!("{}", (*untagged(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(Some(0)))).borrow().as_ref().unwrap())));
    println!("{} {}", format!("{}", equal__string(Rc::new(RefCell::new(Some(pair__string { a: Rc::new(RefCell::new(Some("a".to_string()))), b: Rc::new(RefCell::new(Some("a".to_string()))), ..Default::default() }))), Rc::new(RefCell::new(Some("a".to_string()))))), format!("{}", equal__int(Rc::new(RefCell::new(Some(pair__int { a: Rc::new(RefCell::new(Some(1))), b: Rc::new(RefCell::new(Some(2))), ..Default::default() }))), Rc::new(RefCell::new(Some(1))))));
    println!("{} {} {}", format!("{}", (*boxed(Rc::new(RefCell::new(Some(Box::new(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Any>)))).borrow().as_ref().unwrap())), format!("{}", (*boxed(Rc::new(RefCell::new(Some(Box::new(AnonymousStruct1 { x: Rc::new(RefCell::new(Some(1))) }) as Box<dyn Any>)))).borrow().as_ref().unwrap())), format!("{}", (*boxed(Rc::new(RefCell::new(Some(Box::new(1i64) as Box<dyn Any>)))).borrow().as_ref().unwrap())));
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnonymousStruct1 {
    pub x: Rc<RefCell<Option<i64>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
