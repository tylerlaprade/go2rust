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
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

fn go_any_try_clone(value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
}

#[allow(dead_code)]
fn go_any_handle_copy(handle: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    let __copy = match handle.lock().unwrap().as_ref() {
        None => None,
        Some(value) => match go_any_try_clone(&**value) {
            Some(copy) => Some(copy),
            None => return handle.clone(),
        },
    };
    Arc::new(GoCell::new(__copy))
}

/// Stores Go's copy of source's value in target's cell. A source that no
/// one else holds gives up its value; a value whose type has no copy comes
/// back for the caller to share instead.
#[allow(dead_code)]
fn go_any_store(target: &Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, source: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Option<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>> {
    if Arc::ptr_eq(target, &source) {
        return None;
    }
    let __value = if Arc::strong_count(&source) == 1 {
        source.lock().unwrap().take()
    } else {
        let __copy = match source.lock().unwrap().as_ref() {
            None => None,
            Some(value) => match go_any_try_clone(&**value) {
                Some(copy) => Some(copy),
                None => return Some(source.clone()),
            },
        };
        __copy
    };
    *target.lock().unwrap() = __value;
    None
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

struct GoAtomicPointer<T: Send + Sync + 'static> {
    value: Arc<GoCell<Option<GoPtr<T>>>>,
}

impl<T: Send + Sync + 'static> GoAtomicPointer<T> {
    fn load(&self) -> GoPtr<T> {
        self.value.lock().unwrap().as_ref().cloned().unwrap_or_else(|| GoPtr::nil())
    }

    fn store(&self, value: GoPtr<T>) {
        *self.value.lock().unwrap() = if value.is_nil() { None } else { Some(value) };
    }

    fn swap(&self, value: GoPtr<T>) -> GoPtr<T> {
        let mut current = self.value.lock().unwrap();
        let old = current.as_ref().cloned().unwrap_or_else(|| GoPtr::nil());
        *current = if value.is_nil() { None } else { Some(value) };
        old
    }

    fn compare_and_swap(&self, old: GoPtr<T>, new: GoPtr<T>) -> bool {
        let mut current = self.value.lock().unwrap();
        let matched = match current.as_ref() {
            Some(value) if old.is_nil() => value.is_nil(),
            Some(value) => GoPtr::ptr_eq(value, &old),
            None => old.is_nil(),
        };
        if matched {
            *current = if new.is_nil() { None } else { Some(new) };
        }
        matched
    }
}

impl<T: Send + Sync + 'static> Clone for GoAtomicPointer<T> {
    fn clone(&self) -> Self {
        Self { value: self.value.clone() }
    }
}

impl<T: Send + Sync + 'static> Default for GoAtomicPointer<T> {
    fn default() -> Self {
        Self { value: Arc::new(GoCell::new(None)) }
    }
}

impl<T: Send + Sync + 'static> std::fmt::Debug for GoAtomicPointer<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "GoAtomicPointer")
    }
}

impl<T: Send + Sync + 'static> std::fmt::Display for GoAtomicPointer<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "GoAtomicPointer")
    }
}

pub trait GoAtomicUpdate<T> {
    fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R;
}

impl<T> GoAtomicUpdate<T> for Arc<GoCell<Option<T>>> {
    fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.lock().unwrap();
        f(guard.as_mut().expect("nil pointer dereference"))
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

#[derive(Clone)]
pub struct GoSliceElemPtr<T> {
    slice: Arc<GoCell<Option<Vec<T>>>>,
    index: usize,
    /// The element's identity when the pointer was made with the slice
    /// free to borrow; otherwise identity reads it from the slice.
    id: Option<(usize, usize)>,
}

pub struct GoSliceElemRef<T: Clone> {
    value: Option<T>,
}

pub struct GoSliceElemMutRef<T: Clone> {
    slice: Arc<GoCell<Option<Vec<T>>>>,
    index: usize,
    value: Option<T>,
    // Whether the element was written through the guard, which then
    // writes it back when it ends. A read leaves the element alone.
    dirty: bool,
}

/// Held for one step on a slice element: an element guard's write-back, or
/// a sync/atomic read-modify-write. Two slices can share a backing array
/// under two header locks, as a slice passed to a goroutine's function and
/// the caller's slice do, and with only the header's lock two such steps on
/// one element could overlap. It is taken after the header's lock, and
/// nothing else is locked or run while it is held.
fn go_elem_step_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|__poisoned| __poisoned.into_inner())
}

pub trait GoArrayElemBacking<T: Clone + Send + Sync + 'static, const N: usize>: Send + Sync {
    fn borrow_at(&self, index: usize) -> Option<T>;
    fn assign_at(&self, index: usize, value: Option<T>);
    /// Changes the element in place under the lock of the array that holds
    /// it, so a write to one element of a row leaves the row's others as
    /// they are now.
    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T));
    fn identity_at(&self, index: usize) -> (*const (), usize);
}

#[derive(Clone)]
pub struct GoDirectArrayElemBacking<T: Clone + Send + Sync + 'static, const N: usize> {
    array: Arc<GoCell<Option<[T; N]>>>,
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemBacking<T, N> for GoDirectArrayElemBacking<T, N> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let guard = self.array.lock().unwrap();
        guard.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            if let Some(values) = self.array.lock().unwrap().as_mut() {
                values[index] = value;
            }
        }
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        if let Some(values) = self.array.lock().unwrap().as_mut() {
            f(&mut values[index]);
        }
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (Arc::as_ptr(&self.array) as *const (), index)
    }
}

#[derive(Clone)]
pub struct GoNestedArrayElemBacking<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> {
    outer: Arc<GoCell<Option<[[T; N]; OUT]>>>,
    outer_index: usize,
}

impl<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> GoArrayElemBacking<T, N> for GoNestedArrayElemBacking<T, N, OUT> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let guard = self.outer.lock().unwrap();
        guard.as_ref().and_then(|values| values.get(self.outer_index)).and_then(|inner| inner.get(index)).cloned()
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            if let Some(values) = self.outer.lock().unwrap().as_mut() {
                values[self.outer_index][index] = value;
            }
        }
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        if let Some(values) = self.outer.lock().unwrap().as_mut() {
            f(&mut values[self.outer_index][index]);
        }
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (Arc::as_ptr(&self.outer) as *const (), self.outer_index.wrapping_mul(N).wrapping_add(index))
    }
}

#[derive(Clone)]
pub struct GoArrayElemFromElemBacking<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> {
    parent: GoArrayElemPtr<[T; N], OUT>,
}

impl<T: Clone + Send + Sync + 'static, const N: usize, const OUT: usize> GoArrayElemBacking<T, N> for GoArrayElemFromElemBacking<T, N, OUT> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let inner = self.parent.borrow();
        inner.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        // Only this element of the row is written: a copy of the whole row
        // written back would undo a write to another of its elements.
        let mut value = value;
        self.update_at(index, &mut |slot| {
            if let Some(value) = value.take() {
                *slot = value;
            }
        });
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        self.parent.backing.update_at(self.parent.index, &mut |row: &mut [T; N]| f(&mut row[index]));
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        let (base, outer_index) = self.parent.identity();
        (base, outer_index.wrapping_mul(N).wrapping_add(index))
    }
}

#[derive(Clone)]
pub struct GoArrayElemFromGoPtrBacking<T: Clone + Send + Sync + 'static, const N: usize> {
    parent: GoPtr<[T; N]>,
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemBacking<T, N> for GoArrayElemFromGoPtrBacking<T, N> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let inner = self.parent.borrow();
        inner.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            self.parent.with_mut(|values| {
                values[index] = value;
            });
        }
    }

    fn update_at(&self, index: usize, f: &mut dyn FnMut(&mut T)) {
        self.parent.atomic_update(|values| f(&mut values[index]));
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (self.parent.addr() as *const (), index)
    }
}

#[derive(Clone)]
pub struct GoArrayElemPtr<T: Clone + Send + Sync + 'static, const N: usize> {
    backing: Arc<dyn GoArrayElemBacking<T, N> + Send + Sync>,
    index: usize,
}

pub struct GoArrayElemRef<T: Clone> {
    value: Option<T>,
}

pub struct GoArrayElemMutRef<T: Clone + Send + Sync + 'static, const N: usize> {
    backing: Arc<dyn GoArrayElemBacking<T, N> + Send + Sync>,
    index: usize,
    value: Option<T>,
    // Whether the element was written through the guard, which then
    // writes it back when it ends. A read leaves the element alone.
    dirty: bool,
}

