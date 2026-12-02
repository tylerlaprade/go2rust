#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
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

// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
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
    format_any_at(value, false)
}

fn format_any_at(value: &(dyn Any + Send + Sync), nested: bool) -> String {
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<point>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<point>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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
    if val.is::<Arc<GoCell<Option<point>>>>() { return "*main.point" }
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
pub struct point {
    pub x: Arc<GoCell<Option<i64>>>,
}

impl point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
        }
    }
}


impl Default for point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug)]
pub struct slot_(pub Arc<GoCell<Option<i64>>>);

impl Clone for slot_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.lock().unwrap()).clone();
        slot_(Arc::new(GoCell::new(__value)))
    }
}

impl Default for slot_ {
    fn default() -> Self {
        Self(Arc::new(GoCell::new(Some(Default::default()))))
    }
}

impl Display for slot_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for slot_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<i64> for slot_ {
    fn eq(&self, other: &i64) -> bool {
        *self.0.lock().unwrap().as_ref().unwrap() == *other
    }
}

impl PartialOrd for slot_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<i64> for slot_ {
    fn partial_cmp(&self, other: &i64) -> Option<std::cmp::Ordering> {
        self.0.lock().unwrap().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<slot_> for i64 {
    fn eq(&self, other: &slot_) -> bool {
        *self == *other.0.lock().unwrap().as_ref().unwrap()
    }
}

impl PartialOrd<slot_> for i64 {
    fn partial_cmp(&self, other: &slot_) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.lock().unwrap().as_ref().unwrap())
    }
}

