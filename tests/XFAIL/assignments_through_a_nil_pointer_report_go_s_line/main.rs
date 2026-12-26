#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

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
    pub fn from_array_arc_cell<const N: usize>(__cell: &std::sync::Arc<GoCell<Option<[T; N]>>>, __lo: usize, __hi: usize, __max: usize) -> Self {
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

impl<T> GoSliceHeader<T> for std::sync::Arc<GoCell<Option<GoSlice<T>>>> {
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

/// The cell a Go variable, field or pointee is held in: std's Mutex, except
/// that a lock is never poisoned, and that a goroutine that locks a cell it
/// already holds, or waits on Go's synchronization while it holds one,
/// panics with the reason instead of waiting forever.
pub struct GoCell<T> {
    inner: std::sync::Mutex<T>,
}

/// A held GoCell. Dropping it releases the cell.
pub struct GoCellGuard<'a, T> {
    guard: std::sync::MutexGuard<'a, T>,
    addr: usize,
}

thread_local! {
    static GO_CELLS_HELD: std::cell::RefCell<std::vec::Vec<usize>> = const { std::cell::RefCell::new(std::vec::Vec::new()) };
}

impl<T> GoCell<T> {
    pub const fn new(value: T) -> Self {
        GoCell { inner: std::sync::Mutex::new(value) }
    }

    fn go_addr(&self) -> usize {
        self as *const Self as *const () as usize
    }

    pub fn lock(&self) -> std::sync::LockResult<GoCellGuard<'_, T>> {
        let __addr = self.go_addr();
        GO_CELLS_HELD.with(|__held| {
            if __held.borrow().contains(&__addr) {
                panic!("go2rust: a goroutine locked a variable's cell it already holds, which would wait forever; this is a translator bug (docs/core_model.md){}", go_cell_trace());
            }
        });
        let __guard = self.inner.lock().unwrap_or_else(|__poisoned| __poisoned.into_inner());
        GO_CELLS_HELD.with(|__held| __held.borrow_mut().push(__addr));
        Ok(GoCellGuard { guard: __guard, addr: __addr })
    }

    pub fn try_lock(&self) -> std::sync::TryLockResult<GoCellGuard<'_, T>> {
        let __addr = self.go_addr();
        if GO_CELLS_HELD.with(|__held| __held.borrow().contains(&__addr)) {
            return Err(std::sync::TryLockError::WouldBlock);
        }
        let __guard = match self.inner.try_lock() {
            Ok(__guard) => __guard,
            Err(std::sync::TryLockError::Poisoned(__poisoned)) => __poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return Err(std::sync::TryLockError::WouldBlock),
        };
        GO_CELLS_HELD.with(|__held| __held.borrow_mut().push(__addr));
        Ok(GoCellGuard { guard: __guard, addr: __addr })
    }

    pub fn into_inner(self) -> std::sync::LockResult<T> {
        Ok(self.inner.into_inner().unwrap_or_else(|__poisoned| __poisoned.into_inner()))
    }

    pub fn get_mut(&mut self) -> std::sync::LockResult<&mut T> {
        Ok(self.inner.get_mut().unwrap_or_else(|__poisoned| __poisoned.into_inner()))
    }
}

impl<T: Default> Default for GoCell<T> {
    fn default() -> Self {
        GoCell::new(T::default())
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for GoCell<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.inner, f)
    }
}

impl<'a, T> std::ops::Deref for GoCellGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.guard
    }
}

impl<'a, T> std::ops::DerefMut for GoCellGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.guard
    }
}

impl<'a, T> Drop for GoCellGuard<'a, T> {
    fn drop(&mut self) {
        let __addr = self.addr;
        GO_CELLS_HELD.with(|__held| {
            let mut __cells = __held.borrow_mut();
            if let Some(__i) = __cells.iter().rposition(|__held_addr| *__held_addr == __addr) {
                __cells.remove(__i);
            }
        });
    }
}

impl<'a, T: std::fmt::Debug> std::fmt::Debug for GoCellGuard<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&*self.guard, f)
    }
}

/// With GO2RUST_CELL_TRACE set, a cell report carries the stack, to find
/// the generated code that held the cell.
fn go_cell_trace() -> String {
    if std::env::var_os("GO2RUST_CELL_TRACE").is_some() {
        format!("\n{}", std::backtrace::Backtrace::force_capture())
    } else {
        String::new()
    }
}