impl<T> GoSliceElemPtr<T> {
    pub fn new(slice: Arc<GoCell<Option<Vec<T>>>>, index: usize) -> Self {
        // &s[i] panics, as indexing does, when i is not below len(s). A
        // slice already borrowed for the expression is not checked.
        if let Ok(__guard) = slice.try_lock() {
            let __len = __guard.as_ref().map_or(0, |__values| __values.len());
            if index >= __len {
                drop(__guard);
                panic!("index out of bounds: the len is {} but the index is {}", __len, index);
            }
            // Hold the backing array the slice has now, not the variable.
            let __header = (*__guard).clone();
            drop(__guard);
            // The element's address, taken now: nothing else can lock
            // the copy, and == need not wait for it.
            let __id = __header.as_ref().map(|__slice| ((__slice.as_slice().as_ptr() as usize).wrapping_add(index.wrapping_mul(std::mem::size_of::<T>())), 0));
            return GoSliceElemPtr { slice: std::sync::Arc::new(GoCell::new(__header)), index, id: __id };
        }
        GoSliceElemPtr { slice, index, id: None }
    }

    /// The array and element the pointer names, for == between pointers.
    pub fn identity(&self) -> (usize, usize) {
        if let Some(__id) = self.id {
            return __id;
        }
        if let Ok(__guard) = self.slice.try_lock() {
            if let Some(__slice) = __guard.as_ref() {
                let __base = __slice.as_slice().as_ptr() as usize;
                return (__base.wrapping_add(self.index.wrapping_mul(std::mem::size_of::<T>())), 0);
            }
        }
        (Arc::as_ptr(&self.slice) as *const () as usize, self.index)
    }

    pub fn slice_handle(&self) -> Arc<GoCell<Option<Vec<T>>>> {
        self.slice.clone()
    }

    pub fn index(&self) -> usize {
        self.index
    }
}

impl<T: Clone> GoSliceElemPtr<T> {
    pub fn borrow(&self) -> GoSliceElemRef<T> {
        let guard = self.slice.lock().unwrap();
        GoSliceElemRef {
            value: guard.as_ref().and_then(|values| values.get(self.index).cloned()),
        }
    }

    pub fn borrow_mut(&self) -> GoSliceElemMutRef<T> {
        let guard = self.slice.lock().unwrap();
        GoSliceElemMutRef {
            slice: self.slice.clone(),
            index: self.index,
            value: guard.as_ref().and_then(|values| values.get(self.index).cloned()),
            dirty: false,
        }
    }

    /// The element as the guard of a cell, for code written against a
    /// Mutex-held value: *p and *p += v in a goroutine's function (#504).
    #[allow(dead_code)]
    pub fn lock(&self) -> Result<GoSliceElemMutRef<T>, std::convert::Infallible> {
        Ok(self.borrow_mut())
    }

    /// A sync/atomic read-modify-write of the element: f runs under the
    /// slice's lock and the element step lock, so two goroutines'
    /// operations on the element do not both start from its old value,
    /// even through two slices over one backing array. The locks are held
    /// for f only.
    #[allow(dead_code)]
    pub fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.slice.lock().unwrap();
        let _step = go_elem_step_lock();
        let values = guard.as_mut().expect("nil pointer dereference");
        f(values.get_mut(self.index).expect("nil pointer dereference"))
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemPtr<T, N> {
    pub fn new(array: Arc<GoCell<Option<[T; N]>>>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoDirectArrayElemBacking { array }),
            index,
        }
    }

    pub fn nested<const OUT: usize>(outer: Arc<GoCell<Option<[[T; N]; OUT]>>>, outer_index: usize, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoNestedArrayElemBacking { outer, outer_index }),
            index,
        }
    }

    pub fn from_array_elem<const OUT: usize>(parent: GoArrayElemPtr<[T; N], OUT>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoArrayElemFromElemBacking { parent }),
            index,
        }
    }

    pub fn from_go_ptr(parent: GoPtr<[T; N]>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Arc::new(GoArrayElemFromGoPtrBacking { parent }),
            index,
        }
    }

    pub fn borrow(&self) -> GoArrayElemRef<T> {
        GoArrayElemRef {
            value: self.backing.borrow_at(self.index),
        }
    }

    pub fn borrow_mut(&self) -> GoArrayElemMutRef<T, N> {
        GoArrayElemMutRef {
            backing: self.backing.clone(),
            index: self.index,
            value: self.backing.borrow_at(self.index),
            dirty: false,
        }
    }

    /// The element as the guard of a cell, for code written against a
    /// Mutex-held value: sync/atomic's Load and Store on &a[i].
    #[allow(dead_code)]
    pub fn lock(&self) -> Result<GoArrayElemMutRef<T, N>, std::convert::Infallible> {
        Ok(self.borrow_mut())
    }

    /// A sync/atomic read-modify-write of the element, under the lock of
    /// the array that holds it, as a slice element's is.
    #[allow(dead_code)]
    pub fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut result = None;
        let mut callback = Some(f);
        self.backing.update_at(self.index, &mut |value| {
            let f = callback.take().expect("array element atomic update called twice");
            result = Some(f(value));
        });
        result.expect("nil pointer dereference")
    }

    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut value = self.backing.borrow_at(self.index).expect("nil pointer dereference");
        let result = f(&mut value);
        self.backing.assign_at(self.index, Some(value));
        result
    }

    pub fn identity(&self) -> (*const (), usize) {
        self.backing.identity_at(self.index)
    }
}

impl<T: Clone> std::ops::Deref for GoSliceElemRef<T> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone> std::ops::Deref for GoSliceElemMutRef<T> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone> std::ops::DerefMut for GoSliceElemMutRef<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dirty = true;
        &mut self.value
    }
}

impl<T: Clone> Drop for GoSliceElemMutRef<T> {
    fn drop(&mut self) {
        if !self.dirty {
            return;
        }
        if let Some(value) = self.value.clone() {
            let mut slice = self.slice.lock().unwrap();
            let _step = go_elem_step_lock();
            if let Some(values) = slice.as_mut() {
                values[self.index] = value;
            }
        }
    }
}

impl<T: Clone> std::ops::Deref for GoArrayElemRef<T> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> std::ops::Deref for GoArrayElemMutRef<T, N> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> std::ops::DerefMut for GoArrayElemMutRef<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dirty = true;
        &mut self.value
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> Drop for GoArrayElemMutRef<T, N> {
    fn drop(&mut self) {
        if !self.dirty {
            return;
        }
        self.backing.assign_at(self.index, self.value.clone());
    }
}

pub trait GoArrayElemPtrDyn<T: Send + Sync + 'static>: Send + Sync {
    fn borrow_dyn(&self) -> Option<T>;
    fn assign_dyn(&self, value: Option<T>);
    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T));
    /// Changes the element in place under the lock of what holds it.
    fn update_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        self.with_mut_dyn(f)
    }
    fn identity_dyn(&self) -> (*const (), usize);
}

pub struct GoForeignArrayElemPtrDyn<T: Send + Sync + 'static> {
    borrow: Arc<dyn Fn() -> Option<T> + Send + Sync>,
    assign: Arc<dyn Fn(Option<T>) + Send + Sync>,
    with_mut: Arc<dyn Fn(&mut dyn FnMut(&mut T)) + Send + Sync>,
    identity: Arc<dyn Fn() -> (*const (), usize) + Send + Sync>,
}

impl<T: Send + Sync + 'static> GoArrayElemPtrDyn<T> for GoForeignArrayElemPtrDyn<T> {
    fn borrow_dyn(&self) -> Option<T> {
        (self.borrow)()
    }

    fn assign_dyn(&self, value: Option<T>) {
        (self.assign)(value)
    }

    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        (self.with_mut)(f)
    }

    fn identity_dyn(&self) -> (*const (), usize) {
        (self.identity)()
    }
}

impl<T: Clone + Send + Sync + 'static, const N: usize> GoArrayElemPtrDyn<T> for GoArrayElemPtr<T, N> {
    fn borrow_dyn(&self) -> Option<T> {
        (*self.borrow()).clone()
    }

    fn assign_dyn(&self, value: Option<T>) {
        *self.borrow_mut() = value;
    }

    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        self.with_mut(|value| f(value));
    }

    fn update_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        self.backing.update_at(self.index, f);
    }

    fn identity_dyn(&self) -> (*const (), usize) {
        self.identity()
    }
}

