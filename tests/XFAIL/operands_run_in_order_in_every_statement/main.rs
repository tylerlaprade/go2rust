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
use std::thread;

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

fn format_any(value: &(dyn Any + Send + Sync)) -> String {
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() {
        format_map(v)
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<i64>>>>>() {
        format_slice(v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<node>() {
        format!("{}", v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

fn format_any_slice_values(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    let __header = { let guard = slice.lock().unwrap(); (*guard).clone() };
    if let Some(ref s) = __header {
        let formatted: Vec<String> = s.iter().map(|v| format_any(v.as_ref())).collect();
        formatted.join(" ")
    } else {
        String::new()
    }
}

fn format_any_slice(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format!("[{}]", format_any_slice_values(slice))
}

fn format_any_variadic(slice: &Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>) -> String {
    format_any_slice_values(slice)
}

fn go_any_eq(left: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, right: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool {
    if Arc::ptr_eq(left, right) {
        let guard = left.lock().unwrap();
        return match guard.as_ref() {
            None => true,
            Some(value) => go_any_values_eq(value.as_ref(), value.as_ref()),
        };
    }
    let left_guard = left.lock().unwrap();
    let right_guard = right.lock().unwrap();
    match (left_guard.as_ref(), right_guard.as_ref()) {
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => false,
        (Some(left), Some(right)) => go_any_values_eq(left.as_ref(), right.as_ref()),
    }
}

fn go_any_values_eq(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> bool {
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
    panic!("interface comparison with uncomparable dynamic type")
}

/// The key of a map keyed by a float: its value, with -0 made +0, and for
/// a NaN a number of its own, since no NaN equals another.
#[derive(Clone, Copy)]
struct GoFloatKey<T>(pub T, pub u64);

trait GoFloatKeyValue: Copy {
    fn go_is_nan(self) -> bool;
    fn go_key_value(self) -> Self;
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering;
    fn go_key_string(self) -> String;
}

impl GoFloatKeyValue for f64 {
    fn go_is_nan(self) -> bool { self.is_nan() }
    fn go_key_value(self) -> Self { if self == 0.0 { 0.0 } else { self } }
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering { self.total_cmp(&other) }
    fn go_key_string(self) -> String { go_float_string(self, false) }
}

impl GoFloatKeyValue for f32 {
    fn go_is_nan(self) -> bool { self.is_nan() }
    fn go_key_value(self) -> Self { if self == 0.0 { 0.0 } else { self } }
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering { self.total_cmp(&other) }
    fn go_key_string(self) -> String { go_float_string(self as f64, true) }
}

fn go_float_key_nan_number() -> u64 {
    static __GO_FLOAT_KEY_NAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    __GO_FLOAT_KEY_NAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

#[allow(dead_code)]
impl<T: GoFloatKeyValue> GoFloatKey<T> {
    /// The key a value goes into the map under.
    fn new(__value: T) -> Self {
        if __value.go_is_nan() {
            return GoFloatKey(__value, go_float_key_nan_number());
        }
        GoFloatKey(__value.go_key_value(), 0)
    }

    /// The key a lookup or a delete looks for: a NaN finds nothing.
    fn lookup(__value: T) -> Self {
        if __value.go_is_nan() {
            return GoFloatKey(__value, u64::MAX);
        }
        GoFloatKey(__value.go_key_value(), 0)
    }
}

impl<T: GoFloatKeyValue> PartialEq for GoFloatKey<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl<T: GoFloatKeyValue> Eq for GoFloatKey<T> {}

impl<T: GoFloatKeyValue> PartialOrd for GoFloatKey<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: GoFloatKeyValue> Ord for GoFloatKey<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.0.go_is_nan(), other.0.go_is_nan()) {
            (true, true) => self.1.cmp(&other.1),
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.0.go_key_cmp(other.0),
        }
    }
}

impl<T: GoFloatKeyValue> std::fmt::Display for GoFloatKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.go_key_string())
    }
}

impl<T: GoFloatKeyValue + std::fmt::Debug> std::fmt::Debug for GoFloatKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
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
        if __text == GO_UNPRINTABLE_PANIC_VALUE {
            return format_any(&**__inner);
        }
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

struct GoChannelState<T> {
    // The values a receive can take: a buffered channel's values, and the
    // values of unbuffered sends blocked until a receiver takes them, each
    // with its send's ticket and whether the send completed.
    queue: std::collections::VecDeque<(u64, bool, T)>,
    closed: bool,
    // The receivers blocked in recv, oldest first, by ticket. A send hands
    // its value to the oldest, which no other receive can take then.
    waiters: std::collections::VecDeque<u64>,
    handoffs: std::collections::HashMap<u64, T>,
    // The last ticket a send or a receive took.
    next: u64,
    // The tickets of blocked sends whose values a close took back: those
    // sends panic.
    cancelled: std::collections::HashSet<u64>,
    // The sends blocked on a full buffer, oldest first, with their values.
    // A receive that frees a slot moves the oldest into it, and that send
    // completes then (#532).
    pending: std::collections::VecDeque<(u64, T)>,
}

struct GoChannelShared<T> {
    state: std::sync::Mutex<GoChannelState<T>>,
    changed: std::sync::Condvar,
}

struct GoChannel<T> {
    shared: std::sync::Arc<GoChannelShared<T>>,
    is_nil: bool,
    capacity: usize,
}

impl<T> GoChannel<T> {
    fn new() -> Self {
        Self::with_capacity(0, false)
    }

    fn new_buffered(cap: usize) -> Self {
        Self::with_capacity(cap, false)
    }

    fn with_capacity(capacity: usize, is_nil: bool) -> Self {
        GoChannel {
            shared: std::sync::Arc::new(GoChannelShared {
                state: std::sync::Mutex::new(GoChannelState {
                    queue: std::collections::VecDeque::new(),
                    closed: false,
                    waiters: std::collections::VecDeque::new(),
                    handoffs: std::collections::HashMap::new(),
                    next: 0,
                    cancelled: std::collections::HashSet::new(),
                    pending: std::collections::VecDeque::new(),
                }),
                changed: std::sync::Condvar::new(),
            }),
            is_nil,
            capacity,
        }
    }

    // The channel's state. A panic while it was held, as a send on a
    // closed channel that a goroutine recovers from, leaves it usable.
    fn state(&self) -> std::sync::MutexGuard<'_, GoChannelState<T>> {
        self.shared.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn wait<'a>(&'a self, guard: std::sync::MutexGuard<'a, GoChannelState<T>>) -> std::sync::MutexGuard<'a, GoChannelState<T>> {
        self.shared.changed.wait(guard).unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    // A send or a receive on the nil channel blocks forever, as in Go.
    fn block_forever() -> ! {
        loop {
            std::thread::park();
        }
    }

    fn ticket(state: &mut GoChannelState<T>) -> u64 {
        state.next += 1;
        state.next
    }

    // Completes a send now if it can: hands val to the oldest receiver
    // waiting, or queues it in a buffered channel with room. Gives val back
    // otherwise.
    fn complete_send(&self, state: &mut GoChannelState<T>, val: T) -> Option<T> {
        if let Some(receiver) = state.waiters.pop_front() {
            state.handoffs.insert(receiver, val);
        } else if self.capacity > 0 && state.queue.len() < self.capacity {
            let ticket = Self::ticket(state);
            state.queue.push_back((ticket, true, val));
        } else {
            return Some(val);
        }
        self.shared.changed.notify_all();
        None
    }

    fn send(&self, val: T) {
        go_cell_check_none_held("a channel send");
        if self.is_nil() {
            Self::block_forever();
        }
        let mut state = self.state();
        let mut val = val;
        loop {
            if state.closed {
                drop(state);
                panic!("send on closed channel");
            }
            match self.complete_send(&mut state, val) {
                None => return,
                Some(back) => val = back,
            }
            if self.capacity > 0 {
                // A buffered send with the buffer full waits in line. A
                // receive that frees a slot puts the oldest waiting value
                // in it, and the send completes then, as in Go; a close
                // before that takes the value back, and the send panics.
                let ticket = Self::ticket(&mut state);
                state.pending.push_back((ticket, val));
                loop {
                    if state.cancelled.remove(&ticket) {
                        drop(state);
                        panic!("send on closed channel");
                    }
                    if !state.pending.iter().any(|(queued, _)| *queued == ticket) {
                        return;
                    }
                    state = self.wait(state);
                }
            }
            // An unbuffered send with no receiver waiting blocks until one
            // takes its value. A close before that takes the value back,
            // and the send panics.
            let ticket = Self::ticket(&mut state);
            state.queue.push_back((ticket, false, val));
            self.shared.changed.notify_all();
            loop {
                if state.cancelled.remove(&ticket) {
                    drop(state);
                    panic!("send on closed channel");
                }
                if !state.queue.iter().any(|(queued, _, _)| *queued == ticket) {
                    return;
                }
                state = self.wait(state);
            }
        }
    }

    // A select case's send, or a ticker's: false for the nil channel, a
    // full buffered one or an unbuffered one with no receiver waiting,
    // which aren't ready. A closed channel is ready, and sending on it
    // panics.
    fn try_send(&self, val: T) -> bool {
        if self.is_nil() {
            return false;
        }
        let mut state = self.state();
        if state.closed {
            drop(state);
            panic!("send on closed channel");
        }
        self.complete_send(&mut state, val).is_none()
    }

    // Takes the next value a receive can take, if there is one.
    fn take(&self, state: &mut GoChannelState<T>) -> Option<T> {
        let (_, _, value) = state.queue.pop_front()?;
        // The oldest send blocked on the full buffer takes the slot this
        // frees, before anything else can happen to the channel.
        if let Some((ticket, pending)) = state.pending.pop_front() {
            state.queue.push_back((ticket, true, pending));
        }
        self.shared.changed.notify_all();
        Some(value)
    }

    fn recv(&self) -> Option<T> {
        go_cell_check_none_held("a channel receive");
        if self.is_nil() {
            Self::block_forever();
        }
        let mut state = self.state();
        if let Some(value) = self.take(&mut state) {
            return Some(value);
        }
        if state.closed {
            return None;
        }
        // Wait for a send to hand a value to this receiver.
        let ticket = Self::ticket(&mut state);
        state.waiters.push_back(ticket);
        self.shared.changed.notify_all();
        loop {
            if let Some(value) = state.handoffs.remove(&ticket) {
                return Some(value);
            }
            if state.closed {
                state.waiters.retain(|waiting| *waiting != ticket);
                return None;
            }
            state = self.wait(state);
        }
    }

    fn try_recv(&self) -> Option<T> {
        if self.is_nil() {
            return None;
        }
        let mut state = self.state();
        self.take(&mut state)
    }

    // A select case's receive: Some(Some(v)) for a value, Some(None) when
    // the channel is closed and drained, None when nothing is ready yet.
    // It never waits on a receive blocked on the channel, and never takes
    // a value a send handed to one.
    fn try_recv_select(&self) -> Option<Option<T>> {
        if self.is_nil() {
            return None;
        }
        let mut state = self.state();
        if let Some(value) = self.take(&mut state) {
            return Some(Some(value));
        }
        if state.closed {
            Some(None)
        } else {
            None
        }
    }

    fn close(&self) {
        if self.is_nil() {
            panic!("close of nil channel");
        }
        let mut state = self.state();
        if state.closed {
            drop(state);
            panic!("close of closed channel");
        }
        state.closed = true;
        // The values of blocked unbuffered sends were never received: their
        // sends panic. A buffered value, or one a send handed to a waiting
        // receiver, is still received.
        let mut kept = std::collections::VecDeque::new();
        while let Some((ticket, completed, value)) = state.queue.pop_front() {
            if completed {
                kept.push_back((ticket, completed, value));
            } else {
                state.cancelled.insert(ticket);
            }
        }
        state.queue = kept;
        // The sends still waiting for a slot panic too.
        while let Some((ticket, _)) = state.pending.pop_front() {
            state.cancelled.insert(ticket);
        }
        drop(state);
        self.shared.changed.notify_all();
    }

    fn is_nil(&self) -> bool {
        self.is_nil
    }

    fn len(&self) -> usize {
        if self.capacity == 0 {
            0
        } else {
            self.state().queue.len()
        }
    }

    fn capacity(&self) -> usize {
        self.capacity
    }
}

impl<T> Clone for GoChannel<T> {
    fn clone(&self) -> Self {
        GoChannel {
            shared: self.shared.clone(),
            is_nil: self.is_nil,
            capacity: self.capacity,
        }
    }
}

impl<T> Default for GoChannel<T> {
    fn default() -> Self {
        Self::with_capacity(0, true)
    }
}

impl<T> std::fmt::Debug for GoChannel<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "GoChannel")
    }
}

// Two channels are equal when they are the same channel, as == compares
// them in Go, or both nil.
impl<T> PartialEq for GoChannel<T> {
    fn eq(&self, other: &Self) -> bool {
        (self.is_nil() && other.is_nil()) || std::sync::Arc::ptr_eq(&self.shared, &other.shared)
    }
}

impl<T> Eq for GoChannel<T> {}

impl<T> Iterator for GoChannel<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.recv()
    }
}

