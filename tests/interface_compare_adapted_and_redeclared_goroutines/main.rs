#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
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

/// Inner and Outer have the same method: Outer lists Inner's M again.
pub trait Inner: std::fmt::Display + Any {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool;
    fn m(&self) -> i64;
}

impl Clone for Box<dyn Inner + Send + Sync> {
    fn clone(&self) -> Self {
        Inner::__go_clone_box_inner(self.as_ref())
    }
}

pub trait Outer: Inner + std::fmt::Display + Any {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer + Send + Sync>;
    fn __go_eq_outer(&self, other: &(dyn Outer + Send + Sync)) -> bool;
}

impl Clone for Box<dyn Outer + Send + Sync> {
    fn clone(&self) -> Self {
        Outer::__go_clone_box_outer(self.as_ref())
    }
}

impl Inner for Box<dyn Outer + Send + Sync> {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Inner + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool {
        Inner::__go_eq_inner(&(**self), other)
    }
    fn m(&self) -> i64 {
        (**self).m()
    }
}

/// Wide has M without embedding either, so it is adapted to both.
pub trait Wide: std::fmt::Display + Any {
    fn __go_clone_box_wide(&self) -> Box<dyn Wide + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_wide(&self, other: &(dyn Wide + Send + Sync)) -> bool;
    fn m(&self) -> i64;
    fn n(&self) -> i64;
}

impl Clone for Box<dyn Wide + Send + Sync> {
    fn clone(&self) -> Self {
        Wide::__go_clone_box_wide(self.as_ref())
    }
}

#[derive(Clone)]
pub struct WideAsInner(pub Box<dyn Wide + Send + Sync>);

impl std::fmt::Display for WideAsInner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Inner for WideAsInner {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Inner + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Wide + Send + Sync>>()) {
            return (*self.0).__go_eq_wide(__other.as_ref());
        }
        if Inner::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Inner from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_inner(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn m(&self) -> i64 {
        (*self.0).m()
    }
}

#[derive(Clone)]
pub struct WideAsOuter(pub Box<dyn Wide + Send + Sync>);