pub enum GoPtr<T: Send + Sync + 'static> {
    Nil,
    Raw(usize),
    Local(Arc<GoCell<Option<T>>>),
    SliceElem(GoSliceElemPtr<T>),
    ArrayElem(Arc<dyn GoArrayElemPtrDyn<T> + Send + Sync>),
}

impl<T: Send + Sync + 'static> Clone for GoPtr<T> {
    fn clone(&self) -> Self {
        match self {
            GoPtr::Nil => GoPtr::Nil,
            GoPtr::Raw(addr) => GoPtr::Raw(*addr),
            GoPtr::Local(value) => GoPtr::Local(value.clone()),
            GoPtr::SliceElem(value) => GoPtr::SliceElem(GoSliceElemPtr { slice: value.slice.clone(), index: value.index, id: value.id }),
            GoPtr::ArrayElem(value) => GoPtr::ArrayElem(value.clone()),
        }
    }
}

impl<T: Send + Sync + 'static> GoPtr<T> {
    pub fn nil() -> Self {
        GoPtr::Nil
    }

    pub fn raw(addr: usize) -> Self {
        if addr == 0 {
            GoPtr::Nil
        } else {
            GoPtr::Raw(addr)
        }
    }

    pub fn local(value: Arc<GoCell<Option<T>>>) -> Self {
        if value.lock().unwrap().is_none() {
            GoPtr::Nil
        } else {
            GoPtr::Local(value)
        }
    }

    pub fn slice_elem(value: GoSliceElemPtr<T>) -> Self {
        GoPtr::SliceElem(value)
    }

    pub fn slice_elem_opt(value: Option<GoSliceElemPtr<T>>) -> Self {
        match value {
            Some(value) => GoPtr::SliceElem(value),
            None => GoPtr::Nil,
        }
    }

    pub fn array_elem<const N: usize>(value: GoArrayElemPtr<T, N>) -> Self
    where
        T: Clone,
    {
        GoPtr::ArrayElem(Arc::new(value))
    }

    pub fn array_elem_opt<const N: usize>(value: Option<GoArrayElemPtr<T, N>>) -> Self
    where
        T: Clone,
    {
        match value {
            Some(value) => GoPtr::ArrayElem(Arc::new(value)),
            None => GoPtr::Nil,
        }
    }

    pub fn array_elem_foreign(
        borrow: Arc<dyn Fn() -> Option<T> + Send + Sync>,
        assign: Arc<dyn Fn(Option<T>) + Send + Sync>,
        with_mut: Arc<dyn Fn(&mut dyn FnMut(&mut T)) + Send + Sync>,
        identity: Arc<dyn Fn() -> (*const (), usize) + Send + Sync>,
    ) -> Self {
        GoPtr::ArrayElem(Arc::new(GoForeignArrayElemPtrDyn {
            borrow,
            assign,
            with_mut,
            identity,
        }))
    }

    pub fn is_nil(&self) -> bool {
        match self {
            GoPtr::Nil => true,
            GoPtr::Raw(addr) => *addr == 0,
            GoPtr::Local(value) => value.lock().unwrap().is_none(),
            GoPtr::SliceElem(value) => {
                let guard = value.slice.lock().unwrap();
                guard.as_ref().and_then(|values| values.get(value.index)).is_none()
            }
            GoPtr::ArrayElem(value) => value.identity_dyn().0.is_null(),
        }
    }

    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        match self {
            GoPtr::Nil => panic!("nil pointer dereference"),
            GoPtr::Raw(_) => panic!("raw unsafe pointer mutable borrow requires unsafe pointee support"),
            GoPtr::Local(slot) => {
                let mut guard = slot.lock().unwrap();
                f(guard.as_mut().unwrap())
            }
            GoPtr::SliceElem(slot) => {
                let mut guard = slot.slice.lock().unwrap();
                let values = guard.as_mut().expect("nil pointer dereference");
                f(values.get_mut(slot.index).expect("nil pointer dereference"))
            }
            GoPtr::ArrayElem(slot) => {
                let mut result = None;
                let mut callback = Some(f);
                slot.with_mut_dyn(&mut |value| {
                    let f = callback.take().expect("array element pointer mutable borrow called twice");
                    result = Some(f(value));
                });
                result.expect("nil pointer dereference")
            }
        }
    }

    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        match (left, right) {
            (GoPtr::Nil, GoPtr::Nil) => true,
            (GoPtr::Raw(_), _) | (_, GoPtr::Raw(_)) => left.addr() == right.addr(),
            (GoPtr::Local(left), GoPtr::Local(right)) => Arc::ptr_eq(left, right),
            (GoPtr::SliceElem(left), GoPtr::SliceElem(right)) => {
                left.identity() == right.identity()
            }
            (GoPtr::ArrayElem(left), GoPtr::ArrayElem(right)) => left.identity_dyn() == right.identity_dyn(),
            _ => false,
        }
    }

    pub fn addr(&self) -> usize {
        match self {
            GoPtr::Nil => 0,
            GoPtr::Raw(addr) => *addr,
            GoPtr::Local(value) => Arc::as_ptr(value) as usize,
            GoPtr::SliceElem(value) => {
                let (base, index) = value.identity();
                base.wrapping_add(index)
            }
            GoPtr::ArrayElem(value) => {
                let (base, index) = value.identity_dyn();
                (base as usize).wrapping_add(index)
            }
        }
    }
}

impl<T: Clone + Send + Sync + 'static> GoPtr<T> {
    /// The pointee, read the way the generated code reads a cell in a
    /// program with goroutines, ptr.lock().unwrap(), as borrow() is in one
    /// without: a []*T or map[K]*T element read through the cell path.
    pub fn lock(&self) -> Result<Option<T>, std::convert::Infallible> {
        Ok(self.borrow())
    }

    /// A sync/atomic read-modify-write of the pointee, under the lock of
    /// what holds it.
    #[allow(dead_code)]
    pub fn atomic_update<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        match self {
            GoPtr::SliceElem(slot) => slot.atomic_update(f),
            GoPtr::ArrayElem(slot) => {
                let mut result = None;
                let mut callback = Some(f);
                slot.update_dyn(&mut |value| {
                    let f = callback.take().expect("array element atomic update called twice");
                    result = Some(f(value));
                });
                result.expect("nil pointer dereference")
            }
            // with_mut holds the variable's lock while f runs.
            _ => self.with_mut(f),
        }
    }

    pub fn borrow(&self) -> Option<T> {
        match self {
            GoPtr::Nil => None,
            GoPtr::Raw(_) => panic!("raw unsafe pointer dereference requires unsafe pointee support"),
            GoPtr::Local(value) => (*value.lock().unwrap()).clone(),
            GoPtr::SliceElem(value) => (*value.borrow()).clone(),
            GoPtr::ArrayElem(value) => value.borrow_dyn(),
        }
    }

    pub fn assign(&self, value: Option<T>) {
        match self {
            GoPtr::Nil => panic!("nil pointer dereference"),
            GoPtr::Raw(_) => panic!("raw unsafe pointer assignment requires unsafe pointee support"),
            GoPtr::Local(slot) => *slot.lock().unwrap() = value,
            GoPtr::SliceElem(slot) => *slot.borrow_mut() = value,
            GoPtr::ArrayElem(slot) => slot.assign_dyn(value),
        }
    }
}

impl<T: Send + Sync + 'static> Default for GoPtr<T> {
    fn default() -> Self {
        GoPtr::Nil
    }
}

impl<T: Send + Sync + 'static> std::fmt::Debug for GoPtr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_nil() {
            write!(f, "<nil>")
        } else {
            write!(f, "<ptr>")
        }
    }
}

#[derive(Debug, Clone)]
pub struct atomic_Bool {
    __go_value: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Default for atomic_Bool {
    fn default() -> Self {
        Self { __go_value: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)) }
    }
}

impl std::fmt::Display for atomic_Bool {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<atomic_Bool>")
    }
}

fn __go_atomic_bool_arg<T: 'static>(arg: &T) -> bool {
    let any = arg as &dyn std::any::Any;
    if let Some(v) = any.downcast_ref::<bool>() {
        *v
    } else if let Some(v) = any.downcast_ref::<std::sync::Arc<GoCell<Option<bool>>>>() {
        v.lock().unwrap().as_ref().copied().unwrap_or_default()
    } else if let Some(v) = any.downcast_ref::<std::rc::Rc<std::cell::RefCell<Option<bool>>>>() {
        v.borrow().as_ref().copied().unwrap_or_default()
    } else {
        panic!("atomic_Bool helper: unsupported argument type")
    }
}