impl<T> GoChannel<T> {
    pub fn try_send_select(&self, pending: &mut Option<T>) -> bool {
        if self.is_nil() {
            return false;
        }
        let mut state = self.state();
        if state.closed {
            drop(state);
            panic!("send on closed channel");
        }
        match self.complete_send(&mut state, pending.take().unwrap()) {
            None => true,
            Some(back) => {
                *pending = Some(back);
                false
            }
        }
    }

    // A select whose send found no receiver offers its value while it
    // waits, as a blocked unbuffered send does: a receive, a select's too,
    // can take it. Gives the offer's ticket, or 0 for a buffered or nil
    // channel, which a receive's take or the next poll serves.
    pub fn offer_select_send(&self, pending: &mut Option<T>) -> u64 {
        if self.is_nil() || self.capacity > 0 || pending.is_none() {
            return 0;
        }
        let mut state = self.state();
        if state.closed {
            drop(state);
            panic!("send on closed channel");
        }
        let ticket = Self::ticket(&mut state);
        state.queue.push_back((ticket, false, pending.take().unwrap()));
        self.shared.changed.notify_all();
        ticket
    }

    // Takes the offer back before the select tries its cases again: true
    // with the value back in pending, false when a receive took it, and the
    // send happened. A close took the value back, and the send panics.
    pub fn withdraw_select_offer(&self, ticket: u64, pending: &mut Option<T>) -> bool {
        let mut state = self.state();
        if state.cancelled.remove(&ticket) {
            drop(state);
            panic!("send on closed channel");
        }
        match state.queue.iter().position(|(queued, _, _)| *queued == ticket) {
            Some(at) => {
                let (_, _, value) = state.queue.remove(at).unwrap();
                *pending = Some(value);
                true
            }
            None => false,
        }
    }
}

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
    if val.is::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>() { return "map[string]int" }
    if val.is::<Arc<GoCell<Option<Vec<i64>>>>>() { return "[]int" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<node>() { return "main.node" }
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
pub struct node {
    pub n: Arc<GoCell<Option<i64>>>,
    pub s: Arc<GoCell<Option<Vec<i64>>>>,
    pub next: Arc<GoCell<Option<node>>>,
}

impl node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.s.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = self.next.clone();
        Self {
            n: __go_clone_0_0,
            s: __go_clone_1_0,
            next: __go_clone_2_0,
        }
    }
}