impl std::ops::Add for slot_ {
    type Output = slot_;
    fn add(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Add<i64> for slot_ {
    type Output = slot_;
    fn add(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<slot_> for i64 {
    type Output = slot_;
    fn add(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(self + *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for slot_ {
    type Output = slot_;
    fn sub(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<i64> for slot_ {
    type Output = slot_;
    fn sub(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<slot_> for i64 {
    type Output = slot_;
    fn sub(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(self - *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for slot_ {
    type Output = slot_;
    fn mul(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<i64> for slot_ {
    type Output = slot_;
    fn mul(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<slot_> for i64 {
    type Output = slot_;
    fn mul(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(self * *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Div for slot_ {
    type Output = slot_;
    fn div(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Div<i64> for slot_ {
    type Output = slot_;
    fn div(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(i64::wrapping_div(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Div<slot_> for i64 {
    type Output = slot_;
    fn div(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(i64::wrapping_div(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Neg for slot_ {
    type Output = slot_;
    fn neg(self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(-*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for slot_ {
    type Output = slot_;
    fn rem(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::Rem<i64> for slot_ {
    type Output = slot_;
    fn rem(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(i64::wrapping_rem(*self.0.lock().unwrap().as_ref().unwrap(), other)))))
    }
}

impl std::ops::Rem<slot_> for i64 {
    type Output = slot_;
    fn rem(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(i64::wrapping_rem(self, *other.0.lock().unwrap().as_ref().unwrap())))))
    }
}

impl std::ops::BitAnd for slot_ {
    type Output = slot_;
    fn bitand(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<i64> for slot_ {
    type Output = slot_;
    fn bitand(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<slot_> for i64 {
    type Output = slot_;
    fn bitand(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(self & *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for slot_ {
    type Output = slot_;
    fn bitor(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<i64> for slot_ {
    type Output = slot_;
    fn bitor(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<slot_> for i64 {
    type Output = slot_;
    fn bitor(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(self | *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for slot_ {
    type Output = slot_;
    fn bitxor(self, other: Self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<i64> for slot_ {
    type Output = slot_;
    fn bitxor(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(*self.0.lock().unwrap().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<slot_> for i64 {
    type Output = slot_;
    fn bitxor(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(self ^ *other.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Not for slot_ {
    type Output = slot_;
    fn not(self) -> slot_ {
        slot_(Arc::new(GoCell::new(Some(!*self.0.lock().unwrap().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for slot_ {
    type Output = slot_;
    fn shl(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for slot_ {
    type Output = slot_;
    fn shl(self, other: i32) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for slot_ {
    type Output = slot_;
    fn shl(self, other: i8) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for slot_ {
    type Output = slot_;
    fn shl(self, other: i16) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for slot_ {
    type Output = slot_;
    fn shl(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for slot_ {
    type Output = slot_;
    fn shl(self, other: u32) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for slot_ {
    type Output = slot_;
    fn shl(self, other: u8) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for slot_ {
    type Output = slot_;
    fn shl(self, other: u16) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for slot_ {
    type Output = slot_;
    fn shl(self, other: u64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for slot_ {
    type Output = slot_;
    fn shl(self, other: usize) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for slot_ {
    type Output = slot_;
    fn shr(self, other: slot_) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (*other.0.lock().unwrap().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for slot_ {
    type Output = slot_;
    fn shr(self, other: i32) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for slot_ {
    type Output = slot_;
    fn shr(self, other: i8) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for slot_ {
    type Output = slot_;
    fn shr(self, other: i16) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for slot_ {
    type Output = slot_;
    fn shr(self, other: i64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for slot_ {
    type Output = slot_;
    fn shr(self, other: u32) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for slot_ {
    type Output = slot_;
    fn shr(self, other: u8) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for slot_ {
    type Output = slot_;
    fn shr(self, other: u16) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for slot_ {
    type Output = slot_;
    fn shr(self, other: u64) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for slot_ {
    type Output = slot_;
    fn shr(self, other: usize) -> slot_ {
        slot_(Arc::new(GoCell::new(Some({ let __shift_x = *self.0.lock().unwrap().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for slot_ {}

impl Ord for slot_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.lock().unwrap().as_ref().cloned() };
        let __right = { other.0.lock().unwrap().as_ref().cloned() };
        __left.cmp(&__right)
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

pub(crate) static trace: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static table_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Vec<Box<dyn Any + Send + Sync>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static swapped: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<Vec<Box<dyn Any + Send + Sync>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static at_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static byKey: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<i64, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static byFlag: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<bool, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static text_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static flag_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<bool>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *trace.lock().unwrap() = Some(Vec::nil());
    *table_1.lock().unwrap() = Some(Vec::nil());
    *swapped.lock().unwrap() = Some(Vec::nil());
    *at_1.lock().unwrap() = Some(0);
    *byKey.lock().unwrap() = Some(BTreeMap::new());
    *byFlag.lock().unwrap() = Some(BTreeMap::new());
    *text_1.lock().unwrap() = Some(String::new());
    *flag_1.lock().unwrap() = Some(false);
    {
        let mut __go_slice = Vec::<Vec<Box<dyn Any + Send + Sync>>>::with_capacity(2);
        __go_slice.push(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("a".to_string()) as Box<dyn Any + Send + Sync>]);
        __go_slice.push(vec![Box::new(2i64) as Box<dyn Any + Send + Sync>, Box::new("b".to_string()) as Box<dyn Any + Send + Sync>]);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *table_1.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<Vec<Box<dyn Any + Send + Sync>>>::with_capacity(1);
        __go_slice.push(vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("a".to_string()) as Box<dyn Any + Send + Sync>]);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *swapped.lock().unwrap() = Some(__go_slice);
    }
    *at_1.lock().unwrap() = Some(0);
    {
        let mut __go_map = BTreeMap::<i64, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>>::new();
        let __go_map_key_1012 = 0;
        let mut __go_map_value_1012 = Vec::<Box<dyn Any + Send + Sync>>::new();
        __go_map_value_1012.push(Box::new(1i64) as Box<dyn Any + Send + Sync>);
        __go_map.insert(__go_map_key_1012, Arc::new(GoCell::new(Some(__go_map_value_1012))));
        *byKey.lock().unwrap() = Some(__go_map);
    }
    {
        let mut __go_map = BTreeMap::<bool, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>>::new();
        let __go_map_key_1268 = false;
        let mut __go_map_value_1268 = Vec::<Box<dyn Any + Send + Sync>>::new();
        __go_map_value_1268.push(Box::new(1i64) as Box<dyn Any + Send + Sync>);
        __go_map.insert(__go_map_key_1268, Arc::new(GoCell::new(Some(__go_map_value_1268))));
        let __go_map_key_1279 = true;
        let mut __go_map_value_1279 = Vec::<Box<dyn Any + Send + Sync>>::new();
        __go_map_value_1279.push(Box::new(2i64) as Box<dyn Any + Send + Sync>);
        __go_map.insert(__go_map_key_1279, Arc::new(GoCell::new(Some(__go_map_value_1279))));
        *byFlag.lock().unwrap() = Some(__go_map);
    }
    *text_1.lock().unwrap() = Some("a".to_string());
    *flag_1.lock().unwrap() = Some(false);
}


pub fn pick(name: Arc<GoCell<Option<String>>>, i: Arc<GoCell<Option<i64>>>) -> i64 {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = ({ let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    return { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn flush(label: Arc<GoCell<Option<String>>>) {
    println!("{} {}", format!("{}", { let __v = (*label.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&trace.clone())));
    { let new_val = None; *trace.lock().unwrap() = new_val; };
}

pub fn show(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
    println!("{} {}", format!("{}", "show".to_string()), format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
}

pub fn row(i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>> {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = "row".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = table_1.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })))
}

pub fn pick_slot(i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<slot_>>> {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = "slot".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    Arc::new(GoCell::new(Some(slot_(Arc::new(GoCell::new(Some(({ let __v = (*i.lock().unwrap().as_ref().unwrap()); __v }) as i64)))))))
}

/// replace swaps in a new first row before it returns the column, as Go
/// reads the row after both calls.
pub fn replace(i: Arc<GoCell<Option<i64>>>) -> i64 {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = "replace".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    { let __idx = (0) as usize; let __rhs = (*Arc::new(GoCell::new(Some(vec![Box::new(10i64) as Box<dyn Any + Send + Sync>, Box::new("z".to_string()) as Box<dyn Any + Send + Sync>]))).lock().unwrap().as_ref().unwrap()).clone(); (*swapped.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    return { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn reset() {
    { let new_val = { let __collection_holder = Arc::new(GoCell::new(Some(vec![vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("a".to_string()) as Box<dyn Any + Send + Sync>]]))).clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *swapped.lock().unwrap() = new_val; };
}

/// moveAt moves at before it returns the column; int(at) is a conversion,
/// not a call, so the row is read with the moved at.
pub fn move_at(i: Arc<GoCell<Option<i64>>>) -> i64 {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = "move".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    { let new_val = 1; *at_1.lock().unwrap() = Some(new_val); };
    return { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

/// replaceKey swaps in a new row for key 0 before it returns the column, as
/// Go looks the row up after both calls.
pub fn replace_key(i: Arc<GoCell<Option<i64>>>) -> i64 {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = "replace".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    { let __map_key = 0; let __map_value = Arc::new(GoCell::new(Some(vec![Box::new(20i64) as Box<dyn Any + Send + Sync>]))); (*byKey.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    return { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

/// effect would panic if it ran: false && effect() never calls it.
pub fn effect() -> bool {
    std::panic::panic_any(Box::new("effect ran".to_string()) as Box<dyn Any + Send + Sync>);
}

/// grow lengthens text; len(text) before it is read in its place, as gc
/// orders a builtin with the calls.
pub fn grow() -> i64 {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = "grow".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    { let new_val = "abcd".to_string(); *text_1.lock().unwrap() = Some(new_val); };
    0
}

/// raise sets flag; yes && flag before it is evaluated in its place.
pub fn raise() -> bool {
    { let new_val = { let __collection_holder = { let __append_target = trace.clone(); let __append_value = "raise".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *trace.lock().unwrap() = new_val; };
    { let new_val = true; *flag_1.lock().unwrap() = Some(new_val); };
    true
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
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

    let mut rows = Arc::new(GoCell::new(Some(vec![vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("a".to_string()) as Box<dyn Any + Send + Sync>], vec![Box::new(2i64) as Box<dyn Any + Send + Sync>, Box::new("b".to_string()) as Box<dyn Any + Send + Sync>]])));
    let mut n = Arc::new(GoCell::new(Some(({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(1))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    }))));
    println!("{}", format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    flush(Arc::new(GoCell::new(Some("assert".to_string()))));

    let (mut s, mut ok) = ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(1))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        if let Some(typed_val) = any_val.downcast_ref::<std::string::String>() {
            (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
        } else {
            (Arc::new(GoCell::new(Some(std::string::String::new()))), false)
        }
    });
    println!("{} {}", format!("{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ok));
    flush(Arc::new(GoCell::new(Some("comma-ok".to_string()))));

    let mut p = Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(7))), ..Default::default() })));
    let mut ptrs = Arc::new(GoCell::new(Some(vec![vec![Box::new(p.clone()) as Box<dyn Any + Send + Sync>]])));
    let mut q = ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = ptrs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<Arc<GoCell<Option<point>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "*main.point")).clone()
    }).clone();
    println!("{}", format!("{}", (*{ let __field = (*q.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    flush(Arc::new(GoCell::new(Some("pointer assert".to_string()))));

    let (mut q2, mut ok2) = ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = ptrs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        match __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].downcast_ref::<Arc<GoCell<Option<point>>>>() {
            Some(typed_val) => (typed_val.clone(), true),
            None => (Arc::new(GoCell::new(None::<point>)), false),
        }
    });
    println!("{} {}", format!("{}", (*{ let __field = (*q2.lock().unwrap().as_ref().unwrap()).x.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", ok2));
    flush(Arc::new(GoCell::new(Some("pointer comma-ok".to_string()))));

    let mut v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(1)))); let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(1))))) as usize; let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone()))); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })));
    println!("{}", format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    flush(Arc::new(GoCell::new(Some("element copy".to_string()))));

    show(Arc::new(GoCell::new(Some({ let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0)))); let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize; let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone()))); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))));
    flush(Arc::new(GoCell::new(Some("argument".to_string()))));

    let mut m = Arc::new(GoCell::new(Some(({
        let __seq_operand_0 = row(Arc::new(GoCell::new(Some(1))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = __seq_operand_0.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    }))));
    println!("{}", format!("{}", { let __v = (*m.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    flush(Arc::new(GoCell::new(Some("call assert".to_string()))));

    let (mut w, mut ok3) = ({
        let __seq_operand_0 = row(Arc::new(GoCell::new(Some(0))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(1))))) as usize;
        let __seq_holder = __seq_operand_0.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        if let Some(typed_val) = any_val.downcast_ref::<std::string::String>() {
            (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
        } else {
            (Arc::new(GoCell::new(Some(std::string::String::new()))), false)
        }
    });
    println!("{} {}", format!("{}", { let __v = (*w.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ok3));
    flush(Arc::new(GoCell::new(Some("call comma-ok".to_string()))));

    let mut u: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ let __seq_operand_0 = row(Arc::new(GoCell::new(Some(1)))); let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(1))))) as usize; let __seq_holder = __seq_operand_0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })));
    println!("{}", format!("{}", { let __text = match u.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    flush(Arc::new(GoCell::new(Some("call element copy".to_string()))));
    reset();
    let mut r = Arc::new(GoCell::new(Some(({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (replace(Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = swapped.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    }))));
    println!("{}", format!("{}", { let __v = (*r.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    flush(Arc::new(GoCell::new(Some("replaced assert".to_string()))));

    reset();
    let (mut rs, mut rok) = ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (replace(Arc::new(GoCell::new(Some(1))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = swapped.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        if let Some(typed_val) = any_val.downcast_ref::<std::string::String>() {
            (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
        } else {
            (Arc::new(GoCell::new(Some(std::string::String::new()))), false)
        }
    });
    println!("{} {}", format!("{}", { let __v = (*rs.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", rok));
    flush(Arc::new(GoCell::new(Some("replaced comma-ok".to_string()))));

    reset();
    let mut ru: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some({ let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0)))); let __idx = (replace(Arc::new(GoCell::new(Some(1))))) as usize; let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = swapped.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone()))); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) })));
    println!("{}", format!("{}", { let __text = match ru.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    flush(Arc::new(GoCell::new(Some("replaced element copy".to_string()))));

    reset();
    show(Arc::new(GoCell::new(Some({ let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0)))); let __idx = (replace(Arc::new(GoCell::new(Some(0))))) as usize; let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = swapped.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone()))); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().map(Vec::as_slice).unwrap_or(&[])[__idx].as_ref()) }))));
    flush(Arc::new(GoCell::new(Some("replaced argument".to_string()))));

    reset();
    println!("{}", format!("{}", ({
        let __idx = (replace(Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = swapped.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("replaced constant row".to_string()))));

    let mut cube = Arc::new(GoCell::new(Some(vec![vec![vec![Box::new(1i64) as Box<dyn Any + Send + Sync>, Box::new("a".to_string()) as Box<dyn Any + Send + Sync>], vec![Box::new(2i64) as Box<dyn Any + Send + Sync>, Box::new("b".to_string()) as Box<dyn Any + Send + Sync>]]])));
    println!("{}", format!("{}", ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("plane".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __seq_operand_1 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(1))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(1))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some(({ let __seq = { let __seq_holder = cube.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() })[(__seq_operand_1) as usize].clone().clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<String>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "string")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("cube".to_string()))));

    println!("{}", format!("{}", ({
        let __seq_operand_0 = pick_slot(Arc::new(GoCell::new(Some(1))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[{ let __named_value = (*(*__seq_operand_0.lock().unwrap().as_ref().unwrap()).0.lock().unwrap().as_ref().unwrap()); __named_value } as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("defined index".to_string()))));

    println!("{}", format!("{}", ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(1))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = __seq_operand_0; let __tmp_y = 1; __tmp_x + __tmp_y }) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<String>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "string")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("index expression".to_string()))));

    let mut byName = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Vec<Box<dyn Any + Send + Sync>>>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(vec![Box::new(5i64) as Box<dyn Any + Send + Sync>, Box::new("e".to_string()) as Box<dyn Any + Send + Sync>]))))]))));
    println!("{}", format!("{}", ({
        let __seq_operand_0 = Arc::new(GoCell::new(Some(format!("{}{}", format!("{}", pick(Arc::new(GoCell::new(Some("key".to_string()))), Arc::new(GoCell::new(Some(0))))), format!("{}", "".to_string())))));
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = { let __map = { let __map_holder = byName.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&format!("{}{}", (*Arc::new(GoCell::new(Some({ let __s = &((*__seq_operand_0.lock().unwrap().as_ref().unwrap()).clone()); let __high = (0) as usize; __s[..__high].to_string() }))).lock().unwrap().as_ref().unwrap()), "k".to_string()))).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("map row".to_string()))));

    { let new_val = 0; *at_1.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", ({
        let __idx = (move_at(Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(*Arc::new(GoCell::new(Some(({ let __v = (*at_1.lock().unwrap().as_ref().unwrap()); __v }) as i64))).lock().unwrap().as_ref().unwrap()) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("conversion row".to_string()))));

    let mut picks = GoChannel::<i64>::new_buffered(1 as usize);
    { let __send_chan = &picks; let __send_value = 1; __send_chan.send(__send_value); }
    println!("{}", format!("{}", ({
        let __seq_operand_0 = picks.recv().unwrap_or_default();
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(__seq_operand_0) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("received row".to_string()))));

    { let new_val = 0; *at_1.lock().unwrap() = Some(new_val); };
    println!("{}", format!("{}", ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("row".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (move_at(Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = __seq_operand_0; let __tmp_y = (*at_1.lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("call and variable row".to_string()))));

    println!("{}", format!("{}", ({
        let __seq_operand_0 = pick(Arc::new(GoCell::new(Some("key".to_string()))), Arc::new(GoCell::new(Some(0))));
        let __idx = (replace_key(Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = { let __map = { let __map_holder = byKey.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&__seq_operand_0)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("replaced map row".to_string()))));

    println!("{}", format!("{}", ({
        let __seq_operand_0 = false && effect();
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = { let __map = { let __map_holder = byFlag.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&__seq_operand_0)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    println!("{}", format!("{}", ({
        let __seq_operand_0 = { let __tmp_x = pick(Arc::new(GoCell::new(Some("key".to_string()))), Arc::new(GoCell::new(Some(1)))); let __tmp_y = 1; __tmp_x == __tmp_y } || effect();
        let __idx = (pick(Arc::new(GoCell::new(Some("col".to_string()))), Arc::new(GoCell::new(Some(0))))) as usize;
        let __seq_holder = { let __map = { let __map_holder = byFlag.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&__seq_operand_0)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("short-circuit key".to_string()))));

    println!("{}", format!("{}", ({
        let __seq_operand_0 = ({ let __len = (*text_1.lock().unwrap().as_ref().unwrap()).len(); __len });
        let __seq_operand_1 = grow();
        let __idx = (0) as usize;
        let __seq_holder = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = rows.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __go_lhs_1 = Arc::new(GoCell::new(Some(__seq_operand_0 as i64))); let __go_binary_value = { let __tmp_x = { let __v = (*__go_lhs_1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = __seq_operand_1; __tmp_x + __tmp_y }; __go_binary_value }) as usize].clone() }.clone())));
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("builtin before call".to_string()))));

    let mut yes = Arc::new(GoCell::new(Some(true)));
    println!("{}", format!("{}", ({
        let __seq_operand_0 = { let __v = (*yes.lock().unwrap().as_ref().unwrap()).clone(); __v } && (*flag_1.lock().unwrap().as_ref().unwrap());
        let __seq_operand_1 = raise();
        let __idx = (0) as usize;
        let __seq_holder = { let __map = { let __map_holder = byFlag.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __go_lhs_2 = Arc::new(GoCell::new(Some((__seq_operand_0)))); let __go_binary_value = { let __tmp_x = { let __v = (*__go_lhs_2.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = __seq_operand_1; __tmp_x == __tmp_y }; __go_binary_value })).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let any_val = __seq_guard.as_ref().expect("nil []any in type assertion")[__idx].as_ref();
        any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(any_val), "int")).clone()
    })));
    flush(Arc::new(GoCell::new(Some("logical before call".to_string()))));
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