impl atomic_Bool {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    pub fn load(&self) -> bool {
        self.__go_value.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn store<T0: 'static>(&self, arg0: T0) {
        self.__go_value.store(__go_atomic_bool_arg(&arg0), std::sync::atomic::Ordering::SeqCst);
    }

    pub fn swap<T0: 'static>(&self, arg0: T0) -> bool {
        self.__go_value.swap(__go_atomic_bool_arg(&arg0), std::sync::atomic::Ordering::SeqCst)
    }

    pub fn compare_and_swap<T0: 'static, T1: 'static>(&self, old: T0, new: T1) -> bool {
        let old = __go_atomic_bool_arg(&old);
        let new = __go_atomic_bool_arg(&new);
        self.__go_value.compare_exchange(old, new, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok()
    }
}


#[derive(Debug, Clone)]
pub struct atomic_Int32 {
    __go_value: std::sync::Arc<std::sync::atomic::AtomicI32>,
}

impl Default for atomic_Int32 {
    fn default() -> Self {
        Self { __go_value: std::sync::Arc::new(std::sync::atomic::AtomicI32::new(0)) }
    }
}

impl std::fmt::Display for atomic_Int32 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<atomic_Int32>")
    }
}

fn __go_atomic_i32_arg<T: 'static>(arg: &T) -> i32 {
    let any = arg as &dyn std::any::Any;
    if let Some(v) = any.downcast_ref::<i32>() {
        *v
    } else if let Some(v) = any.downcast_ref::<i64>() {
        *v as i32
    } else if let Some(v) = any.downcast_ref::<u32>() {
        *v as i32
    } else if let Some(v) = any.downcast_ref::<u64>() {
        *v as i32
    } else if let Some(v) = any.downcast_ref::<usize>() {
        *v as i32
    } else if let Some(v) = any.downcast_ref::<isize>() {
        *v as i32
    } else if let Some(v) = any.downcast_ref::<std::sync::Arc<GoCell<Option<i32>>>>() {
        v.lock().unwrap().as_ref().copied().unwrap_or_default()
    } else if let Some(v) = any.downcast_ref::<std::rc::Rc<std::cell::RefCell<Option<i32>>>>() {
        v.borrow().as_ref().copied().unwrap_or_default()
    } else {
        0
    }
}

impl atomic_Int32 {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    pub fn add<T0: 'static>(&self, arg0: T0) -> i32 {
        let delta = __go_atomic_i32_arg(&arg0);
        let previous = self.__go_value.fetch_add(delta, std::sync::atomic::Ordering::SeqCst);
        previous.wrapping_add(delta)
    }

    pub fn load(&self) -> i32 {
        self.__go_value.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn store<T0: 'static>(&self, arg0: T0) {
        self.__go_value.store(__go_atomic_i32_arg(&arg0), std::sync::atomic::Ordering::SeqCst);
    }

    pub fn swap<T0: 'static>(&self, arg0: T0) -> i32 {
        self.__go_value.swap(__go_atomic_i32_arg(&arg0), std::sync::atomic::Ordering::SeqCst)
    }

    pub fn compare_and_swap<T0: 'static, T1: 'static>(&self, old: T0, new: T1) -> bool {
        let old = __go_atomic_i32_arg(&old);
        let new = __go_atomic_i32_arg(&new);
        self.__go_value.compare_exchange(old, new, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok()
    }
}


#[derive(Debug, Clone)]
pub struct atomic_Int64 {
    __go_value: std::sync::Arc<std::sync::atomic::AtomicI64>,
}

impl Default for atomic_Int64 {
    fn default() -> Self {
        Self { __go_value: std::sync::Arc::new(std::sync::atomic::AtomicI64::new(0)) }
    }
}

impl std::fmt::Display for atomic_Int64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<atomic_Int64>")
    }
}

fn __go_atomic_i64_arg<T: 'static>(arg: &T) -> i64 {
    let any = arg as &dyn std::any::Any;
    if let Some(v) = any.downcast_ref::<i64>() {
        *v
    } else if let Some(v) = any.downcast_ref::<i64>() {
        *v as i64
    } else if let Some(v) = any.downcast_ref::<i32>() {
        *v as i64
    } else if let Some(v) = any.downcast_ref::<u64>() {
        *v as i64
    } else if let Some(v) = any.downcast_ref::<u32>() {
        *v as i64
    } else if let Some(v) = any.downcast_ref::<usize>() {
        *v as i64
    } else if let Some(v) = any.downcast_ref::<isize>() {
        *v as i64
    } else if let Some(v) = any.downcast_ref::<std::sync::Arc<GoCell<Option<i64>>>>() {
        v.lock().unwrap().as_ref().copied().unwrap_or_default()
    } else if let Some(v) = any.downcast_ref::<std::rc::Rc<std::cell::RefCell<Option<i64>>>>() {
        v.borrow().as_ref().copied().unwrap_or_default()
    } else {
        panic!("atomic_Int64 helper: unsupported argument type")
    }
}

impl atomic_Int64 {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    pub fn add<T0: 'static>(&self, arg0: T0) -> i64 {
        let delta = __go_atomic_i64_arg(&arg0);
        let previous = self.__go_value.fetch_add(delta, std::sync::atomic::Ordering::SeqCst);
        previous.wrapping_add(delta)
    }

    pub fn load(&self) -> i64 {
        self.__go_value.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn store<T0: 'static>(&self, arg0: T0) {
        self.__go_value.store(__go_atomic_i64_arg(&arg0), std::sync::atomic::Ordering::SeqCst);
    }

    pub fn swap<T0: 'static>(&self, arg0: T0) -> i64 {
        self.__go_value.swap(__go_atomic_i64_arg(&arg0), std::sync::atomic::Ordering::SeqCst)
    }

    pub fn compare_and_swap<T0: 'static, T1: 'static>(&self, old: T0, new: T1) -> bool {
        let old = __go_atomic_i64_arg(&old);
        let new = __go_atomic_i64_arg(&new);
        self.__go_value.compare_exchange(old, new, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok()
    }
}


#[derive(Debug, Clone)]
pub struct atomic_Uint32 {
    __go_value: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

impl Default for atomic_Uint32 {
    fn default() -> Self {
        Self { __go_value: std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0)) }
    }
}

impl std::fmt::Display for atomic_Uint32 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<atomic_Uint32>")
    }
}

fn __go_atomic_u32_arg<T: 'static>(arg: &T) -> u32 {
    let any = arg as &dyn std::any::Any;
    if let Some(v) = any.downcast_ref::<u32>() {
        *v
    } else if let Some(v) = any.downcast_ref::<i64>() {
        *v as u32
    } else if let Some(v) = any.downcast_ref::<i32>() {
        *v as u32
    } else if let Some(v) = any.downcast_ref::<u64>() {
        *v as u32
    } else if let Some(v) = any.downcast_ref::<u32>() {
        *v as u32
    } else if let Some(v) = any.downcast_ref::<usize>() {
        *v as u32
    } else if let Some(v) = any.downcast_ref::<isize>() {
        *v as u32
    } else if let Some(v) = any.downcast_ref::<std::sync::Arc<GoCell<Option<u32>>>>() {
        v.lock().unwrap().as_ref().copied().unwrap_or_default()
    } else if let Some(v) = any.downcast_ref::<std::rc::Rc<std::cell::RefCell<Option<u32>>>>() {
        v.borrow().as_ref().copied().unwrap_or_default()
    } else {
        panic!("atomic_Uint32 helper: unsupported argument type")
    }
}

impl atomic_Uint32 {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    pub fn add<T0: 'static>(&self, arg0: T0) -> u32 {
        let delta = __go_atomic_u32_arg(&arg0);
        let previous = self.__go_value.fetch_add(delta, std::sync::atomic::Ordering::SeqCst);
        previous.wrapping_add(delta)
    }

    pub fn load(&self) -> u32 {
        self.__go_value.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn store<T0: 'static>(&self, arg0: T0) {
        self.__go_value.store(__go_atomic_u32_arg(&arg0), std::sync::atomic::Ordering::SeqCst);
    }

    pub fn swap<T0: 'static>(&self, arg0: T0) -> u32 {
        self.__go_value.swap(__go_atomic_u32_arg(&arg0), std::sync::atomic::Ordering::SeqCst)
    }

    pub fn compare_and_swap<T0: 'static, T1: 'static>(&self, old: T0, new: T1) -> bool {
        let old = __go_atomic_u32_arg(&old);
        let new = __go_atomic_u32_arg(&new);
        self.__go_value.compare_exchange(old, new, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok()
    }
}


