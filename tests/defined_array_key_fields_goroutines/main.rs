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
    // Go prints a float in a panic as +1.500000e+000; a float32 is widened
    // to float64 first, as Go's print does.
    let __float = __payload
        .downcast_ref::<f64>()
        .copied()
        .or_else(|| __payload.downcast_ref::<f32>().map(|__value| *__value as f64));
    if let Some(__value) = __float {
        if __value.is_nan() {
            return String::from("NaN");
        }
        if __value.is_infinite() {
            return String::from(if __value > 0.0 { "+Inf" } else { "-Inf" });
        }
        let __text = format!("{:+.6e}", __value);
        if let Some((__mantissa, __exponent)) = __text.split_once('e') {
            let __exponent: i32 = __exponent.parse().unwrap_or(0);
            return format!("{}e{}{:03}", __mantissa, if __exponent < 0 { '-' } else { '+' }, __exponent.abs());
        }
        return __text;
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

struct WaitGroup {
    count: std::sync::Arc<(std::sync::Mutex<i64>, std::sync::Condvar)>,
}

impl WaitGroup {
    fn new() -> Self {
        WaitGroup {
            count: std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new())),
        }
    }

    fn add(&self, n: i64) {
        let (lock, _) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count += n;
    }

    fn done(&self) {
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        *count -= 1;
        if *count <= 0 {
            cvar.notify_all();
        }
    }

    fn wait(&self) {
        go_cell_check_none_held("a sync.WaitGroup");
        let (lock, cvar) = &*self.count;
        let mut count = lock.lock().unwrap();
        while *count > 0 {
            count = cvar.wait(count).unwrap();
        }
    }
}

impl Clone for WaitGroup {
    fn clone(&self) -> Self {
        WaitGroup {
            count: self.count.clone(),
        }
    }
}

impl Default for WaitGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for WaitGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WaitGroup")
    }
}

struct GoMutex {
    inner: std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
    is_nil: bool,
}

struct GoMutexGuard {
    mutex: GoMutex,
    active: bool,
}

impl GoMutex {
    fn new() -> Self {
        GoMutex {
            inner: std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new())),
            is_nil: false,
        }
    }

    fn nil() -> Self {
        GoMutex {
            inner: std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new())),
            is_nil: true,
        }
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        if left.is_nil || right.is_nil {
            return left.is_nil && right.is_nil;
        }
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn lock(&self) {
        if self.is_nil { panic!("nil *sync.Mutex"); }
        go_cell_check_none_held("a sync.Mutex");
        let (state, ready) = &*self.inner;
        let mut locked = state.lock().unwrap();
        while *locked {
            locked = ready.wait(locked).unwrap();
        }
        *locked = true;
    }

    fn unlock(&self) {
        if self.is_nil { panic!("nil *sync.Mutex"); }
        let (state, ready) = &*self.inner;
        let mut locked = state.lock().unwrap();
        if !*locked {
            panic!("sync.Mutex: unlock of unlocked mutex");
        }
        *locked = false;
        ready.notify_one();
    }

    fn guard(&self) -> GoMutexGuard {
        self.lock();
        GoMutexGuard {
            mutex: self.clone(),
            active: true,
        }
    }
}

impl Drop for GoMutexGuard {
    fn drop(&mut self) {
        if self.active {
            self.mutex.unlock();
            self.active = false;
        }
    }
}

impl Default for GoMutex {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for GoMutex {
    fn clone(&self) -> Self {
        GoMutex {
            inner: self.inner.clone(),
            is_nil: self.is_nil,
        }
    }
}

impl std::fmt::Debug for GoMutex {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Mutex")
    }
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

/// A struct with a field of a defined array type is comparable and keys a
/// map: the defined array compares its elements (#344). Goroutines count
/// keys under a mutex.
#[derive(Debug, Clone)]
pub struct Point {
    pub x: Arc<GoCell<Option<i64>>>,
}

impl Point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
        }
    }
}


impl Default for Point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.x.lock().unwrap().as_ref().cloned() }; let __right = { other.x.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Point {}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.x.lock().unwrap().as_ref().cloned() };
            let __right = { other.x.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct Pair(pub Arc<GoCell<Option<[Point; 2]>>>);

impl PartialEq for Pair {
    fn eq(&self, other: &Self) -> bool {
        if Arc::ptr_eq(&self.0, &other.0) { return true; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left == __right
    }
}

impl Eq for Pair {}

impl PartialOrd for Pair {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Pair {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.cmp(&__right)
    }
}

impl Default for Pair {
    fn default() -> Self {
        Pair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default())))))
    }
}