impl std::fmt::Display for WideAsOuter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Outer for WideAsOuter {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Outer + Send + Sync>
    }
    fn __go_eq_outer(&self, other: &(dyn Outer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Wide + Send + Sync>>()) {
            return (*self.0).__go_eq_wide(__other.as_ref());
        }
        if Inner::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Outer from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_outer(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
}

impl Inner for WideAsOuter {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Inner + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Wide + Send + Sync>>()) {
            return (*self.0).__go_eq_wide(__other.as_ref());
        }
        if Inner::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Inner from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_inner(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn m(&self) -> i64 {
        (*self.0).m()
    }
}

#[derive(Debug, Clone)]
pub struct v {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl v {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for v {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for v {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for v {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


/// Joined embeds two interfaces, and Both has their methods without
/// embedding them.
pub trait A: std::fmt::Display + Any {
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool;
    fn fa(&self) -> i64;
}

impl Clone for Box<dyn A + Send + Sync> {
    fn clone(&self) -> Self {
        A::__go_clone_box_a(self.as_ref())
    }
}

pub trait B: std::fmt::Display + Any {
    fn __go_clone_box_b(&self) -> Box<dyn B + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_b(&self, other: &(dyn B + Send + Sync)) -> bool;
    fn fb(&self) -> i64;
}

impl Clone for Box<dyn B + Send + Sync> {
    fn clone(&self) -> Self {
        B::__go_clone_box_b(self.as_ref())
    }
}

pub trait Joined: A + B + std::fmt::Display + Any {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined + Send + Sync>;
    fn __go_eq_joined(&self, other: &(dyn Joined + Send + Sync)) -> bool;
}

impl Clone for Box<dyn Joined + Send + Sync> {
    fn clone(&self) -> Self {
        Joined::__go_clone_box_joined(self.as_ref())
    }
}

impl A for Box<dyn Joined + Send + Sync> {
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        A::__go_as_any(&**self)
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        A::__go_eq_a(&(**self), other)
    }
    fn fa(&self) -> i64 {
        (**self).fa()
    }
}

impl B for Box<dyn Joined + Send + Sync> {
    fn __go_clone_box_b(&self) -> Box<dyn B + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn B + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        A::__go_as_any(&**self)
    }
    fn __go_eq_b(&self, other: &(dyn B + Send + Sync)) -> bool {
        B::__go_eq_b(&(**self), other)
    }
    fn fb(&self) -> i64 {
        (**self).fb()
    }
}

pub trait Both: std::fmt::Display + Any {
    fn __go_clone_box_both(&self) -> Box<dyn Both + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_both(&self, other: &(dyn Both + Send + Sync)) -> bool;
    fn fa(&self) -> i64;
    fn fb(&self) -> i64;
    fn w(&self) -> i64;
}

impl Clone for Box<dyn Both + Send + Sync> {
    fn clone(&self) -> Self {
        Both::__go_clone_box_both(self.as_ref())
    }
}

#[derive(Clone)]
pub struct BothAsA(pub Box<dyn Both + Send + Sync>);

impl std::fmt::Display for BothAsA {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl A for BothAsA {
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both + Send + Sync>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if A::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to A from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_a(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fa(&self) -> i64 {
        (*self.0).fa()
    }
}

#[derive(Clone)]
pub struct BothAsB(pub Box<dyn Both + Send + Sync>);

impl std::fmt::Display for BothAsB {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl B for BothAsB {
    fn __go_clone_box_b(&self) -> Box<dyn B + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn B + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_b(&self, other: &(dyn B + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both + Send + Sync>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if B::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to B from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_b(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fb(&self) -> i64 {
        (*self.0).fb()
    }
}

#[derive(Clone)]
pub struct BothAsJoined(pub Box<dyn Both + Send + Sync>);

impl std::fmt::Display for BothAsJoined {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Joined for BothAsJoined {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Joined + Send + Sync>
    }
    fn __go_eq_joined(&self, other: &(dyn Joined + Send + Sync)) -> bool {
        if let Some(__other) = A::__go_adapted(other).and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both + Send + Sync>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if A::__go_as_any(self).type_id() != A::__go_as_any(other).type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Joined from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_joined(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
}

impl A for BothAsJoined {
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both + Send + Sync>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if A::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to A from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_a(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fa(&self) -> i64 {
        (*self.0).fa()
    }
}

impl B for BothAsJoined {
    fn __go_clone_box_b(&self) -> Box<dyn B + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn B + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_b(&self, other: &(dyn B + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both + Send + Sync>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if B::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to B from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_b(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fb(&self) -> i64 {
        (*self.0).fb()
    }
}

#[derive(Debug, Clone)]
pub struct j {
    pub n: Arc<GoCell<Option<i64>>>,
}

impl j {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for j {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for j {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for j {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone, Default)]
pub struct holder {
    pub o: Arc<GoCell<Option<Box<dyn Outer + Send + Sync>>>>,
}

impl holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.o.clone();
        Self {
            o: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.o.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for holder {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.o.lock().unwrap().clone() }; let __right = { other.o.lock().unwrap().clone() }; match (__left.as_ref(), __right.as_ref()) { (Some(__left), Some(__right)) => __left.as_ref().__go_eq_outer(__right.as_ref()), (None, None) => true, _ => false } }
        )
    }
}


/// u holds a slice, so comparing two of its values panics.
#[derive(Debug, Clone, Default)]
pub struct u {
    pub s: Arc<GoCell<Option<Vec<i64>>>>,
}

impl u {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.s.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            s: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for u {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.s));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl v {
    pub fn m(&self) -> i64 {
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn n(&self) -> i64 {
        return { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 2; __tmp_x * __tmp_y };
    }
}

impl Inner for v {
    fn m(&self) -> i64 {
        v::m(self)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Inner + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<v>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct vPtr(pub Arc<GoCell<Option<v>>>);

impl std::fmt::Display for vPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Inner for vPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const v = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::m(__recv)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Inner + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<vPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Outer for v {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Outer + Send + Sync>
    }
    fn __go_eq_outer(&self, other: &(dyn Outer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<v>() {
            self == __other
        } else {
            false
        }
    }
}

impl Outer for vPtr {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Outer + Send + Sync>
    }
    fn __go_eq_outer(&self, other: &(dyn Outer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<vPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Wide for v {
    fn m(&self) -> i64 {
        v::m(self)
    }
    fn n(&self) -> i64 {
        v::n(self)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wide + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wide(&self, other: &(dyn Wide + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<v>() {
            self == __other
        } else {
            false
        }
    }
}

impl Wide for vPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const v = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::m(__recv)
    }
    fn n(&self) -> i64 {
        let __recv_ptr: *const v = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::n(__recv)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wide + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_wide(&self, other: &(dyn Wide + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<vPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl j {
    pub fn fa(&self) -> i64 {
        return (*self.n.lock().unwrap().as_ref().unwrap());
    }

    pub fn fb(&self) -> i64 {
        return { let __tmp_x = (*self.n.lock().unwrap().as_ref().unwrap()); let __tmp_y = 1; __tmp_x + __tmp_y };
    }

    pub fn w(&self) -> i64 {
        0
    }
}

impl A for j {
    fn fa(&self) -> i64 {
        j::fa(self)
    }
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new(self.clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct jPtr(pub Arc<GoCell<Option<j>>>);

impl std::fmt::Display for jPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl A for jPtr {
    fn fa(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fa(__recv)
    }
    fn __go_clone_box_a(&self) -> Box<dyn A + Send + Sync> {
        Box::new(self.clone()) as Box<dyn A + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_a(&self, other: &(dyn A + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<jPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl B for j {
    fn fb(&self) -> i64 {
        j::fb(self)
    }
    fn __go_clone_box_b(&self) -> Box<dyn B + Send + Sync> {
        Box::new(self.clone()) as Box<dyn B + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_b(&self, other: &(dyn B + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

impl B for jPtr {
    fn fb(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fb(__recv)
    }
    fn __go_clone_box_b(&self) -> Box<dyn B + Send + Sync> {
        Box::new(self.clone()) as Box<dyn B + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_b(&self, other: &(dyn B + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<jPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Both for j {
    fn fa(&self) -> i64 {
        j::fa(self)
    }
    fn fb(&self) -> i64 {
        j::fb(self)
    }
    fn w(&self) -> i64 {
        j::w(self)
    }
    fn __go_clone_box_both(&self) -> Box<dyn Both + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Both + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_both(&self, other: &(dyn Both + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

impl Both for jPtr {
    fn fa(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fa(__recv)
    }
    fn fb(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fb(__recv)
    }
    fn w(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::w(__recv)
    }
    fn __go_clone_box_both(&self) -> Box<dyn Both + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Both + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_both(&self, other: &(dyn Both + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<jPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Joined for j {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Joined + Send + Sync>
    }
    fn __go_eq_joined(&self, other: &(dyn Joined + Send + Sync)) -> bool {
        if let Some(__other) = A::__go_as_any(other).downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

impl Joined for jPtr {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Joined + Send + Sync>
    }
    fn __go_eq_joined(&self, other: &(dyn Joined + Send + Sync)) -> bool {
        if let Some(__other) = A::__go_as_any(other).downcast_ref::<jPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl u {
    pub fn m(&self) -> i64 {
        ({ let __len = ({ let __len_target = { let __field = self.s.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len }) as i64
    }

    pub fn n(&self) -> i64 {
        0
    }
}

impl Inner for u {
    fn m(&self) -> i64 {
        u::m(self)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Inner + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u>() {
            panic!("interface comparison with uncomparable dynamic type")
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct uPtr(pub Arc<GoCell<Option<u>>>);

impl std::fmt::Display for uPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Inner for uPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const u = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const u };
        let __recv = unsafe { &*__recv_ptr };
        u::m(__recv)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Inner + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_inner(&self, other: &(dyn Inner + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<uPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Outer for u {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Outer + Send + Sync>
    }
    fn __go_eq_outer(&self, other: &(dyn Outer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u>() {
            panic!("interface comparison with uncomparable dynamic type")
        } else {
            false
        }
    }
}

impl Outer for uPtr {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Outer + Send + Sync>
    }
    fn __go_eq_outer(&self, other: &(dyn Outer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<uPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Wide for u {
    fn m(&self) -> i64 {
        u::m(self)
    }
    fn n(&self) -> i64 {
        u::n(self)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wide + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wide(&self, other: &(dyn Wide + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u>() {
            panic!("interface comparison with uncomparable dynamic type")
        } else {
            false
        }
    }
}

impl Wide for uPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const u = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const u };
        let __recv = unsafe { &*__recv_ptr };
        u::m(__recv)
    }
    fn n(&self) -> i64 {
        let __recv_ptr: *const u = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const u };
        let __recv = unsafe { &*__recv_ptr };
        u::n(__recv)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Wide + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_wide(&self, other: &(dyn Wide + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<uPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn compare_uncomparable(w: Arc<GoCell<Option<Box<dyn Wide + Send + Sync>>>>) -> (bool, bool) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut eq: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    let mut panicked: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut panicked_defer_captured = panicked.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut panicked_defer_captured = panicked_defer_captured.clone();
        { let new_val = !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }; *panicked_defer_captured.lock().unwrap() = Some(new_val); };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut a: Arc<GoCell<Option<Box<dyn Inner + Send + Sync>>>> = { let __inner: Option<Box<dyn Inner + Send + Sync>> = (*w.lock().unwrap()).clone().map(|__v| -> Box<dyn Inner + Send + Sync> { Box::new(WideAsInner(__v)) as Box<dyn Inner + Send + Sync> }); Arc::new(GoCell::new(__inner)) };
        let mut b: Arc<GoCell<Option<Box<dyn Inner + Send + Sync>>>> = { let __inner: Option<Box<dyn Inner + Send + Sync>> = (*w.lock().unwrap()).clone().map(|__v| -> Box<dyn Inner + Send + Sync> { Box::new(WideAsInner(__v)) as Box<dyn Inner + Send + Sync> }); Arc::new(GoCell::new(__inner)) };
        {
        { let new_val = { let __left_value = { let __holder = a.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn Inner + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = b.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn Inner + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }; *eq.lock().unwrap() = Some(new_val); };;
        { let new_val = false; *panicked.lock().unwrap() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*eq.lock().unwrap().as_ref().unwrap()), (*panicked.lock().unwrap().as_ref().unwrap()));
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
            ((*eq.lock().unwrap().as_ref().unwrap()), (*panicked.lock().unwrap().as_ref().unwrap()))
        }
    }
}

fn main() {
    go_install_panic_exit();
    let mut done = GoChannel::<bool>::new();
    let done_thread = done.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        { let __send_chan = &done_thread; let __send_value = true; __send_chan.send(__send_value); };;
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
    done.recv().unwrap_or_default();
    let mut w: Arc<GoCell<Option<Box<dyn Wide + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(v { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Wide + Send + Sync>)));
    let mut o: Arc<GoCell<Option<Box<dyn Outer + Send + Sync>>>> = { let __inner: Option<Box<dyn Outer + Send + Sync>> = (*w.lock().unwrap()).clone().map(|__v| -> Box<dyn Outer + Send + Sync> { Box::new(WideAsOuter(__v)) as Box<dyn Outer + Send + Sync> }); Arc::new(GoCell::new(__inner)) };
    let mut i: Arc<GoCell<Option<Box<dyn Inner + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(v { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Inner + Send + Sync>)));
    let mut o2: Arc<GoCell<Option<Box<dyn Outer + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(v { n: Arc::new(GoCell::new(Some(2))), ..Default::default() }) as Box<dyn Outer + Send + Sync>)));
    { let __go_print_arg_1 = { let __recv = (*o.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.m(); __result }; let __go_print_arg_2 = { let __recv = (*o2.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.m(); __result }; let __go_print_value = println!("{} {} {} {} {} {}", format!("{}", { let __narrow_holder = o.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = o.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = o2.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = o2.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; !__eq }), format!("{}", __go_print_arg_1), format!("{}", __go_print_arg_2)); __go_print_value };

    let mut both: Arc<GoCell<Option<Box<dyn Both + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(j { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Both + Send + Sync>)));
    let mut jw: Arc<GoCell<Option<Box<dyn Joined + Send + Sync>>>> = { let __inner: Option<Box<dyn Joined + Send + Sync>> = (*both.lock().unwrap()).clone().map(|__v| -> Box<dyn Joined + Send + Sync> { Box::new(BothAsJoined(__v)) as Box<dyn Joined + Send + Sync> }); Arc::new(GoCell::new(__inner)) };
    let mut jv: Arc<GoCell<Option<Box<dyn Joined + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(j { n: Arc::new(GoCell::new(Some(1))), ..Default::default() }) as Box<dyn Joined + Send + Sync>)));
    let mut jx: Arc<GoCell<Option<Box<dyn Joined + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(j { n: Arc::new(GoCell::new(Some(2))), ..Default::default() }) as Box<dyn Joined + Send + Sync>)));
    println!("{} {} {} {} {}", format!("{}", { let __left_value = { let __holder = jw.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn Joined + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = jv.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn Joined + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_joined(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = jv.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn Joined + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = jw.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn Joined + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_joined(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = jw.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn Joined + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = jx.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn Joined + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_joined(__right), _ => false }; __eq }), format!("{}", { let __recv = (*jw.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.fa(); __result }), format!("{}", { let __recv = (*jw.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.fb(); __result }));

    let mut p = o.clone();
    let mut q = i.clone();
    println!("{} {} {} {}", format!("{}", { let __narrow_holder = p.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = p.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = p.clone(); let __wide_holder = q.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = q.clone(); let __narrow_holder = o2.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; !__eq }));
    { let __iface_handle = o2.clone(); let __iface_value = { let __iface_guard = __iface_handle.lock().unwrap(); (*__iface_guard).clone() }; *o.lock().unwrap() = __iface_value; };
    println!("{} {}", format!("{}", { let __narrow_holder = p.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = p.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn Outer + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = o2.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn Outer + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_outer(__right), _ => false }; __eq }));
    let mut h = Arc::new(GoCell::new(Some(holder { o: Arc::new(GoCell::new(Some(Box::new(v { n: Arc::new(GoCell::new(Some(2))), ..Default::default() }) as Box<dyn Outer + Send + Sync>))), ..Default::default() })));
    let mut r = { let __field_address = (*h.lock().unwrap().as_ref().unwrap()).o.clone(); __field_address };
    println!("{} {} {}", format!("{}", { let __left_value = { let __holder = r.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn Outer + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = o2.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn Outer + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_outer(__right), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = r.clone(); let __narrow_guard = __narrow_holder.lock().unwrap(); let __narrow_opt: Option<&(dyn Outer + Send + Sync)> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.lock().unwrap(); let __wide_opt: Option<&(dyn Inner + Send + Sync)> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = r.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __left_opt: Option<&(dyn Outer + Send + Sync)> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = p.clone(); let __value = (*__holder.lock().unwrap()).clone(); __value }; let __right_opt: Option<&(dyn Outer + Send + Sync)> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_outer(__right), _ => false }; !__eq }));

    let (mut __go_mv_1_0, mut __go_mv_1_1) = compare_uncomparable(Arc::new(GoCell::new(Some(Box::new(u { s: Default::default() }) as Box<dyn Wide + Send + Sync>))));
    println!("{} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1));
}