#[derive(Debug, Clone)]
pub struct atomic_Uint64 {
    __go_value: std::sync::Arc<std::sync::atomic::AtomicU64>,
}

impl Default for atomic_Uint64 {
    fn default() -> Self {
        Self { __go_value: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)) }
    }
}

impl std::fmt::Display for atomic_Uint64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<atomic_Uint64>")
    }
}

fn __go_atomic_u64_arg<T: 'static>(arg: &T) -> u64 {
    let any = arg as &dyn std::any::Any;
    if let Some(v) = any.downcast_ref::<u64>() {
        *v
    } else if let Some(v) = any.downcast_ref::<u32>() {
        *v as u64
    } else if let Some(v) = any.downcast_ref::<usize>() {
        *v as u64
    } else if let Some(v) = any.downcast_ref::<i32>() {
        *v as u64
    } else if let Some(v) = any.downcast_ref::<i64>() {
        *v as u64
    } else if let Some(v) = any.downcast_ref::<std::sync::Arc<GoCell<Option<u64>>>>() {
        v.lock().unwrap().as_ref().copied().unwrap_or_default()
    } else if let Some(v) = any.downcast_ref::<std::rc::Rc<std::cell::RefCell<Option<u64>>>>() {
        v.borrow().as_ref().copied().unwrap_or_default()
    } else {
        panic!("atomic_Uint64 helper: unsupported argument type; use a typed sync/atomic.Uint64 value")
    }
}

impl atomic_Uint64 {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    pub fn add<T0: 'static>(&self, arg0: T0) -> u64 {
        let delta = __go_atomic_u64_arg(&arg0);
        let previous = self.__go_value.fetch_add(delta, std::sync::atomic::Ordering::SeqCst);
        previous.wrapping_add(delta)
    }

    pub fn load(&self) -> u64 {
        self.__go_value.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn store<T0: 'static>(&self, arg0: T0) {
        self.__go_value.store(__go_atomic_u64_arg(&arg0), std::sync::atomic::Ordering::SeqCst);
    }

    pub fn compare_and_swap<T0: 'static, T1: 'static>(&self, old: T0, new: T1) -> bool {
        let old = __go_atomic_u64_arg(&old);
        let new = __go_atomic_u64_arg(&new);
        self.__go_value.compare_exchange(old, new, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok()
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct atomic_Uintptr;

impl std::fmt::Display for atomic_Uintptr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<atomic_Uintptr>")
    }
}