impl Pair {
    pub fn __go_value_clone(&self) -> Self {
        Pair(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.each_ref().map(|__go_elem| __go_elem.__go_value_clone())))))
    }
}

impl Display for Pair {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct Vec3(pub Arc<GoCell<Option<[i64; 3]>>>);

impl Eq for Vec3 {}

impl PartialOrd for Vec3 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Vec3 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.cmp(&__right)
    }
}

impl Default for Vec3 {
    fn default() -> Self {
        Vec3(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl Vec3 {
    pub fn __go_value_clone(&self) -> Self {
        Vec3(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for Vec3 {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for Vec3 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


/// KeyPair holds a Pair, Twin is declared through an alias of an array, and
/// Ptrs and PtrGrid hold pointers, which keys compare by identity.
#[derive(Debug, Clone)]
pub struct KeyPair(pub Arc<GoCell<Option<[Point; 2]>>>);

impl PartialEq for KeyPair {
    fn eq(&self, other: &Self) -> bool {
        if Arc::ptr_eq(&self.0, &other.0) { return true; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left == __right
    }
}

impl Eq for KeyPair {}

impl PartialOrd for KeyPair {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for KeyPair {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.cmp(&__right)
    }
}

impl Default for KeyPair {
    fn default() -> Self {
        KeyPair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default())))))
    }
}

impl KeyPair {
    pub fn __go_value_clone(&self) -> Self {
        KeyPair(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.each_ref().map(|__go_elem| __go_elem.__go_value_clone())))))
    }
}

impl Display for KeyPair {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub type Raw = Arc<GoCell<Option<[i64; 1]>>>;


#[derive(Debug, Clone)]
pub struct Twin(pub Raw);

impl Eq for Twin {}

impl PartialOrd for Twin {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Twin {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.cmp(&__right)
    }
}

impl Default for Twin {
    fn default() -> Self {
        Twin(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl Twin {
    pub fn __go_value_clone(&self) -> Self {
        Twin(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for Twin {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for Twin {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone)]
pub struct Ptrs(pub Arc<GoCell<Option<[Arc<GoCell<Option<i64>>>; 1]>>>);

impl PartialEq for Ptrs {
    fn eq(&self, other: &Self) -> bool {
        if Arc::ptr_eq(&self.0, &other.0) { return true; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.iter().flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>() == __right.iter().flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>()
    }
}

impl Eq for Ptrs {}

impl PartialOrd for Ptrs {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Ptrs {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.iter().flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>().cmp(&__right.iter().flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>())
    }
}

impl Default for Ptrs {
    fn default() -> Self {
        Ptrs(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Arc::new(GoCell::new(None::<i64>)))))))
    }
}

impl Ptrs {
    pub fn __go_value_clone(&self) -> Self {
        Ptrs(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl Display for Ptrs {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        let __go_cell = { self.0.lock().unwrap().clone() };
        write!(f, "{}", __go_cell.as_ref().map(|__go_row| format!("[{}]", __go_row.iter().map(|__go_row| { let __go_some = __go_row.lock().unwrap().is_some(); if __go_some { format!("0x{:x}", Arc::as_ptr(__go_row) as *const () as usize) } else { "<nil>".to_string() } }).collect::<Vec<_>>().join(" "))).unwrap_or_default())
    }
}


#[derive(Debug, Clone)]
pub struct PtrGrid(pub Arc<GoCell<Option<[[Arc<GoCell<Option<i64>>>; 1]; 2]>>>);

impl PartialEq for PtrGrid {
    fn eq(&self, other: &Self) -> bool {
        if Arc::ptr_eq(&self.0, &other.0) { return true; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.iter().flat_map(|__go_row| __go_row.iter()).flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>() == __right.iter().flat_map(|__go_row| __go_row.iter()).flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>()
    }
}

impl Eq for PtrGrid {}

impl PartialOrd for PtrGrid {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for PtrGrid {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) { return std::cmp::Ordering::Equal; }
        let __left = { self.0.lock().unwrap().clone() };
        let __right = { other.0.lock().unwrap().clone() };
        __left.iter().flat_map(|__go_row| __go_row.iter()).flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>().cmp(&__right.iter().flat_map(|__go_row| __go_row.iter()).flat_map(|__go_row| __go_row.iter()).map(|__go_ptr| { let __go_some = __go_ptr.lock().unwrap().is_some(); (__go_some, if __go_some { Arc::as_ptr(__go_ptr) as *const () as usize } else { 0 }) }).collect::<Vec<_>>())
    }
}

impl Default for PtrGrid {
    fn default() -> Self {
        PtrGrid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<i64>))))))))
    }
}