impl Default for node {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        Self {
            n: __go_default_0_0,
            s: __go_default_1_0,
            next: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.s));
        let __go_fmt_2 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}


pub(crate) struct GoGlobalMapSync<T> {
    slot: std::sync::Mutex<std::sync::Arc<GoCell<Option<T>>>>,
}
// A lock of the map, which keeps the map's handle while it is held.
pub(crate) struct GoGlobalMapGuard<T: 'static> {
    guard: GoCellGuard<'static, Option<T>>,
    _handle: std::sync::Arc<GoCell<Option<T>>>,
}
impl<T: 'static> std::ops::Deref for GoGlobalMapGuard<T> {
    type Target = Option<T>;
    fn deref(&self) -> &Option<T> { &self.guard }
}
impl<T: 'static> std::ops::DerefMut for GoGlobalMapGuard<T> {
    fn deref_mut(&mut self) -> &mut Option<T> { &mut self.guard }
}
impl<T: 'static> GoGlobalMapSync<T> {
    pub(crate) fn new() -> Self {
        Self { slot: std::sync::Mutex::new(std::sync::Arc::new(GoCell::new(None))) }
    }
    pub(crate) fn clone(&self) -> std::sync::Arc<GoCell<Option<T>>> {
        self.slot.lock().unwrap().clone()
    }
    // Assigning a map to the variable makes it that map's handle.
    pub(crate) fn set(&self, handle: std::sync::Arc<GoCell<Option<T>>>) {
        *self.slot.lock().unwrap() = handle;
    }
    pub(crate) fn lock(&self) -> std::sync::LockResult<GoGlobalMapGuard<T>> {
        let handle = self.clone();
        // The guard keeps the handle, and is dropped before it.
        let mutex: &'static GoCell<Option<T>> = unsafe { &*std::sync::Arc::as_ptr(&handle) };
        match mutex.lock() {
            Ok(guard) => Ok(GoGlobalMapGuard { guard, _handle: handle }),
            Err(poisoned) => Err(std::sync::PoisonError::new(GoGlobalMapGuard { guard: poisoned.into_inner(), _handle: handle })),
        }
    }
}