/// Called where a goroutine is about to wait on Go's synchronization. A
/// cell it held would stay locked for as long as it waits, and the goroutine
/// it waits for may need that cell first.
pub fn go_cell_check_none_held(__waiting_on: &str) {
    let __held = GO_CELLS_HELD.with(|__held| __held.borrow().len());
    if __held > 0 {
        panic!("go2rust: a goroutine waits on {} while it holds a variable's cell, which can wait forever; this is a translator bug (docs/core_model.md){}", __waiting_on, go_cell_trace());
    }
}
fn format_map<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Arc<GoCell<Option<BTreeMap<K, Arc<GoCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Arc<GoCell<Option<V>>>)>> = { let guard = map.lock().unwrap(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.lock().unwrap(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
}
fn format_slice<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[T]> + Clone,
    T: Display,
{
    let __header = slice.lock().unwrap().clone();
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

fn format_slice_values<T>(slice: &[T]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| go_display_value(v)).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.lock().unwrap();
            match inner.as_ref() {
                Some(value) => format!("&{}", value),
                None => "<nil>".to_string(),
            }
        }).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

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
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send + Sync>>> = RefCell::new(None);
}

fn go_recover() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    // A runtime error is recovered as an error value, as Go's runtime.Error.
    __GO_RECOVER_PAYLOAD.with(|slot| Arc::new(GoCell::new(slot.borrow_mut().take().map(|__payload| match __payload.downcast::<GoRuntimeError>() {
        Ok(__err) => Box::new(Arc::new(GoCell::new(Some(Arc::new(*__err) as Arc<dyn std::error::Error + Send + Sync>)))) as Box<dyn Any + Send + Sync>,
        Err(__payload) => __payload,
    }))))
}

fn go_store_panic_payload(payload: Box<dyn Any + Send>) {
    let payload = match payload.downcast::<Box<dyn Any + Send + Sync>>() {
        Ok(boxed) => {
            let mut payload = *boxed;
            loop {
                match payload.downcast::<Box<dyn Any + Send + Sync>>() {
                    Ok(boxed) => {
                        payload = *boxed;
                    }
                    Err(payload) => {
                        __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(payload));
                        return;
                    }
                }
            }
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<String>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text_of_string(*value))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<&'static str>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(go_runtime_error_payload(go_runtime_error_text(value.to_string()))));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i32>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<i64>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(payload) => payload,
    };
    let _payload = match payload.downcast::<bool>() {
        Ok(value) => {
            __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(Box::new(*value) as Box<dyn Any + Send + Sync>));
            return;
        }
        Err(_payload) => _payload,
    };
    panic!("recover: unsupported Rust panic payload; emit panic_any with a Go any payload instead")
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