impl PtrGrid {
    pub fn __go_value_clone(&self) -> Self {
        PtrGrid(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl Display for PtrGrid {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        let __go_cell = { self.0.lock().unwrap().clone() };
        write!(f, "{}", __go_cell.as_ref().map(|__go_row| format!("[{}]", __go_row.iter().map(|__go_row| format!("[{}]", __go_row.iter().map(|__go_row| { let __go_some = __go_row.lock().unwrap().is_some(); if __go_some { format!("0x{:x}", Arc::as_ptr(__go_row) as *const () as usize) } else { "<nil>".to_string() } }).collect::<Vec<_>>().join(" "))).collect::<Vec<_>>().join(" "))).unwrap_or_default())
    }
}


#[derive(Debug, Clone)]
pub struct Shapes {
    pub r: Arc<GoCell<Option<KeyPair>>>,
    pub t: Arc<GoCell<Option<Twin>>>,
}

impl Shapes {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.t.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r: __go_clone_0_0,
            t: __go_clone_1_0,
        }
    }
}


impl Default for Shapes {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(KeyPair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default()))))))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Twin(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0))))))));
        Self {
            r: __go_default_0_0,
            t: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Shapes {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.t.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Shapes {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r.lock().unwrap().as_ref().cloned() }; let __right = { other.r.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.t.lock().unwrap().as_ref().cloned() }; let __right = { other.t.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Shapes {}

impl PartialOrd for Shapes {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Shapes {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.r.lock().unwrap().as_ref().cloned() };
            let __right = { other.r.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.t.lock().unwrap().as_ref().cloned() };
            let __right = { other.t.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct Refs {
    pub p: Arc<GoCell<Option<Ptrs>>>,
    pub g: Arc<GoCell<Option<PtrGrid>>>,
}

impl Refs {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.p.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.g.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            p: __go_clone_0_0,
            g: __go_clone_1_0,
        }
    }
}


impl Default for Refs {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Arc::new(GoCell::new(None::<i64>))))))))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<i64>)))))))))));
        Self {
            p: __go_default_0_0,
            g: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Refs {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.p.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.g.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Refs {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.p.lock().unwrap().as_ref().cloned() }; let __right = { other.p.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.g.lock().unwrap().as_ref().cloned() }; let __right = { other.g.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Refs {}

impl PartialOrd for Refs {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Refs {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.p.lock().unwrap().as_ref().cloned() };
            let __right = { other.p.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.g.lock().unwrap().as_ref().cloned() };
            let __right = { other.g.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct K {
    pub r: Arc<GoCell<Option<Pair>>>,
}

impl K {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r: __go_clone_0_0,
        }
    }
}


impl Default for K {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default()))))))));
        Self {
            r: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for K {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for K {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r.lock().unwrap().as_ref().cloned() }; let __right = { other.r.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for K {}

impl PartialOrd for K {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for K {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.r.lock().unwrap().as_ref().cloned() };
            let __right = { other.r.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct Cell {
    pub at: Arc<GoCell<Option<Vec3>>>,
    pub name: Arc<GoCell<Option<String>>>,
}

impl Cell {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.at.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            at: __go_clone_0_0,
            name: __go_clone_1_0,
        }
    }
}


impl Default for Cell {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0))))))));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            at: __go_default_0_0,
            name: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.at.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Cell {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.at.lock().unwrap().as_ref().cloned() }; let __right = { other.at.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.name.lock().unwrap().as_ref().cloned() }; let __right = { other.name.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for Cell {}

impl PartialOrd for Cell {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for Cell {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.at.lock().unwrap().as_ref().cloned() };
            let __right = { other.at.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.name.lock().unwrap().as_ref().cloned() };
            let __right = { other.name.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub r: Arc<GoCell<Option<Pair>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r.lock().unwrap().as_ref().cloned() }; let __right = { other.r.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct1 {}

impl PartialOrd for AnonymousStruct1 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct1 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.r.lock().unwrap().as_ref().cloned() };
            let __right = { other.r.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default()))))))));
        Self {
            r: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


fn main() {
    go_install_panic_exit();
    let mut p = Arc::new(GoCell::new(Some(BTreeMap::<K, Arc<GoCell<Option<String>>>>::from([]))));
    { let __map_key = K { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(1))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(2))), ..Default::default() }]))))))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some("pair".to_string()))); (*p.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {}", format!("{}", format_map(&p)), format!("{}", { let __tmp_x = K { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default())))))))) }; let __tmp_y = K { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default())))))))) }; __tmp_x == __tmp_y }));

    let mut anon = Arc::new(GoCell::new(Some(BTreeMap::<AnonymousStruct1, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __map_key = AnonymousStruct1 { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(3))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(4))), ..Default::default() }]))))))) }; let __map_value = Arc::new(GoCell::new(Some(7))); (*anon.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_holder = anon.clone(); let __key = AnonymousStruct1 { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(3))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(4))), ..Default::default() }]))))))) }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    println!("{} {}", format!("{}", ({ let __len = (*anon.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = anon.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&AnonymousStruct1 { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(3))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(4))), ..Default::default() }]))))))) })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));

    let mut cells = Arc::new(GoCell::new(Some(BTreeMap::<Cell, Arc<GoCell<Option<bool>>>>::from([]))));
    { let __map_key = Cell { at: Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))))))), name: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(true))); (*cells.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = Cell { at: Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))))))), name: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(true))); (*cells.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = Cell { at: Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some([0i64, 2i64, 3i64]))))))), name: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(false))); (*cells.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_handle = cells.clone(); let __delete_key = &Cell { at: Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))))))), name: Arc::new(GoCell::new(Some("b".to_string()))), ..Default::default() }; let mut __map_guard = __map_handle.lock().unwrap(); if let Some(__map) = __map_guard.as_mut() { __map.remove(__delete_key); } };
    println!("{} {} {}", format!("{}", ({ let __len = (*cells.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = cells.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Cell { at: Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))))))), name: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| false) }), format!("{}", { let __tmp_x = Cell { at: Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))))))), name: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }; let __tmp_y = Cell { at: Arc::new(GoCell::new(Some(Vec3(Arc::new(GoCell::new(Some([1i64, 2i64, 3i64]))))))), name: Arc::new(GoCell::new(Some("a".to_string()))), ..Default::default() }; __tmp_x == __tmp_y }));

    type G = AnonymousStruct2;
    let mut grids = Arc::new(GoCell::new(Some(BTreeMap::<G, Arc<GoCell<Option<i64>>>>::from([(G { pair: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(1))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(2))), ..Default::default() }]))))))), ..Default::default() }, Arc::new(GoCell::new(Some(1i64))))]))));
    println!("{} {}", format!("{}", { let __map = { let __map_holder = grids.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&G { pair: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(1))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(2))), ..Default::default() }]))))))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", ({ let __len = (*grids.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));

    let mut k = Arc::new(GoCell::new(Some(K { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(5))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(6))), ..Default::default() }]))))))), ..Default::default() })));
    let mut same = { let __owned = k.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
    println!("{} {}", format!("{}", { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = ({ let __v = (*same.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = K { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some(5))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(7))), ..Default::default() }]))))))), ..Default::default() }; __tmp_x == __tmp_y }));

    let mut shapes = Arc::new(GoCell::new(Some(BTreeMap::<Shapes, Arc<GoCell<Option<String>>>>::from([(Shapes { t: Arc::new(GoCell::new(Some(Twin(Arc::new(GoCell::new(Some([1i64]))))))), ..Default::default() }, Arc::new(GoCell::new(Some("one".to_string())))), (Shapes { t: Arc::new(GoCell::new(Some(Twin(Arc::new(GoCell::new(Some([2i64]))))))), ..Default::default() }, Arc::new(GoCell::new(Some("two".to_string()))))]))));
    { let __map_key = Shapes { r: Arc::new(GoCell::new(Some(KeyPair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default())))))))), t: Arc::new(GoCell::new(Some(Twin(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))))) }; let __map_value = Arc::new(GoCell::new(Some("zero".to_string()))); (*shapes.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {} {}", format!("{}", ({ let __len = (*shapes.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = shapes.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Shapes { t: Arc::new(GoCell::new(Some(Twin(Arc::new(GoCell::new(Some([2i64]))))))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }), format!("{}", { let __map = { let __map_holder = shapes.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Shapes { r: Arc::new(GoCell::new(Some(KeyPair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default())))))))), t: Arc::new(GoCell::new(Some(Twin(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))))) })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| String::new()) }));

    let (mut x, mut y) = (Arc::new(GoCell::new(Some(7i64))), Arc::new(GoCell::new(Some(7i64))));
    let mut refs = Arc::new(GoCell::new(Some(BTreeMap::<Refs, Arc<GoCell<Option<i64>>>>::from([]))));
    { let __map_key = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some([x.clone()]))))))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(1))); (*refs.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some([y.clone()]))))))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(2))); (*refs.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_holder = refs.clone(); let __key = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some([x.clone()]))))))), ..Default::default() }; let __rhs = 10; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    { let __map_key = Refs { g: Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some([[x.clone()], [y.clone()]]))))))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(3))); (*refs.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = Refs { g: Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some([[y.clone()], [x.clone()]]))))))), ..Default::default() }; let __map_value = Arc::new(GoCell::new(Some(4))); (*refs.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    { let __map_key = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Arc::new(GoCell::new(None::<i64>)))))))))), g: Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<i64>))))))))))) }; let __map_value = Arc::new(GoCell::new(Some(5))); (*refs.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    println!("{} {} {} {} {}", format!("{}", ({ let __len = (*refs.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", { let __map = { let __map_holder = refs.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some([x.clone()]))))))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = refs.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some([y.clone()]))))))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = refs.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Refs { g: Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some([[x.clone()], [y.clone()]]))))))), ..Default::default() })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = refs.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Arc::new(GoCell::new(None::<i64>)))))))))), g: Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<i64>))))))))))) })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
    let mut nilPtrs: Arc<GoCell<Option<Ptrs>>> = Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Arc::new(GoCell::new(None::<i64>))))))))));
    println!("{} {} {}", format!("{}", { let __v = (*nilPtrs.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __tmp_x = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Arc::new(GoCell::new(None::<i64>)))))))))), g: Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<i64>))))))))))) }; let __tmp_y = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Arc::new(GoCell::new(None::<i64>)))))))))), g: Arc::new(GoCell::new(Some(PtrGrid(Arc::new(GoCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 1, _>(|_| Arc::new(GoCell::new(None::<i64>))))))))))) }; __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some([x.clone()]))))))), ..Default::default() }; let __tmp_y = Refs { p: Arc::new(GoCell::new(Some(Ptrs(Arc::new(GoCell::new(Some([y.clone()]))))))), ..Default::default() }; __tmp_x == __tmp_y }));

    let mut mu = GoMutex::new();
    let mut wg = WaitGroup::new();
    let mut counts = Arc::new(GoCell::new(Some(BTreeMap::<K, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 4; __tmp_x < __tmp_y } {
        wg.add(1);
        let counts_thread = counts.clone(); let mu_thread = mu.clone(); let wg_thread = wg.clone(); let __go_arg_0 = Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let mut __closure = move |i: Arc<GoCell<Option<i64>>>| {
            let __go_previous_panic_hook = go_silence_panic_hook();
let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
let wg_defer_captured = wg_thread.clone(); __defer_stack.push(Box::new(move || {
        wg_defer_captured.done();
    }));;
            let __mutex_guard_source_2218 = mu_thread.clone(); let __mutex_guard_2218 = __mutex_guard_source_2218.guard();;
            { let __map_holder = counts_thread.clone(); let __key = K { r: Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some([Point { x: Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 2; __tmp_x % __tmp_y }))), ..Default::default() }, Point { x: Arc::new(GoCell::new(Some(9))), ..Default::default() }]))))))), ..Default::default() }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); };
            std::mem::drop(__mutex_guard_2218);;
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

        };
        __closure(__go_arg_0);
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    wg.wait();
    println!("{}", format!("{}", format_map(&counts)));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct2 {
    pub pair: Arc<GoCell<Option<Pair>>>,
}
impl PartialEq for AnonymousStruct2 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.pair.lock().unwrap().as_ref().cloned() }; let __right = { other.pair.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for AnonymousStruct2 {}

impl PartialOrd for AnonymousStruct2 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for AnonymousStruct2 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.pair.lock().unwrap().as_ref().cloned() };
            let __right = { other.pair.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.pair.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            pair: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct2 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Pair(Arc::new(GoCell::new(Some(std::array::from_fn(|_| Default::default()))))))));
        Self {
            pair: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.pair.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