impl atomic_Uintptr {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn add<T0>(&self, _arg0: T0) -> usize {
        panic!("atomic_Uintptr.add bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn and<T0>(&self, _arg0: T0) -> usize {
        panic!("atomic_Uintptr.and bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn compare_and_swap<T0, T1>(&self, _arg0: T0, _arg1: T1) -> bool {
        panic!("atomic_Uintptr.compare_and_swap bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn load(&self) -> usize {
        panic!("atomic_Uintptr.load bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn or<T0>(&self, _arg0: T0) -> usize {
        panic!("atomic_Uintptr.or bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn store<T0>(&self, _arg0: T0) {
        panic!("atomic_Uintptr.store bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn swap<T0>(&self, _arg0: T0) -> usize {
        panic!("atomic_Uintptr.swap bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub struct atomic_Value {
    __go_slot: std::sync::Arc<GoCell<Option<std::sync::Arc<GoCell<Option<Box<dyn std::any::Any + Send + Sync>>>>>>>,
}

// A copy of a Value is a Value of its own that starts with the value stored
// when it was copied, as Go copies the struct: storing into one does not
// change the other.
impl Clone for atomic_Value {
    fn clone(&self) -> Self {
        let stored = self.__go_slot.lock().unwrap().clone();
        Self { __go_slot: std::sync::Arc::new(GoCell::new(stored)) }
    }
}

impl Default for atomic_Value {
    fn default() -> Self {
        Self { __go_slot: std::sync::Arc::new(GoCell::new(None)) }
    }
}

impl std::fmt::Display for atomic_Value {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<atomic_Value>")
    }
}

impl atomic_Value {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    // The interface value of an argument: the cell an interface variable
    // passes, or a new one around a value passed as it is, such as a
    // channel.
    fn __go_handle<T0: std::any::Any + Send + Sync>(arg0: T0) -> std::sync::Arc<GoCell<Option<Box<dyn std::any::Any + Send + Sync>>>> {
        let any: Box<dyn std::any::Any + Send + Sync> = Box::new(arg0);
        let any = match any.downcast::<std::sync::Arc<GoCell<Option<Box<dyn std::any::Any + Send + Sync>>>>>() {
            Ok(handle) => return *handle,
            Err(any) => any,
        };
        // An interface value passed as its box.
        match any.downcast::<Box<dyn std::any::Any + Send + Sync>>() {
            Ok(boxed) => { let value = *boxed; std::sync::Arc::new(GoCell::new(Some(value))) }
            Err(value) => std::sync::Arc::new(GoCell::new(Some(value))),
        }
    }

    // The type check Store and Swap make: nil is not stored, and every
    // value has the dynamic type of the first.
    fn __go_check(&self, handle: &std::sync::Arc<GoCell<Option<Box<dyn std::any::Any + Send + Sync>>>>) {
        let new_type = match handle.lock().unwrap().as_ref() {
            Some(value) => (**value).type_id(),
            None => panic!("sync/atomic: store of nil value into Value"),
        };
        if let Some(stored) = self.__go_slot.lock().unwrap().as_ref() {
            if let Some(value) = stored.lock().unwrap().as_ref() {
                if (**value).type_id() != new_type {
                    panic!("sync/atomic: store of inconsistently typed value into Value");
                }
            }
        }
    }

    // Go's == on two interface values' payloads: false for different
    // dynamic types. A comparable type the stub cannot name, such as a
    // channel or a pointer, stops the program rather than report a mismatch.
    fn __go_values_eq(__go_left: &(dyn std::any::Any + Send + Sync), __go_right: &(dyn std::any::Any + Send + Sync)) -> bool {
        if __go_left.type_id() != __go_right.type_id() {
            return false;
        }
        macro_rules! __go_eq_as {
            ($($__go_t:ty),*) => {
                $(
                    if let (Some(__go_l), Some(__go_r)) = (__go_left.downcast_ref::<$__go_t>(), __go_right.downcast_ref::<$__go_t>()) {
                        return __go_l == __go_r;
                    }
                )*
            };
        }
        __go_eq_as!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, bool, char, String, &'static str);
        panic!("go2rust: atomic.Value.CompareAndSwap cannot compare values of this type yet")
    }

    pub fn load(&self) -> std::sync::Arc<GoCell<Option<Box<dyn std::any::Any + Send + Sync>>>> {
        match self.__go_slot.lock().unwrap().as_ref() {
            Some(stored) => stored.clone(),
            None => std::sync::Arc::new(GoCell::new(None)),
        }
    }

    pub fn store<T0: std::any::Any + Send + Sync>(&self, arg0: T0) {
        let handle = Self::__go_handle(arg0);
        self.__go_check(&handle);
        *self.__go_slot.lock().unwrap() = Some(handle);
    }

    pub fn swap<T0: std::any::Any + Send + Sync>(&self, arg0: T0) -> std::sync::Arc<GoCell<Option<Box<dyn std::any::Any + Send + Sync>>>> {
        let handle = Self::__go_handle(arg0);
        self.__go_check(&handle);
        let old = self.__go_slot.lock().unwrap().replace(handle);
        old.unwrap_or_else(|| std::sync::Arc::new(GoCell::new(None)))
    }

    // Go's checks come first: new must not be nil, old and new must have
    // one dynamic type, and new must have the stored value's type.
    pub fn compare_and_swap<T0: std::any::Any + Send + Sync, T1: std::any::Any + Send + Sync>(&self, old: T0, new: T1) -> bool {
        let old = Self::__go_handle(old);
        let new = Self::__go_handle(new);
        let new_type = match new.lock().unwrap().as_ref() {
            Some(value) => (**value).type_id(),
            None => panic!("sync/atomic: compare and swap of nil value into Value"),
        };
        if let Some(value) = old.lock().unwrap().as_ref() {
            if (**value).type_id() != new_type {
                panic!("sync/atomic: compare and swap of inconsistently typed values");
            }
        }
        let mut slot = self.__go_slot.lock().unwrap();
        let matches = match slot.as_ref() {
            // An empty Value swaps only for a nil old.
            None => old.lock().unwrap().is_none(),
            Some(stored) => {
                if let Some(value) = stored.lock().unwrap().as_ref() {
                    if (**value).type_id() != new_type {
                        panic!("sync/atomic: compare and swap of inconsistently typed value into Value");
                    }
                }
                // The stored value and old compare as Go compares two
                // interface values: equal dynamic types and values, with a
                // panic for a type that is not comparable.
                std::sync::Arc::ptr_eq(stored, &old) || match (stored.lock().unwrap().as_ref(), old.lock().unwrap().as_ref()) {
                    (Some(stored), Some(old)) => Self::__go_values_eq(stored.as_ref(), old.as_ref()),
                    _ => false,
                }
            }
        };
        if matches {
            *slot = Some(new);
        }
        matches
    }
}



pub mod atomic {
    use super::*;
    pub fn compare_and_swap_pointer<T0, T1, T2>(_arg0: T0, _arg1: T1, _arg2: T2) -> bool {
        panic!("compare_and_swap_pointer bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn swap_pointer<T0, T1>(_arg0: T0, _arg1: T1) -> Arc<GoCell<Option<usize>>> {
        panic!("swap_pointer bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Default)]
pub struct node {
    pub next: Arc<GoCell<Option<node>>>,
}

impl node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.next.clone();
        Self {
            next: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub fn r#try(name: Arc<GoCell<Option<String>>>, operation: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", format!("{}{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }, ":".to_string())), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = operation.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        println!("{} {}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "returned".to_string()));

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

pub fn functions() {
    let mut int32Pointer: Arc<GoCell<Option<i32>>> = Arc::new(GoCell::new(None));
    let int32Pointer_closure_clone = int32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AddInt32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int32Pointer_closure_clone.clone(); let __delta = (1) as i32; __target.atomic_update(|__value| { *__value = __value.wrapping_add(__delta); *__value }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int32Pointer_closure_clone = int32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AndInt32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int32Pointer_closure_clone.clone(); let __mask = (1) as i32; __target.atomic_update(|__value| { let __old = *__value; *__value &= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int32Pointer_closure_clone = int32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("CompareAndSwapInt32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int32Pointer_closure_clone.clone(); let __old = (0) as i32; let __new = (1) as i32; __target.atomic_update(|__value| { if *__value == __old { *__value = __new; true } else { false } }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int32Pointer_closure_clone = int32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("LoadInt32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int32Pointer_closure_clone.clone(); __target.atomic_update(|__value| *__value) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int32Pointer_closure_clone = int32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("OrInt32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int32Pointer_closure_clone.clone(); let __mask = (1) as i32; __target.atomic_update(|__value| { let __old = *__value; *__value |= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int32Pointer_closure_clone = int32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("StoreInt32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __target = int32Pointer_closure_clone.clone(); let __stored = (1) as i32; __target.atomic_update(|__value| { *__value = __stored; }) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int32Pointer_closure_clone = int32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("SwapInt32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int32Pointer_closure_clone.clone(); let __stored = (1) as i32; __target.atomic_update(|__value| { std::mem::replace(__value, __stored) }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut int64Pointer: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
    let int64Pointer_closure_clone = int64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AddInt64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int64Pointer_closure_clone.clone(); let __delta = (1) as i64; __target.atomic_update(|__value| { *__value = __value.wrapping_add(__delta); *__value }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int64Pointer_closure_clone = int64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AndInt64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int64Pointer_closure_clone.clone(); let __mask = (1) as i64; __target.atomic_update(|__value| { let __old = *__value; *__value &= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int64Pointer_closure_clone = int64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("CompareAndSwapInt64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int64Pointer_closure_clone.clone(); let __old = (0) as i64; let __new = (1) as i64; __target.atomic_update(|__value| { if *__value == __old { *__value = __new; true } else { false } }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int64Pointer_closure_clone = int64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("LoadInt64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int64Pointer_closure_clone.clone(); __target.atomic_update(|__value| *__value) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int64Pointer_closure_clone = int64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("OrInt64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int64Pointer_closure_clone.clone(); let __mask = (1) as i64; __target.atomic_update(|__value| { let __old = *__value; *__value |= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int64Pointer_closure_clone = int64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("StoreInt64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __target = int64Pointer_closure_clone.clone(); let __stored = (1) as i64; __target.atomic_update(|__value| { *__value = __stored; }) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let int64Pointer_closure_clone = int64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("SwapInt64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = int64Pointer_closure_clone.clone(); let __stored = (1) as i64; __target.atomic_update(|__value| { std::mem::replace(__value, __stored) }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut uint32Pointer: Arc<GoCell<Option<u32>>> = Arc::new(GoCell::new(None));
    let uint32Pointer_closure_clone = uint32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AddUint32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint32Pointer_closure_clone.clone(); let __delta = (1) as u32; __target.atomic_update(|__value| { *__value = __value.wrapping_add(__delta); *__value }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint32Pointer_closure_clone = uint32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AndUint32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint32Pointer_closure_clone.clone(); let __mask = (1) as u32; __target.atomic_update(|__value| { let __old = *__value; *__value &= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint32Pointer_closure_clone = uint32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("CompareAndSwapUint32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint32Pointer_closure_clone.clone(); let __old = (0) as u32; let __new = (1) as u32; __target.atomic_update(|__value| { if *__value == __old { *__value = __new; true } else { false } }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint32Pointer_closure_clone = uint32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("LoadUint32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint32Pointer_closure_clone.clone(); __target.atomic_update(|__value| *__value) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint32Pointer_closure_clone = uint32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("OrUint32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint32Pointer_closure_clone.clone(); let __mask = (1) as u32; __target.atomic_update(|__value| { let __old = *__value; *__value |= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint32Pointer_closure_clone = uint32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("StoreUint32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __target = uint32Pointer_closure_clone.clone(); let __stored = 1 as u32; __target.atomic_update(|__value| { *__value = __stored; }) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint32Pointer_closure_clone = uint32Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("SwapUint32".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint32Pointer_closure_clone.clone(); let __stored = (1) as u32; __target.atomic_update(|__value| { std::mem::replace(__value, __stored) }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut uint64Pointer: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(None));
    let uint64Pointer_closure_clone = uint64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AddUint64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint64Pointer_closure_clone.clone(); let __delta = (1) as u64; __target.atomic_update(|__value| { *__value = __value.wrapping_add(__delta); *__value }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint64Pointer_closure_clone = uint64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AndUint64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint64Pointer_closure_clone.clone(); let __mask = (1) as u64; __target.atomic_update(|__value| { let __old = *__value; *__value &= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint64Pointer_closure_clone = uint64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("CompareAndSwapUint64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint64Pointer_closure_clone.clone(); let __old = (0) as u64; let __new = (1) as u64; __target.atomic_update(|__value| { if *__value == __old { *__value = __new; true } else { false } }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint64Pointer_closure_clone = uint64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("LoadUint64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint64Pointer_closure_clone.clone(); __target.atomic_update(|__value| *__value) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint64Pointer_closure_clone = uint64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("OrUint64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint64Pointer_closure_clone.clone(); let __mask = (1) as u64; __target.atomic_update(|__value| { let __old = *__value; *__value |= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint64Pointer_closure_clone = uint64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("StoreUint64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __target = uint64Pointer_closure_clone.clone(); let __stored = (1) as u64; __target.atomic_update(|__value| { *__value = __stored; }) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uint64Pointer_closure_clone = uint64Pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("SwapUint64".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uint64Pointer_closure_clone.clone(); let __stored = (1) as u64; __target.atomic_update(|__value| { std::mem::replace(__value, __stored) }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut uintptrPointer: Arc<GoCell<Option<usize>>> = Arc::new(GoCell::new(None));
    let uintptrPointer_closure_clone = uintptrPointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AddUintptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uintptrPointer_closure_clone.clone(); let __delta = (1) as usize; __target.atomic_update(|__value| { *__value = __value.wrapping_add(__delta); *__value }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uintptrPointer_closure_clone = uintptrPointer.clone(); r#try(
        Arc::new(GoCell::new(Some("AndUintptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uintptrPointer_closure_clone.clone(); let __mask = (1) as usize; __target.atomic_update(|__value| { let __old = *__value; *__value &= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uintptrPointer_closure_clone = uintptrPointer.clone(); r#try(
        Arc::new(GoCell::new(Some("CompareAndSwapUintptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uintptrPointer_closure_clone.clone(); let __old = (0) as usize; let __new = (1) as usize; __target.atomic_update(|__value| { if *__value == __old { *__value = __new; true } else { false } }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uintptrPointer_closure_clone = uintptrPointer.clone(); r#try(
        Arc::new(GoCell::new(Some("LoadUintptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uintptrPointer_closure_clone.clone(); __target.atomic_update(|__value| *__value) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uintptrPointer_closure_clone = uintptrPointer.clone(); r#try(
        Arc::new(GoCell::new(Some("OrUintptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uintptrPointer_closure_clone.clone(); let __mask = (1) as usize; __target.atomic_update(|__value| { let __old = *__value; *__value |= __mask; __old }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uintptrPointer_closure_clone = uintptrPointer.clone(); r#try(
        Arc::new(GoCell::new(Some("StoreUintptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __target = uintptrPointer_closure_clone.clone(); let __stored = (1) as usize; __target.atomic_update(|__value| { *__value = __stored; }) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let uintptrPointer_closure_clone = uintptrPointer.clone(); r#try(
        Arc::new(GoCell::new(Some("SwapUintptr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        Arc::new(GoCell::new(Some({ let __target = uintptrPointer_closure_clone.clone(); let __stored = (1) as usize; __target.atomic_update(|__value| { std::mem::replace(__value, __stored) }) })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut pointer: Arc<GoCell<Option<usize>>> = Arc::new(GoCell::new(None));
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("CompareAndSwapPointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        atomic::compare_and_swap_pointer(pointer_closure_clone.clone(), (), ());
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("LoadPointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __target = pointer_closure_clone.clone(); let __guard = __target.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("StorePointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __target = pointer_closure_clone.clone(); let __stored = None; *__target.lock().unwrap() = __stored; };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("SwapPointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        atomic::swap_pointer(pointer_closure_clone.clone(), ());
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn methods() {
    let mut int32: Arc<GoCell<Option<atomic_Int32>>> = Arc::new(GoCell::new(None));
    r#try(
        Arc::new(GoCell::new(Some("Int32.Add".to_string()))),
        Arc::new(GoCell::new(Some({ let int32_closure_clone = int32.clone(); Arc::new(move || {
        { let __recv = int32_closure_clone.clone(); let __recv_ptr: *mut atomic_Int32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int32 }; let __result = unsafe { &mut *__recv_ptr }.add(1 as i32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int32.And".to_string()))),
        Arc::new(GoCell::new(Some({ let int32_closure_clone = int32.clone(); Arc::new(move || {
        { let __recv = int32_closure_clone.clone(); let __recv_ptr: *mut atomic_Int32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int32 }; let __result = unsafe { &mut *__recv_ptr }.and(1 as i32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int32.CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some({ let int32_closure_clone = int32.clone(); Arc::new(move || {
        { let __recv = int32_closure_clone.clone(); let __recv_ptr: *mut atomic_Int32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int32 }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(0 as i32, 1 as i32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int32.Load".to_string()))),
        Arc::new(GoCell::new(Some({ let int32_closure_clone = int32.clone(); Arc::new(move || {
        { let __recv = int32_closure_clone.clone(); let __recv_ptr: *mut atomic_Int32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int32 }; let __result = unsafe { &mut *__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int32.Or".to_string()))),
        Arc::new(GoCell::new(Some({ let int32_closure_clone = int32.clone(); Arc::new(move || {
        { let __recv = int32_closure_clone.clone(); let __recv_ptr: *mut atomic_Int32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int32 }; let __result = unsafe { &mut *__recv_ptr }.or(1 as i32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int32.Store".to_string()))),
        Arc::new(GoCell::new(Some({ let int32_closure_clone = int32.clone(); Arc::new(move || {
        { let __recv = int32_closure_clone.clone(); let __recv_ptr: *mut atomic_Int32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int32 }; let __result = unsafe { &mut *__recv_ptr }.store(1 as i32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int32.Swap".to_string()))),
        Arc::new(GoCell::new(Some({ let int32_closure_clone = int32.clone(); Arc::new(move || {
        { let __recv = int32_closure_clone.clone(); let __recv_ptr: *mut atomic_Int32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int32 }; let __result = unsafe { &mut *__recv_ptr }.swap(1 as i32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    let mut int64: Arc<GoCell<Option<atomic_Int64>>> = Arc::new(GoCell::new(None));
    r#try(
        Arc::new(GoCell::new(Some("Int64.Add".to_string()))),
        Arc::new(GoCell::new(Some({ let int64_closure_clone = int64.clone(); Arc::new(move || {
        { let __recv = int64_closure_clone.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.add(1 as i64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int64.And".to_string()))),
        Arc::new(GoCell::new(Some({ let int64_closure_clone = int64.clone(); Arc::new(move || {
        { let __recv = int64_closure_clone.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.and(1 as i64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int64.CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some({ let int64_closure_clone = int64.clone(); Arc::new(move || {
        { let __recv = int64_closure_clone.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(0 as i64, 1 as i64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int64.Load".to_string()))),
        Arc::new(GoCell::new(Some({ let int64_closure_clone = int64.clone(); Arc::new(move || {
        { let __recv = int64_closure_clone.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int64.Or".to_string()))),
        Arc::new(GoCell::new(Some({ let int64_closure_clone = int64.clone(); Arc::new(move || {
        { let __recv = int64_closure_clone.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.or(1 as i64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int64.Store".to_string()))),
        Arc::new(GoCell::new(Some({ let int64_closure_clone = int64.clone(); Arc::new(move || {
        { let __recv = int64_closure_clone.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.store(1 as i64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Int64.Swap".to_string()))),
        Arc::new(GoCell::new(Some({ let int64_closure_clone = int64.clone(); Arc::new(move || {
        { let __recv = int64_closure_clone.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.swap(1 as i64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    let mut uint32: Arc<GoCell<Option<atomic_Uint32>>> = Arc::new(GoCell::new(None));
    r#try(
        Arc::new(GoCell::new(Some("Uint32.Add".to_string()))),
        Arc::new(GoCell::new(Some({ let uint32_closure_clone = uint32.clone(); Arc::new(move || {
        { let __recv = uint32_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint32 }; let __result = unsafe { &mut *__recv_ptr }.add(1 as u32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint32.And".to_string()))),
        Arc::new(GoCell::new(Some({ let uint32_closure_clone = uint32.clone(); Arc::new(move || {
        { let __recv = uint32_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint32 }; let __result = unsafe { &mut *__recv_ptr }.and(1 as u32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint32.CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some({ let uint32_closure_clone = uint32.clone(); Arc::new(move || {
        { let __recv = uint32_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint32 }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(0 as u32, 1 as u32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint32.Load".to_string()))),
        Arc::new(GoCell::new(Some({ let uint32_closure_clone = uint32.clone(); Arc::new(move || {
        { let __recv = uint32_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint32 }; let __result = unsafe { &mut *__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint32.Or".to_string()))),
        Arc::new(GoCell::new(Some({ let uint32_closure_clone = uint32.clone(); Arc::new(move || {
        { let __recv = uint32_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint32 }; let __result = unsafe { &mut *__recv_ptr }.or(1 as u32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint32.Store".to_string()))),
        Arc::new(GoCell::new(Some({ let uint32_closure_clone = uint32.clone(); Arc::new(move || {
        { let __recv = uint32_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint32 }; let __result = unsafe { &mut *__recv_ptr }.store(1 as u32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint32.Swap".to_string()))),
        Arc::new(GoCell::new(Some({ let uint32_closure_clone = uint32.clone(); Arc::new(move || {
        { let __recv = uint32_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint32 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint32 }; let __result = unsafe { &mut *__recv_ptr }.swap(1 as u32); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    let mut uint64: Arc<GoCell<Option<atomic_Uint64>>> = Arc::new(GoCell::new(None));
    r#try(
        Arc::new(GoCell::new(Some("Uint64.Add".to_string()))),
        Arc::new(GoCell::new(Some({ let uint64_closure_clone = uint64.clone(); Arc::new(move || {
        { let __recv = uint64_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint64 }; let __result = unsafe { &mut *__recv_ptr }.add(1 as u64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint64.And".to_string()))),
        Arc::new(GoCell::new(Some({ let uint64_closure_clone = uint64.clone(); Arc::new(move || {
        { let __recv = uint64_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint64 }; let __result = unsafe { &mut *__recv_ptr }.and(1 as u64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint64.CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some({ let uint64_closure_clone = uint64.clone(); Arc::new(move || {
        { let __recv = uint64_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint64 }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(0 as u64, 1 as u64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint64.Load".to_string()))),
        Arc::new(GoCell::new(Some({ let uint64_closure_clone = uint64.clone(); Arc::new(move || {
        { let __recv = uint64_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint64 }; let __result = unsafe { &mut *__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint64.Or".to_string()))),
        Arc::new(GoCell::new(Some({ let uint64_closure_clone = uint64.clone(); Arc::new(move || {
        { let __recv = uint64_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint64 }; let __result = unsafe { &mut *__recv_ptr }.or(1 as u64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint64.Store".to_string()))),
        Arc::new(GoCell::new(Some({ let uint64_closure_clone = uint64.clone(); Arc::new(move || {
        { let __recv = uint64_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint64 }; let __result = unsafe { &mut *__recv_ptr }.store(1 as u64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uint64.Swap".to_string()))),
        Arc::new(GoCell::new(Some({ let uint64_closure_clone = uint64.clone(); Arc::new(move || {
        { let __recv = uint64_closure_clone.clone(); let __recv_ptr: *mut atomic_Uint64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uint64 }; let __result = unsafe { &mut *__recv_ptr }.swap(1 as u64); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    let mut uintptr: Arc<GoCell<Option<atomic_Uintptr>>> = Arc::new(GoCell::new(None));
    r#try(
        Arc::new(GoCell::new(Some("Uintptr.Add".to_string()))),
        Arc::new(GoCell::new(Some({ let uintptr_closure_clone = uintptr.clone(); Arc::new(move || {
        { let __recv = uintptr_closure_clone.clone(); let __recv_ptr: *mut atomic_Uintptr = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uintptr }; let __result = unsafe { &mut *__recv_ptr }.add(1 as usize); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uintptr.And".to_string()))),
        Arc::new(GoCell::new(Some({ let uintptr_closure_clone = uintptr.clone(); Arc::new(move || {
        { let __recv = uintptr_closure_clone.clone(); let __recv_ptr: *mut atomic_Uintptr = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uintptr }; let __result = unsafe { &mut *__recv_ptr }.and(1 as usize); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uintptr.CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some({ let uintptr_closure_clone = uintptr.clone(); Arc::new(move || {
        { let __recv = uintptr_closure_clone.clone(); let __recv_ptr: *mut atomic_Uintptr = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uintptr }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(0 as usize, 1 as usize); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uintptr.Load".to_string()))),
        Arc::new(GoCell::new(Some({ let uintptr_closure_clone = uintptr.clone(); Arc::new(move || {
        { let __recv = uintptr_closure_clone.clone(); let __recv_ptr: *mut atomic_Uintptr = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uintptr }; let __result = unsafe { &mut *__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uintptr.Or".to_string()))),
        Arc::new(GoCell::new(Some({ let uintptr_closure_clone = uintptr.clone(); Arc::new(move || {
        { let __recv = uintptr_closure_clone.clone(); let __recv_ptr: *mut atomic_Uintptr = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uintptr }; let __result = unsafe { &mut *__recv_ptr }.or(1 as usize); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uintptr.Store".to_string()))),
        Arc::new(GoCell::new(Some({ let uintptr_closure_clone = uintptr.clone(); Arc::new(move || {
        { let __recv = uintptr_closure_clone.clone(); let __recv_ptr: *mut atomic_Uintptr = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uintptr }; let __result = unsafe { &mut *__recv_ptr }.store(1 as usize); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    r#try(
        Arc::new(GoCell::new(Some("Uintptr.Swap".to_string()))),
        Arc::new(GoCell::new(Some({ let uintptr_closure_clone = uintptr.clone(); Arc::new(move || {
        { let __recv = uintptr_closure_clone.clone(); let __recv_ptr: *mut atomic_Uintptr = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Uintptr }; let __result = unsafe { &mut *__recv_ptr }.swap(1 as usize); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))
    );
    let mut boolean: Arc<GoCell<Option<atomic_Bool>>> = Arc::new(GoCell::new(None));
    let boolean_closure_clone = boolean.clone(); r#try(
        Arc::new(GoCell::new(Some("Bool.CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = boolean_closure_clone.clone(); let __recv_ptr: *mut atomic_Bool = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Bool }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(false, true); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let boolean_closure_clone = boolean.clone(); r#try(
        Arc::new(GoCell::new(Some("Bool.Load".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = boolean_closure_clone.clone(); let __recv_ptr: *mut atomic_Bool = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Bool }; let __result = unsafe { &mut *__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let boolean_closure_clone = boolean.clone(); r#try(
        Arc::new(GoCell::new(Some("Bool.Store".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = boolean_closure_clone.clone(); let __recv_ptr: *mut atomic_Bool = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Bool }; let __result = unsafe { &mut *__recv_ptr }.store(true); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let boolean_closure_clone = boolean.clone(); r#try(
        Arc::new(GoCell::new(Some("Bool.Swap".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = boolean_closure_clone.clone(); let __recv_ptr: *mut atomic_Bool = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Bool }; let __result = unsafe { &mut *__recv_ptr }.swap(true); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut pointer: Arc<GoCell<Option<GoAtomicPointer<node>>>> = Arc::new(GoCell::new(None));
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("Pointer[node].CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = pointer_closure_clone.clone(); let __recv_ptr: *mut GoAtomicPointer<node> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoAtomicPointer<node> }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(
            GoPtr::nil(),
            GoPtr::local(Arc::new(GoCell::new(Some(node { next: Default::default() })))),
        ); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("Pointer[node].Load".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = pointer_closure_clone.clone(); let __recv_ptr: *mut GoAtomicPointer<node> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoAtomicPointer<node> }; let __result = unsafe { &mut *__recv_ptr }.load(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("Pointer[node].Store".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = pointer_closure_clone.clone(); let __recv_ptr: *mut GoAtomicPointer<node> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoAtomicPointer<node> }; let __result = unsafe { &mut *__recv_ptr }.store(GoPtr::local(Arc::new(GoCell::new(Some(node { next: Default::default() }))))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let pointer_closure_clone = pointer.clone(); r#try(
        Arc::new(GoCell::new(Some("Pointer[node].Swap".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = pointer_closure_clone.clone(); let __recv_ptr: *mut GoAtomicPointer<node> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoAtomicPointer<node> }; let __result = unsafe { &mut *__recv_ptr }.swap(GoPtr::local(Arc::new(GoCell::new(Some(node { next: Default::default() }))))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut value: Arc<GoCell<Option<atomic_Value>>> = Arc::new(GoCell::new(None));
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.CompareAndSwap".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.Load".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        go_any_handle_copy(&{ let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.load(); __result });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.Store".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.Swap".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.swap(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.CompareAndSwap of nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.CompareAndSwap of two types".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new("one".to_string()) as Box<dyn Any + Send + Sync>)))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.Store of nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let value_closure_clone = value.clone(); r#try(
        Arc::new(GoCell::new(Some("Value.Swap of nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __recv = value_closure_clone.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.swap(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>))); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn values_still_work() {
    let mut value: Arc<GoCell<Option<atomic_Value>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = value.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.store(Arc::new(GoCell::new(Some(Box::new("stored".to_string()) as Box<dyn Any + Send + Sync>)))); __result };
    println!("{} {} {} {}", format!("{}", { let __text = match (go_any_handle_copy(&{ let __recv = value.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.load(); __result })).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __recv = value.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.swap(Arc::new(GoCell::new(Some(Box::new("swapped".to_string()) as Box<dyn Any + Send + Sync>)))); __result }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __recv = value.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.compare_and_swap(Arc::new(GoCell::new(Some(Box::new("swapped".to_string()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some(Box::new("compared".to_string()) as Box<dyn Any + Send + Sync>)))); __result }), format!("{}", { let __text = match (go_any_handle_copy(&{ let __recv = value.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.load(); __result })).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
}

fn main() {
    go_install_panic_exit();
    functions();
    methods();
    values_still_work();
}