fn go_take_panic_payload() -> Option<Box<dyn Any + Send + Sync>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send + Sync>>) {
    if let Some(payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match payload.downcast::<GoRuntimeError>() {
            Ok(__err) => std::panic::panic_any(__err.0),
            Err(payload) => std::panic::panic_any(payload),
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
    if let Some(__err) = __payload.downcast_ref::<std::sync::Arc<GoCell<Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>>>>() {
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

struct GoPointerError<T> {
    handle: Arc<GoCell<Option<T>>>,
}

impl<T> GoPointerError<T> {
    fn new(handle: Arc<GoCell<Option<T>>>) -> Self { Self { handle } }
}

impl<T: std::fmt::Display> std::fmt::Display for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let guard = self.handle.lock().unwrap();
        match guard.as_ref() {
            Some(value) => write!(f, "{}", value),
            None => Ok(()),
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Debug for GoPointerError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl<T: std::fmt::Display + Send + Sync + 'static> std::error::Error for GoPointerError<T> {}

fn __go_type_name(val: &dyn Any) -> &'static str {
    if val.is::<i64>() { return "int" }
    if val.is::<i32>() { return "int32" }
    if val.is::<char>() { return "int32" }
    if val.is::<i8>() { return "int8" }
    if val.is::<i16>() { return "int16" }
    if val.is::<u64>() { return "uint" }
    if val.is::<u32>() { return "uint32" }
    if val.is::<u8>() { return "uint8" }
    if val.is::<u16>() { return "uint16" }
    if val.is::<f64>() { return "float64" }
    if val.is::<f32>() { return "float32" }
    if val.is::<bool>() { return "bool" }
    if val.is::<String>() { return "string" }
    if val.is::<Vec<i64>>() { return "[]int" }
    if val.is::<Vec<i32>>() { return "[]int32" }
    if val.is::<Vec<f64>>() { return "[]float64" }
    if val.is::<Vec<String>>() { return "[]string" }
    if val.is::<Vec<bool>>() { return "[]bool" }
    std::any::type_name_of_val(val)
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

#[derive(Debug, Clone)]
pub struct runtime_Frame {
    pub function: Arc<GoCell<Option<String>>>,
    pub line: Arc<GoCell<Option<i64>>>,
}

impl Default for runtime_Frame {
    fn default() -> Self {
        Self {
            function: Arc::new(GoCell::new(Some(String::new()))),
            line: Arc::new(GoCell::new(Some(0))),
        }
    }
}

impl std::fmt::Display for runtime_Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_Frame>")
    }
}


impl runtime_Frame {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_Frames;

impl std::fmt::Display for runtime_Frames {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_Frames>")
    }
}


impl runtime_Frames {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn next(&self) -> (Arc<GoCell<Option<runtime_Frame>>>, bool) {
        panic!("runtime_Frames.next bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_PanicNilError;

impl std::fmt::Display for runtime_PanicNilError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_PanicNilError>")
    }
}

impl std::error::Error for runtime_PanicNilError {}


impl runtime_PanicNilError {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        panic!("runtime_PanicNilError.error bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_TypeAssertionError;

impl std::fmt::Display for runtime_TypeAssertionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_TypeAssertionError>")
    }
}

impl std::error::Error for runtime_TypeAssertionError {}


impl runtime_TypeAssertionError {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        panic!("runtime_TypeAssertionError.error bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub mod runtime {
    use super::*;
    pub fn callers<T0, T1>(_arg0: T0, _arg1: T1) -> i64 {
        panic!("callers bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn callers_frames<T0>(_arg0: T0) -> Arc<GoCell<Option<runtime_Frames>>> {
        panic!("callers_frames bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone)]
pub struct r#box {
    pub n: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<bool>>>,
    pub arr: Arc<GoCell<Option<[i64; 3]>>>,
    pub s: Arc<GoCell<Option<Vec<i64>>>>,
    pub m: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>>,
    pub next: Arc<GoCell<Option<r#box>>>,
}

impl r#box {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.arr.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = { let __guard = self.s.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_4_0 = self.m.clone();
        let __go_clone_5_0 = self.next.clone();
        Self {
            n: __go_clone_0_0,
            b: __go_clone_1_0,
            arr: __go_clone_2_0,
            s: __go_clone_3_0,
            m: __go_clone_4_0,
            next: __go_clone_5_0,
        }
    }
}


impl Default for r#box {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(false)));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0))));
        let __go_default_3_0 = Arc::new(GoCell::new(None));
        let __go_default_4_0 = Arc::new(GoCell::new(None));
        let __go_default_5_0 = Arc::new(GoCell::new(None));
        Self {
            n: __go_default_0_0,
            b: __go_default_1_0,
            arr: __go_default_2_0,
            s: __go_default_3_0,
            m: __go_default_4_0,
            next: __go_default_5_0,
        }
    }
}

impl std::fmt::Display for r#box {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", format_slice(&self.arr));
        let __go_fmt_3 = format!("{}", format_slice(&self.s));
        let __go_fmt_4 = format!("{}", format_map(&self.m));
        let __go_fmt_5 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5)
    }
}


pub fn report(name: Arc<GoCell<Option<String>>>) {
    let mut message = Arc::new(GoCell::new(Some(format!("{}", ({
        let val = go_recover().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            { if let Some(__err_handle) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>().filter(|__h| (*__h.lock().unwrap()).as_ref().is_some_and(|__e| (__e.downcast_ref::<GoRuntimeError>().is_some()))) { (*__err_handle.lock().unwrap()).clone().expect("type assertion failed") } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else { panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "runtime.Error") } }
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "runtime.Error")
        }
    })))));
    let mut pc = Arc::new(GoCell::new(Some(vec![0usize; (16) as usize])));
    let mut frames = runtime::callers_frames(Arc::new(GoCell::new(Some({
        let __seq_holder = pc.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (runtime::callers(1, pc.clone())) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))));
    loop {
        let (mut frame, mut more) = { let __recv = frames.clone(); let __recv_ptr: *mut runtime_Frames = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Frames }; let __result = unsafe { &mut *__recv_ptr }.next(); __result };
        if { let __tmp_x = { let __selector_holder = (*frame.lock().unwrap().as_ref().unwrap()).function.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = "main.main.func1".to_string(); __tmp_x == __tmp_y } || !more {
        {
            let __go_print_arg_0 = format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __go_print_arg_1 = format!("{}", "not found".to_string());
            eprintln!("{} {}", __go_print_arg_0, __go_print_arg_1)
        };
        return;
    }
        if { let __tmp_x = (({ let __len = (*(*frame.lock().unwrap().as_ref().unwrap()).function.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64); let __tmp_y = 11; __tmp_x > __tmp_y } && { let __tmp_x = (*Arc::new(GoCell::new(Some({ let __s = &((*(*frame.lock().unwrap().as_ref().unwrap()).function.lock().unwrap().as_ref().unwrap()).clone()); let __high = (11) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = "main.stores".to_string(); __tmp_x == __tmp_y } {
        {
            let __go_print_arg_0 = format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __go_print_arg_1 = format!("{}", (*{ let __field = (*frame.lock().unwrap().as_ref().unwrap()).line.clone(); __field }.lock().unwrap().as_ref().unwrap()));
            let __go_print_arg_2 = format!("{}", { let __v = (*message.lock().unwrap().as_ref().unwrap()).clone(); __v });
            eprintln!("{} {} {}", __go_print_arg_0, __go_print_arg_1, __go_print_arg_2)
        };
        return;
    }
    }
}

///go:noinline
pub fn stores0(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a field".to_string()))));
    }));
        { let new_val = { let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores1(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a field in a sum".to_string()))));
    }));
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores2(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("another field".to_string()))));
    }));
        { let new_val = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores3(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an element at a constant index".to_string()))));
    }));
        { let __idx = (1) as usize; let __rhs = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; (*(*p.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores4(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an element of a map".to_string()))));
    }));
        { let __map_key = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))); (*(*p.lock().unwrap().as_ref().unwrap()).m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores5(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("through a field's pointer".to_string()))));
    }));
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *(*{ let __base = (*p.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores6(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a pointer".to_string()))));
    }));
        { let new_val = { let __tmp_x = 1; let __tmp_y = { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; *r.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores7(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a variable".to_string()))));
    }));
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *i.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores8(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a bounds check after the read".to_string()))));
    }));
        { let new_val = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores9(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a bounds check after an array element's read".to_string()))));
    }));
        { let __idx = (1) as usize; let __rhs = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; (*(*p.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores10(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a division after the read".to_string()))));
    }));
        { let new_val = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores11(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a condition around the read".to_string()))));
    }));
        { let new_val = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } && (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).b.clone(); __field }.lock().unwrap().as_ref().unwrap()); *(*p.lock().unwrap().as_ref().unwrap()).b.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores12(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("another pointer".to_string()))));
    }));
        { let new_val = { let __tmp_x = 1; let __tmp_y = { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores13(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an append in place".to_string()))));
    }));
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __append_value = 1; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*p.lock().unwrap().as_ref().unwrap()).s.lock().unwrap() = __slice_header; };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores14(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a literal's element read first".to_string()))));
    }));
        { let new_val = { let __tmp_x = ((*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()) as i64); let __tmp_y = (({ let __len = (*Arc::new(GoCell::new(Some(vec![{ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }]))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x + __tmp_y }; *i.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores15(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a struct on the heap".to_string()))));
    }));
        { let new_val = Arc::new(GoCell::new(Some(r#box { n: Arc::new(GoCell::new(Some({ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }))), ..Default::default() }))).clone(); (*p.lock().unwrap().as_mut().unwrap()).next = new_val; };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores16(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a field in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores17(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a field in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores18(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a field in a sum in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores19(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a field in a sum in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores20(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("another field in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores21(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("another field in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).arr.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores22(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an element at a constant index in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __idx = (1) as usize; let __rhs = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; (*(*p.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores23(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an element at a constant index in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __idx = (1) as usize; let __rhs = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; (*(*p.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores24(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an element of a map in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __map_key = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))); (*(*p.lock().unwrap().as_ref().unwrap()).m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores25(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an element of a map in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __map_key = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }))); (*(*p.lock().unwrap().as_ref().unwrap()).m.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores26(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("through a field's pointer in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *(*{ let __base = (*p.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores27(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("through a field's pointer in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *(*{ let __base = (*p.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores28(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a pointer in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = 1; let __tmp_y = { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; *r.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores29(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a pointer in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = 1; let __tmp_y = { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; *r.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores30(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a variable in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *i.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores31(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a variable in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = 1; let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; *i.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores32(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a bounds check after the read in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores33(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a bounds check after the read in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores34(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a bounds check after an array element's read in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __idx = (1) as usize; let __rhs = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; (*(*p.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores35(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a bounds check after an array element's read in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __idx = (1) as usize; let __rhs = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; (*(*p.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores36(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a division after the read in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores37(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a division after the read in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores38(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a condition around the read in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } && (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).b.clone(); __field }.lock().unwrap().as_ref().unwrap()); *(*p.lock().unwrap().as_ref().unwrap()).b.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores39(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a condition around the read in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } && (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).b.clone(); __field }.lock().unwrap().as_ref().unwrap()); *(*p.lock().unwrap().as_ref().unwrap()).b.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores40(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("another pointer in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = 1; let __tmp_y = { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores41(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("another pointer in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = 1; let __tmp_y = { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores42(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an append in place in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __append_value = 1; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*p.lock().unwrap().as_ref().unwrap()).s.lock().unwrap() = __slice_header; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores43(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("an append in place in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*p.lock().unwrap().as_ref().unwrap()).s.clone(); let __append_value = 1; let mut __appended: Vec<i64> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) })); *(*p.lock().unwrap().as_ref().unwrap()).s.lock().unwrap() = __slice_header; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores44(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a literal's element read first in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = { let __tmp_x = ((*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()) as i64); let __tmp_y = (({ let __len = (*Arc::new(GoCell::new(Some(vec![{ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }]))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x + __tmp_y }; *i.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores45(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a literal's element read first in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = { let __tmp_x = ((*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()) as i64); let __tmp_y = (({ let __len = (*Arc::new(GoCell::new(Some(vec![{ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }]))).lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64); __tmp_x + __tmp_y }; *i.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores46(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a struct on the heap in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = Arc::new(GoCell::new(Some(r#box { n: Arc::new(GoCell::new(Some({ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }))), ..Default::default() }))).clone(); (*p.lock().unwrap().as_mut().unwrap()).next = new_val; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores47(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a struct on the heap in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = Arc::new(GoCell::new(Some(r#box { n: Arc::new(GoCell::new(Some({ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }))), ..Default::default() }))).clone(); (*p.lock().unwrap().as_mut().unwrap()).next = new_val; };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores48(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a map read beside an indexed literal".to_string()))));
    }));
        { let new_val = {
            let __tmp_x = { let __map = { let __map_holder = (*p.lock().unwrap().as_ref().unwrap()).m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) };
            let __tmp_y = { let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![{ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
            __tmp_x + __tmp_y
        }; *i.lock().unwrap() = Some(new_val); };
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores49(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a map read beside an indexed literal in an if".to_string()))));
    }));
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let new_val = {
            let __tmp_x = { let __map = { let __map_holder = (*p.lock().unwrap().as_ref().unwrap()).m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) };
            let __tmp_y = { let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![{ let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
            __tmp_x + __tmp_y
        }; *i.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

///go:noinline
pub fn stores50(p: Arc<GoCell<Option<r#box>>>, r: Arc<GoCell<Option<i64>>>, mut i: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        report(Arc::new(GoCell::new(Some("a map read beside an indexed literal in a loop".to_string()))));
    }));
        for _ in 0..(({ let __range_len = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; __range_len }) as i64) {
        { let new_val = {
            let __tmp_x = { let __map = { let __map_holder = (*p.lock().unwrap().as_ref().unwrap()).m.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) };
            let __tmp_y = { let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![{ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
            __tmp_x + __tmp_y
        }; *i.lock().unwrap() = Some(new_val); };
    }
        {
        let __return_value = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
            0 as i64
        }
    }
}

fn main() {
    go_install_panic_exit();
    for stores in vec![Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores0(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores1(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores2(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores3(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores4(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores5(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores6(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores7(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores8(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores9(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores10(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores11(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores12(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores13(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores14(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores15(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores16(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores17(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores18(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores19(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores20(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores21(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores22(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores23(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores24(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores25(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores26(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores27(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores28(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores29(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores30(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores31(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores32(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores33(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores34(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores35(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores36(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores37(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores38(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores39(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores40(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores41(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores42(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores43(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores44(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores45(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores46(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores47(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores48(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores49(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>))), Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<r#box>>>, __arg1: Arc<GoCell<Option<i64>>>, __arg2: Arc<GoCell<Option<i64>>>| -> i64 { stores50(__arg0, __arg1, __arg2) }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>)))].iter().cloned() {
        {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<r#box>>>, Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = stores.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(None)),
                Arc::new(GoCell::new(None)),
                Arc::new(GoCell::new(Some(1)))
            )
        };
    }
    stores12(
        Arc::new(GoCell::new(Some(r#box { n: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(false))), arr: Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0)))), s: Default::default(), m: Default::default(), next: Default::default() }))),
        Arc::new(GoCell::new(None)),
        Arc::new(GoCell::new(Some(1)))
    );
}