pub(crate) static base_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static total: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static list_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<i64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static table_1: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static lit: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> i64 + Send + Sync>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static pairA: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static pairB: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *base_1.lock().unwrap() = Some(0);
    *total.lock().unwrap() = Some(0);
    *list_1.lock().unwrap() = Some(Vec::nil());
    *table_1.lock().unwrap() = None;
    *pairA.lock().unwrap() = Some(0);
    *pairB.lock().unwrap() = Some(0);
    *base_1.lock().unwrap() = Some(1);
    *total.lock().unwrap() = Some({ let __go_rhs_1 = Arc::new(GoCell::new(Some(bump()))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*base_1.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value });
    {
        let mut __go_slice = Vec::<i64>::with_capacity(2);
        __go_slice.push(({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        __go_slice.push(bump());
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *list_1.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_map = BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::new();
        __go_map.insert((*base_1.lock().unwrap().as_ref().unwrap()), Arc::new(GoCell::new(Some(bump()))));
        *table_1.lock().unwrap() = Some(__go_map);
    }
    *lit.lock().unwrap() = Some(Arc::new(move |p: Arc<GoCell<Option<node>>>| -> i64 {
        return { let __go_rhs_2 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_2.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
    }) as Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> i64 + Send + Sync>);
    *pairA.lock().unwrap() = Some(({ let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    *pairB.lock().unwrap() = Some(bump());
}


impl node {
    pub fn val(&self, a: Arc<GoCell<Option<i64>>>) -> i64 {
        return { let __tmp_x = { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 100; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y };
    }

    pub fn up(&mut self) -> i64 {
        { let __target = self.n.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }
}

pub fn bump() -> i64 {
    { let mut guard = base_1.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    (*base_1.lock().unwrap().as_ref().unwrap())
}

pub fn guard(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "panic:".to_string()), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };

        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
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
            ()
        }
    }
}

pub fn results(p: Arc<GoCell<Option<node>>>) -> (i64, i64) {
    return (
        { let __arg_value = (*(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap()); __arg_value },
        { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }
    );
}

pub fn named(p: Arc<GoCell<Option<node>>>) -> (i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut a: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut b: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut a_defer_captured = a.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut a_defer_captured = a_defer_captured.clone();
        { let __rhs = 100; let mut guard = a_defer_captured.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
        { let new_val = { let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; *a.lock().unwrap() = Some(new_val); };;
        { let new_val = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; *b.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*a.lock().unwrap().as_ref().unwrap()), (*b.lock().unwrap().as_ref().unwrap()));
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
            ((*a.lock().unwrap().as_ref().unwrap()), (*b.lock().unwrap().as_ref().unwrap()))
        }
    }
}

pub fn gen__string(p: Arc<GoCell<Option<node>>>, f: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    {
        let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some({ let __go_rhs_3 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_3.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value })))
        )
    }
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        println!("{} {} {} {} {} {}", format!("{}", { let __v = (*total.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&list_1.clone())), format!("{}", format_map(&table_1.clone())), format!("{}", { let __v = (*pairA.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*pairB.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*base_1.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        let mut p = Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(1))), ..Default::default() })));
        println!("{}", format!("{}", {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<node>>>) -> i64 + Send + Sync> = lit.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                p.clone()
            )
        }));
        { let new_val = Arc::new(GoCell::new(Some(node { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }))).clone(); p = new_val; };
        let mut ok = Arc::new(GoCell::new(Some({
            let __go_cond_0 = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x > __tmp_y };
            if __go_cond_0 {
                let __go_cond_1 = {
                    let __tmp_x = { let __go_rhs_4 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_4.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
                    let __tmp_y = 22;
                    __tmp_x == __tmp_y
                };
                __go_cond_1
            } else {
                false
            }
        })));
        println!("{} {} {}", format!("{}", "and".to_string()), format!("{}", { let __v = (*ok.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        { let new_val = {
            let __go_cond_0 = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x < __tmp_y };
            if __go_cond_0 {
                true
            } else {
                let __go_cond_1 = {
                    let __tmp_x = { let __go_rhs_5 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_5.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
                    let __tmp_y = 33;
                    __tmp_x == __tmp_y
                };
                __go_cond_1
            }
        }; *ok.lock().unwrap() = Some(new_val); };
        println!("{} {} {}", format!("{}", "or".to_string()), format!("{}", { let __v = (*ok.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        if {
            let __tmp_x = { let __go_rhs_6 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_6.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
            let __tmp_y = 44;
            __tmp_x == __tmp_y
        } {
            println!("{}", format!("{}", "case new".to_string()));
        } else {
            println!("{} {}", format!("{}", "case old".to_string()), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        }
        { let _switch_val = 55;
    if _switch_val == (1) || _switch_val == ({ let __go_rhs_7 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_7.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) {
            println!("{}", format!("{}", "tag new".to_string()));
        } else {
            println!("{} {}", format!("{}", "tag old".to_string()), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        }
    }
        if { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x < __tmp_y } {
    } else if {
        let __tmp_x = { let __go_rhs_8 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_8.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
        let __tmp_y = 66;
        __tmp_x == __tmp_y
    } {
        println!("{}", format!("{}", "elseif new".to_string()));
    }
        let mut i = Arc::new(GoCell::new(Some({ let __go_rhs_9 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_9.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value })));
    while {
        let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
        let __tmp_y = { let __go_rhs_10 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_10.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
        __tmp_x < __tmp_y
    } {
        println!("{} {} {}", format!("{}", "for".to_string()), format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        if { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 20; __tmp_x > __tmp_y } {
        break
    }
        { let __rhs = { let __go_rhs_11 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_11.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }; let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
        let (mut __go_mv_1_0, mut __go_mv_1_1) = results(p.clone());
        println!("{} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1));
        let (mut __go_mv_2_0, mut __go_mv_2_1) = named(p.clone());
        println!("{} {}", format!("{}", __go_mv_2_0), format!("{}", __go_mv_2_1));
        println!("{}", format!("{}", (*gen__string(
            p.clone(),
            Arc::new(GoCell::new(Some(Arc::new(move |i: Arc<GoCell<Option<i64>>>| -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "g".to_string())))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))
        ).lock().unwrap().as_ref().unwrap())));
        let p_closure_clone = p.clone(); { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __go_print_arg_1 = { let __recv = p_closure_clone.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; let __go_print_value = println!("{} {} {}", format!("{}", "lit".to_string()), format!("{}", (*{ let __field = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", __go_print_arg_1)); __go_print_value };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
        let mut __go_call_arg_1 = Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })));
    let mut __go_call_arg_2 = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result };
    let __go_call_arg_1_defer_captured = Arc::new(GoCell::new((*__go_call_arg_1.lock().unwrap()).clone())); let __go_call_arg_2_defer_captured = __go_call_arg_2.clone(); __defer_stack.push(Box::new(move || {
        println!("{} {} {}", format!("{}", "defer".to_string()), format!("{}", { let __v = (*__go_call_arg_1_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", __go_call_arg_2_defer_captured));
    }));
        let mut x = Arc::new(GoCell::new(Some(vec![
            Box::new((*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>,
            Box::new({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }) as Box<dyn Any + Send + Sync>,
            Box::new(Arc::new(GoCell::new(Some(vec![{ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }, { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }]))).clone()) as Box<dyn Any + Send + Sync>,
            Box::new(node { n: Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))), s: Arc::new(GoCell::new(Some(vec![{ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }]))), ..Default::default() }) as Box<dyn Any + Send + Sync>,
            Box::new(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some((*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()))))), ("b".to_string(), Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))))])))).clone()) as Box<dyn Any + Send + Sync>,
        ])));
        println!("{}", format_any_variadic(&x));
        for __range_index in 0..({ let __range_len = {
    let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).s.clone();
    let __seq_guard = __seq_holder.lock().unwrap();
    let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
    let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
    std::mem::drop(__seq_guard);
    let __low = ({ let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x - __tmp_y }) as usize;
    let __high = ({ let __tmp_x = 0; let __tmp_y = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; __tmp_x * __tmp_y }) as usize;
    let __max = __source_cap;
    __seq.reslice3_zeroed(__low, __high, __max)
}.len(); __range_len }) {
        let i = __range_index as i64;
        println!("{}", format!("{}", i));
    }
        for __range_index in 0..({ let __range_len = vec![{ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }, { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }].len(); __range_len }) {
        let i = __range_index as i64;
        println!("{} {} {}", format!("{}", "range".to_string()), format!("{}", i), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }
        let mut c = GoChannel::<i64>::new_buffered(4 as usize);
        { let __send_chan = &c; let __send_value = { let __go_rhs_12 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_12.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }; __send_chan.send(__send_value); }
        println!("{}", format!("{}", c.recv().unwrap_or_default()));
        {
    let __go_select_channel_0 = c.clone();
    let mut __go_select_value_0 = Some({ let __go_rhs_13 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_13.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value });
    let mut __go_select_offer: u64 = 0;
    loop {
        if __go_select_offer != 0 && !__go_select_channel_0.withdraw_select_offer(std::mem::replace(&mut __go_select_offer, 0), &mut __go_select_value_0) {
            break;
        }
        if __go_select_channel_0.try_send_select(&mut __go_select_value_0) {
            break;
        }
        __go_select_offer = __go_select_channel_0.offer_select_send(&mut __go_select_value_0);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    }
        println!("{}", format!("{}", c.recv().unwrap_or_default()));
        {
    let _ts_subject = Arc::new(GoCell::new(Some(Box::new({ let __go_rhs_14 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 10; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_14.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value }) as Box<dyn Any + Send + Sync>))).clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let v = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        println!("{} {}", format!("{}", "typeswitch".to_string()), format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }));;
    }
    }
        let mut w: Arc<GoCell<Option<AnonymousStruct1>>> = Arc::new(GoCell::new(Some(Default::default())));
        {
            let __go_lhs_sequence_0 = (*w.lock().unwrap().as_ref().unwrap()).a.clone();
            let __go_lhs_index_0 = ({ let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x - __tmp_y }) as usize;
            let __tmp_0 = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result };
            let __tmp_1 = 40;
            (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            *(*p.lock().unwrap().as_ref().unwrap()).n.lock().unwrap() = Some(__tmp_1);
        };
        println!("{} {}", format!("{}", { let __v = (*w.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
        let c_thread = c.clone(); let __go_arg_0 = Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))); let __go_arg_1 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let __closure = move |a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>| {
            { let __send_chan = &c_thread; let __send_value = { let __tmp_x = { let __tmp_x = { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1000; __tmp_x * __tmp_y }; let __tmp_y = { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __send_chan.send(__send_value); };
        };
        __closure(__go_arg_0, __go_arg_1);
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        println!("{}", format!("{}", c.recv().unwrap_or_default()));
        let mut i: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>)));
        println!("{} {} {} {}", format!("{}", "eq".to_string()), format!("{}", { let __go_cmp_call_15 = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; let __go_binary_value = go_any_eq(&i, &Arc::new(GoCell::new(Some(Box::new({
    let __tmp_x = { let __go_rhs_16 = Arc::new(GoCell::new(Some(__go_cmp_call_15))); let __go_binary_value = { let __tmp_x = { let __tmp_x = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x - __tmp_y }; let __tmp_y = { let __v = (*__go_rhs_16.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x + __tmp_y }; __go_binary_value };
    let __tmp_y = (*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap());
    __tmp_x - __tmp_y
}) as Box<dyn Any + Send + Sync>)))); __go_binary_value }), format!("{}", { let __go_cmp_call_17 = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; let __go_binary_value = go_any_eq(&Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>))), &Arc::new(GoCell::new(Some(Box::new(__go_cmp_call_17) as Box<dyn Any + Send + Sync>)))); __go_binary_value }), format!("{}", { let __go_cmp_call_18 = { let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }; let __go_binary_value = !{ let __right_holder = Arc::new(GoCell::new(Some(Box::new(__go_cmp_call_18) as Box<dyn Any + Send + Sync>))); go_any_eq(&i, &__right_holder) }; __go_binary_value }));
        println!("{} {} {}", format!("{}", { let __method_args = (Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))),); { let __recv = p.clone(); let __recv_ptr: *const node = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const node }; let __result = unsafe { &*__recv_ptr }.val(__method_args.0); __result } }), format!("{}", ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }).val(Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))))), format!("{}", { let __call_arg1 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); { let __f = Arc::new(move |__arg0: Arc<GoCell<Option<node>>>, __arg1: Arc<GoCell<Option<i64>>>| -> i64 { { let __recv = __arg0.clone(); let __result = (*__recv.lock().unwrap().as_ref().unwrap()).val(__arg1); __result } }) as Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>; (__f)(
    Arc::new(GoCell::new(Some({ let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }))),
    __call_arg1
) } }));
        let mut m = Arc::new(GoCell::new(Some({ let mut __recv = { let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.val(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> })));
        println!("{} {}", format!("{}", {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = m.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result })))
            )
        }), format!("{}", { let __call_arg1 = Arc::new(GoCell::new(Some({ let __recv = p.clone(); let __recv_ptr: *mut node = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut node }; let __result = unsafe { &mut *__recv_ptr }.up(); __result }))); { let __f = Arc::new(move |
    __arg0: Arc<GoCell<Option<node>>>,
    __arg1: Arc<GoCell<Option<i64>>>
| -> i64 {
    {
        let __recv = __arg0.clone();
        let __recv_ptr: *const node = {
            let __recv_guard = __recv.lock().unwrap();
            __recv_guard.as_ref().unwrap() as *const node
        };
        let __result = unsafe { &*__recv_ptr }.val(__arg1);
        __result
    }
}) as Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>; (__f)(
    p.clone(),
    __call_arg1
) } }));
        let mut e: Arc<GoCell<Option<node>>> = Arc::new(GoCell::new(None));
        let (mut zero, mut five) = (Arc::new(GoCell::new(Some(0i64))), Arc::new(GoCell::new(Some(5i64))));
        let mut s = Arc::new(GoCell::new(Some(vec![1i64, 2i64, 3i64])));
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("iface-concrete".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __right_holder = Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as Box<dyn Any + Send + Sync>))); go_any_eq(&Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>))), &__right_holder) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("concrete-iface".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __left_holder = Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as Box<dyn Any + Send + Sync>))); go_any_eq(&__left_holder, &Arc::new(GoCell::new(Some(Box::new((*{ let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as Box<dyn Any + Send + Sync>)))) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("concrete-iface2".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __left_holder = Arc::new(GoCell::new(Some(Box::new({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as Box<dyn Any + Send + Sync>))); go_any_eq(&__left_holder, &Arc::new(GoCell::new(Some(Box::new({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as Box<dyn Any + Send + Sync>)))) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); guard(
            Arc::new(GoCell::new(Some("iface var".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __right_holder = Arc::new(GoCell::new(Some(Box::new({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as Box<dyn Any + Send + Sync>))); go_any_eq(&i_closure_clone, &__right_holder) }), format!("{}", (*{ let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("method expr".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __f = Arc::new(move |
            __arg0: Arc<GoCell<Option<node>>>,
            __arg1: Arc<GoCell<Option<i64>>>
        | -> i64 {
            {
                let __recv = __arg0.clone();
                let __recv_ptr: *const node = {
                    let __recv_guard = __recv.lock().unwrap();
                    __recv_guard.as_ref().unwrap() as *const node
                };
                let __result = unsafe { &*__recv_ptr }.val(__arg1);
                __result
            }
        }) as Arc<dyn Fn(Arc<GoCell<Option<node>>>, Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync>; (__f)(
            e_closure_clone.clone(),
            Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })))
        ) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("method value".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut f = Arc::new(GoCell::new(Some({ let mut __recv = { let __v = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; Arc::new(move |__arg0: Arc<GoCell<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.val(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> })));
        println!("{}", format!("{}", {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> i64 + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })))
            )
        }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("go".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __go_call_arg_3 = Arc::new(GoCell::new(Some({ let __v = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })));
    let mut __go_call_arg_4 = Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) })));
    let __go_call_arg_3_thread = { let __defer_receiver = (*__go_call_arg_3.lock().unwrap()).as_ref().map(|__value| __value.__go_value_clone()); Arc::new(GoCell::new(__defer_receiver)) }; let __go_call_arg_4_thread = Arc::new(GoCell::new(Some((*__go_call_arg_4.lock().unwrap().as_ref().unwrap()).clone()))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __recv = __go_call_arg_3_thread.clone(); let __recv_ptr: *const node = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const node }; let __result = unsafe { &*__recv_ptr }.val(Arc::new(GoCell::new(Some({ let __arg_holder = __go_call_arg_4_thread.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() })))); __result };
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); guard(
            Arc::new(GoCell::new(Some("return pair".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        let e_closure_clone_closure_clone = e_closure_clone.clone(); let five_closure_clone_closure_clone = five_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); let mut f = Arc::new(GoCell::new(Some(Arc::new(move || -> (i64, i64) {
        return (
            { let __arg_value = { let __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value },
            { let __arg_value = (*(*e_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).n.lock().unwrap().as_ref().unwrap()); __arg_value }
        );
    }) as Arc<dyn Fn() -> (i64, i64) + Send + Sync>)));
        let (mut __go_mv_3_0, mut __go_mv_3_1) = {
            let __f: Arc<dyn Fn() -> (i64, i64) + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
println!("{} {}", format!("{}", __go_mv_3_0), format!("{}", __go_mv_3_1));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("struct".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", node { next: { let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).next.clone(); __field }, n: Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }))), ..Default::default() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("array eq".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __tmp_x = (*Arc::new(GoCell::new(Some([{ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }, 1i64]))).lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = (*Arc::new(GoCell::new(Some([{ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }, 2i64]))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("string cat".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", format!("{}{}", (*Arc::new(GoCell::new(Some(format!("{}", format!("{}", { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }))))).lock().unwrap().as_ref().unwrap()), (*Arc::new(GoCell::new(Some(({ let __s = &("abc".to_string()); __s.as_bytes()[({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }) as usize] } as char).to_string()))).lock().unwrap().as_ref().unwrap()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("shift".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __shift_x = ({ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }) as i64; let __shift_c = (-((({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x - __tmp_y })))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = 1i64; let __shift_c = ({ let __selector_holder = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("conv".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some({
            let __seq_holder = s_closure_clone.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = ({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))))), format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let i_closure_clone = i.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("assert".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", ({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<String>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "string")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "string")
        }
    })), format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let i_closure_clone = i.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("assert2".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }), format!("{}", ({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<String>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "string")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "string")
        }
    })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let i_closure_clone = i.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("assert ptr".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __text = match { let __pointee = (*({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<node>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.node")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.node")
        }
    }).lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let five_closure_clone = five.clone(); let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); guard(
            Arc::new(GoCell::new(Some("assert ptr2".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }), format!("{}", { let __text = match { let __pointee = (*({
        let val = i_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<node>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.node")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.node")
        }
    }).lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{}", __value), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("make".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", format_slice(&Arc::new(GoCell::new(Some(vec![0i64; ((*{ let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())) as usize]))))), format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("make2".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }), format!("{}", format_slice(&Arc::new(GoCell::new(Some(vec![0i64; ({ let __tmp_x = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y }) as usize]))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let five_closure_clone = five.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("min".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }), format!("{}", std::cmp::min(((*{ let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()) as i64), ({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("and panic".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }), format!("{}", { let __tmp_x = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x == __tmp_y } && { let __tmp_x = (*{ let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x == __tmp_y }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("float map".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", format_map(&Arc::new(GoCell::new(Some(BTreeMap::<GoFloatKey<f64>, Arc<GoCell<Option<i64>>>>::from([(GoFloatKey::<f64>::new({ let __v = Arc::new(GoCell::new(Some({ let __selector_holder = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned } as f64))); let __guard = __v.lock().unwrap(); let __owned = (*__guard.as_ref().unwrap()).clone(); __owned }), Arc::new(GoCell::new(Some({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }))))])))))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); guard(
            Arc::new(GoCell::new(Some("neg".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __tmp_x = -((({ let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) }))); let __tmp_y = (*{ let __field = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }), format!("{}", !{ let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let e_closure_clone = e.clone(); let five_closure_clone = five.clone(); let s_closure_clone = s.clone(); guard(
            Arc::new(GoCell::new(Some("closure call".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<i64>>>, b: Arc<GoCell<Option<i64>>>| {
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>, Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(
        Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*five_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value }))),
        Arc::new(GoCell::new(Some({ let __selector_holder = (*e_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))
    ) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );

        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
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
            ()
        }
    }
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub a: Arc<GoCell<Option<[i64; 2]>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| 0))));
        Self {
            a: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.a));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
