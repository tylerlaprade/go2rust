#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};
use std::thread;

#[allow(unused_macros)]
macro_rules! print {
    ($($__arg:tt)*) => {{
        std::print!($($__arg)*);
        std::io::Write::flush(&mut std::io::stdout()).ok();
    }};
}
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

thread_local! {
    static __GO_RECEIVER_HANDLES: std::cell::RefCell<std::vec::Vec<(usize, Box<dyn std::any::Any>)>> = std::cell::RefCell::new(std::vec::Vec::new());
}

fn go_set_receiver_handle<H: Clone + 'static>(handle: &H, address: usize) {
    __GO_RECEIVER_HANDLES.with(|__handles| {
        let mut __handles = __handles.borrow_mut();
        if __handles.len() >= 4096 {
            __handles.remove(0);
        }
        __handles.push((address, Box::new(handle.clone())));
    });
}

fn go_hint_receiver_mut<T: 'static>(handle: &std::sync::Arc<GoCell<Option<T>>>) -> *mut T {
    let __ptr = handle.lock().unwrap().as_mut().unwrap() as *mut T;
    go_set_receiver_handle(handle, __ptr as *const () as usize);
    __ptr
}

fn go_hint_receiver<T: 'static>(handle: &std::sync::Arc<GoCell<Option<T>>>) -> *const T {
    let __ptr = handle.lock().unwrap().as_ref().unwrap() as *const T;
    go_set_receiver_handle(handle, __ptr as *const () as usize);
    __ptr
}

fn go_receiver_ptr_mut<T>(handle: &std::sync::Arc<GoCell<Option<T>>>) -> *mut T {
    handle.lock().unwrap().as_mut().unwrap() as *mut T
}

fn go_receiver_ptr<T>(handle: &std::sync::Arc<GoCell<Option<T>>>) -> *const T {
    handle.lock().unwrap().as_ref().unwrap() as *const T
}

fn go_take_receiver_handle<T: 'static>(address: usize) -> Option<std::sync::Arc<GoCell<Option<T>>>> {
    __GO_RECEIVER_HANDLES.with(|__handles| {
        let mut __handles = __handles.borrow_mut();
        let __at = __handles.iter().rposition(|(__address, __handle)| *__address == address && __handle.is::<std::sync::Arc<GoCell<Option<T>>>>())?;
        // A hint is recorded just before its call's arguments run, so the
        // hints after this one belong to calls among those arguments, which
        // have all returned: any still here were never taken.
        let __handle = __handles.drain(__at..).next()?;
        __handle.1.downcast::<std::sync::Arc<GoCell<Option<T>>>>().ok().map(|__handle| *__handle)
    })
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

#[derive(Debug, Clone)]
pub struct T {
    pub a: Arc<GoCell<Option<i64>>>,
    pub e: Arc<GoCell<Option<E>>>,
    pub f: Arc<GoCell<Option<F>>>,
    pub arr: Arc<GoCell<Option<[i64; 3]>>>,
}

impl T {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.e.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_2_0 = self.f.clone();
        let __go_clone_3_0 = { let __guard = self.arr.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            e: __go_clone_1_0,
            f: __go_clone_2_0,
            arr: __go_clone_3_0,
        }
    }
}


impl Default for T {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(E::default())));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0))));
        Self {
            a: __go_default_0_0,
            e: __go_default_1_0,
            f: __go_default_2_0,
            arr: __go_default_3_0,
        }
    }
}

impl std::fmt::Display for T {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.e.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", { let __guard = self.f.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_3 = format!("{}", format_slice(&self.arr));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}
impl PartialEq for T {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.e.lock().unwrap().as_ref().cloned() }; let __right = { other.e.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left_some = self.f.lock().unwrap().is_some(); let __right_some = other.f.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.f, &other.f)) }
                && { let __left = { self.arr.lock().unwrap().as_ref().cloned() }; let __right = { other.arr.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct E {
    pub e: Arc<GoCell<Option<i64>>>,
}

impl E {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.e.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            e: __go_clone_0_0,
        }
    }
}


impl Default for E {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            e: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for E {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.e.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for E {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.e.lock().unwrap().as_ref().cloned() }; let __right = { other.e.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct F {
    pub f: Arc<GoCell<Option<i64>>>,
}

impl F {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.f.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            f: __go_clone_0_0,
        }
    }
}


impl Default for F {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            f: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for F {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.f.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct N(pub Arc<GoCell<Option<[i64; 4]>>>);

impl Default for N {
    fn default() -> Self {
        N(Arc::new(GoCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl N {
    pub fn __go_value_clone(&self) -> Self {
        N(Arc::new(GoCell::new(self.0.lock().unwrap().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for N {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.lock().unwrap().clone();
        let __right = other.0.lock().unwrap().clone();
        __left == __right
    }
}

impl Display for N {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub trait I: std::fmt::Display + Any {
    fn __go_clone_box_i(&self) -> Box<dyn I + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_i(&self, other: &(dyn I + Send + Sync)) -> bool;
    fn quiet(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn I + Send + Sync> {
    fn clone(&self) -> Self {
        I::__go_clone_box_i(self.as_ref())
    }
}

#[derive(Clone, Default)]
pub struct __ptrSlot_T {
    pub get: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<T>>> + Send + Sync>>>>,
    pub set: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> () + Send + Sync>>>>,
}

impl __ptrSlot_T {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.get.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.set.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            get: __go_clone_0_0,
            set: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for __ptrSlot_T {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


impl T {
    pub fn quiet(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("ran".to_string())))
    }

    pub fn value(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("value".to_string())))
    }

    pub fn args(&self, __arg0: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("args".to_string())))
    }

    pub fn far(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.f.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.far()
    }

    pub fn inner(&self) -> Arc<GoCell<Option<String>>> {
        // Forward to embedded type's method
        let embedded = self.e.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.inner()
    }
}

impl I for T {
    fn quiet(&self) -> Arc<GoCell<Option<String>>> {
        T::quiet(self)
    }
    fn __go_clone_box_i(&self) -> Box<dyn I + Send + Sync> {
        Box::new(self.clone()) as Box<dyn I + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &(dyn I + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<T>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct TPtr(pub Arc<GoCell<Option<T>>>);

impl std::fmt::Display for TPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl I for TPtr {
    fn quiet(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_t_quiet(self.0.clone())
    }
    fn __go_clone_box_i(&self) -> Box<dyn I + Send + Sync> {
        Box::new(self.clone()) as Box<dyn I + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_i(&self, other: &(dyn I + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<TPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl E {
    pub fn inner(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("inner".to_string())))
    }
}

impl F {
    pub fn far(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("far".to_string())))
    }
}

impl N {
    pub fn quiet(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("n ran".to_string())))
    }
}

impl I for N {
    fn quiet(&self) -> Arc<GoCell<Option<String>>> {
        N::quiet(self)
    }
    fn __go_clone_box_i(&self) -> Box<dyn I + Send + Sync> {
        Box::new(self.clone()) as Box<dyn I + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &(dyn I + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<N>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct NPtr(pub Arc<GoCell<Option<N>>>);

impl std::fmt::Display for NPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl I for NPtr {
    fn quiet(&self) -> Arc<GoCell<Option<String>>> {
        __go_nil_recv_n_quiet(self.0.clone())
    }
    fn __go_clone_box_i(&self) -> Box<dyn I + Send + Sync> {
        Box::new(self.clone()) as Box<dyn I + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_i(&self, other: &(dyn I + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<NPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn note(i: Arc<GoCell<Option<i64>>>) -> i64 {
    print!("{}{}{}", format!("{}", "note ".to_string()), format!("{}", { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()));
    return { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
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

pub fn nil_arr() -> Arc<GoCell<Option<[i64; 4]>>> {
    print!("{}", format!("{}", "called ".to_string()));
    return Arc::new(GoCell::new(None));
}

pub fn nil_t() -> Arc<GoCell<Option<T>>> {
    print!("{}", format!("{}", "called ".to_string()));
    return Arc::new(GoCell::new(None));
}

pub fn arr() -> Arc<GoCell<Option<[i64; 2]>>> {
    print!("{}", format!("{}", "called ".to_string()));
    Arc::new(GoCell::new(Some([0, 0])))
}

fn main() {
    go_install_panic_exit();
    let mut t: Arc<GoCell<Option<T>>> = Arc::new(GoCell::new(None));
    let mut __cell_t_1 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: t.clone() })));
    let mut p: Arc<GoCell<Option<[i64; 4]>>> = Arc::new(GoCell::new(None));
    let mut n: Arc<GoCell<Option<N>>> = Arc::new(GoCell::new(None));
    let mut pp: Arc<GoCell<Option<__ptrSlot_T>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut i: Arc<GoCell<Option<Box<dyn I + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(TPtr((*__cell_t_1.lock().unwrap().as_ref().unwrap()).v.clone())) as Box<dyn I + Send + Sync>)));
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("call".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*__go_nil_recv_t_quiet({ let __field = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __field }).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("plain".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*__go_nil_recv_t_quiet({ let __field = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __field }).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let i_closure_clone = i.clone(); r#try(
        Arc::new(GoCell::new(Some("iface".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __recv = (*i_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.quiet(); __result }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("args".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*__go_nil_recv_t_args({ let __field = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __field }, Arc::new(GoCell::new(Some(note(Arc::new(GoCell::new(Some(1)))))))).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut f = Arc::new(GoCell::new(Some({ let __recv = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); Arc::new(move || -> Arc<GoCell<Option<String>>> { let __recv_ptr: *mut T = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut T }; unsafe { &mut *__recv_ptr }.quiet() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })));
        println!("{} {}", format!("{}", "made".to_string()), format!("{}", (*{
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("plain value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut f = Arc::new(GoCell::new(Some({ let __recv = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); Arc::new(move || -> Arc<GoCell<Option<String>>> { let __recv_ptr: *mut T = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut T }; unsafe { &mut *__recv_ptr }.quiet() }) as Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> })));
        println!("{} {}", format!("{}", "made".to_string()), format!("{}", (*{
            let __f: Arc<dyn Fn() -> Arc<GoCell<Option<String>>> + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("defer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_1 = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    let __go_call_arg_1_defer_captured = __go_call_arg_1.clone(); __defer_stack.push(Box::new(move || {
        __go_nil_recv_t_quiet(__go_call_arg_1_defer_captured.clone());
    }));
        print!("{}", format!("{}", "deferred ".to_string()));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("defer plain".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut __go_call_arg_2 = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    let __go_call_arg_2_defer_captured = __go_call_arg_2.clone(); __defer_stack.push(Box::new(move || {
        __go_nil_recv_t_quiet(__go_call_arg_2_defer_captured.clone());
    }));
        print!("{}", format!("{}", "deferred ".to_string()));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("go".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __go_call_arg_3 = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    let __go_call_arg_3_thread = __go_call_arg_3.clone(); std::thread::spawn(move || {
    if let Err(__go_goroutine_panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        __go_nil_recv_t_quiet(__go_call_arg_3_thread.clone());
    })) {
        let __go_panic_text = if let Some(__text) = __go_goroutine_panic.downcast_ref::<String>() { __text.clone() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<&'static str>() { __text.to_string() } else if let Some(__text) = __go_goroutine_panic.downcast_ref::<Box<dyn std::any::Any + Send + Sync>>().and_then(|__value| __value.downcast_ref::<String>()) { __text.clone() } else { String::from("goroutine panicked") };
        eprintln!("panic: {}", __go_panic_text);
        std::process::exit(2);
    }
    });
        print!("{}", format!("{}", "went ".to_string()));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("inner".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", (*({ let __v = (*(*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }).inner().lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __recv = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *const T = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const T }; let __result = unsafe { &*__recv_ptr }.inner(); __result }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("inner plain".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __recv = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); let __recv_ptr: *const T = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const T }; let __result = unsafe { &*__recv_ptr }.inner(); __result }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("inner E".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{ let __recv = (*{ let __base = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).e.clone(); let __recv_ptr: *const E = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const E }; let __result = unsafe { &*__recv_ptr }.inner(); __result }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("far".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", (*{
            let __recv = (Arc::new(GoCell::new(Some(T { a: Arc::new(GoCell::new(Some(0))), e: Arc::new(GoCell::new(Some(Default::default()))), f: Default::default(), arr: Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0)))) }))));
            let __recv_ptr: *const T = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const T };
            let __result = unsafe { &*__recv_ptr }.far();
            __result
        }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{
            let __recv = ({ let __v = (*Arc::new(GoCell::new(Some(T { a: Arc::new(GoCell::new(Some(0))), e: Arc::new(GoCell::new(Some(Default::default()))), f: Default::default(), arr: Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0)))) }))).lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __result = __recv.far();
            __result
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("far nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*({ let __v = (*(*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }).far().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("paren".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*__go_nil_recv_t_quiet({ let __field = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __field }).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("double".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let __cell_t_1_closure_clone_closure_clone = __cell_t_1_closure_clone.clone(); let mut q = Arc::new(GoCell::new(Some(__ptrSlot_T {
            get: Arc::new(GoCell::new(Some({ let __cell_t_1_closure_clone_closure_clone_closure_clone = __cell_t_1_closure_clone_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<T>>> {
        return (*__cell_t_1_closure_clone_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<T>>> + Send + Sync> }))),
            set: Arc::new(GoCell::new(Some({ let __cell_t_1_closure_clone_closure_clone_closure_clone = __cell_t_1_closure_clone_closure_clone.clone(); Arc::new(move |__slot_v1: Arc<GoCell<Option<T>>>| {
        { let new_val = __slot_v1.clone(); (*__cell_t_1_closure_clone_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<T>>>) -> () + Send + Sync> }))),
            ..Default::default()
        })));
        println!("{} {}", format!("{}", (*__go_nil_recv_t_quiet({ let __f_holder = (*q.lock().unwrap().as_ref().unwrap()).get.clone(); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<T>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_t_quiet({ let __f_holder = (*q.lock().unwrap().as_ref().unwrap()).get.clone(); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<T>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let pp_closure_clone = pp.clone(); r#try(
        Arc::new(GoCell::new(Some("double nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*__go_nil_recv_t_quiet({ let __f_holder = (*pp_closure_clone.lock().unwrap().as_ref().unwrap()).get.clone(); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<T>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let n_closure_clone = n.clone(); r#try(
        Arc::new(GoCell::new(Some("array type".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", (*__go_nil_recv_n_quiet(n_closure_clone.clone()).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_n_quiet(n_closure_clone.clone()).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("value method".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*({ let __v = (*(*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }).value().lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("addr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut q = { let __field_address = (*(*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_mut().unwrap()).clone(); __field_address };
        println!("{}", format!("{}", { let __nil_result = (*q.lock().unwrap()).is_none(); __nil_result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("method expr".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", (*__go_nil_recv_t_quiet({ let __field = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __field }).lock().unwrap().as_ref().unwrap())), format!("{}", (*__go_nil_recv_t_quiet(({ let __field_address = (*(*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_mut().unwrap()).clone(); __field_address })).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("called".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*__go_nil_recv_t_quiet(nil_t()).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("called args".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*__go_nil_recv_t_args(nil_t(), Arc::new(GoCell::new(Some(note(Arc::new(GoCell::new(Some(2)))))))).lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );

    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((4)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range paren".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((4)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range none".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for _ in { let __v = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }.iter() {
        print!("{}", format!("{}", "x".to_string()));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range blank".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for (__range_index, _) in { let __v = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }.iter().copied().enumerate() {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range blanks".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for _ in { let __v = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }.iter().copied() {
        print!("{}", format!("{}", "b".to_string()));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range values".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for (__range_index, v) in { let __v = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }.iter().copied().enumerate() {
        let i = __range_index as i64;
        print!("{} {}", format!("{}", i), format!("{}", v));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..(4) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range pointer values".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __range_holder = p_closure_clone.clone(); let __range_guard = __range_holder.lock().unwrap(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_else(|| panic!("runtime error: invalid memory address or nil pointer dereference")); std::mem::drop(__range_guard); for (__range_index, v) in __range_values.iter().copied().enumerate() {
        let i = __range_index as i64;
        print!("{} {}", format!("{}", i), format!("{}", v));
    } }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let n_closure_clone = n.clone(); r#try(
        Arc::new(GoCell::new(Some("range defined".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((4)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("range field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((3)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let __cell_t_1_closure_clone = __cell_t_1.clone(); r#try(
        Arc::new(GoCell::new(Some("range deref field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((3)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range call".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((4)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range call pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..(4) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range call field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((3)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range call array".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut k = Arc::new(GoCell::new(Some(9i64)));
    let mut grid: Arc<GoCell<Option<[[i64; 2]; 3]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| std::array::from_fn::<_, 2, _>(|_| 0)))));
    let mut ptrs: Arc<GoCell<Option<Vec<Arc<GoCell<Option<[i64; 2]>>>>>>> = Arc::new(GoCell::new(None));
    let grid_closure_clone = grid.clone(); let k_closure_clone = k.clone(); r#try(
        Arc::new(GoCell::new(Some("range element".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let k_closure_clone = k.clone(); let ptrs_closure_clone = ptrs.clone(); r#try(
        Arc::new(GoCell::new(Some("range slice element".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..(2) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let k_closure_clone = k.clone(); let ptrs_closure_clone = ptrs.clone(); r#try(
        Arc::new(GoCell::new(Some("range slice element deref".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let grid_closure_clone = grid.clone(); let k_closure_clone = k.clone(); r#try(
        Arc::new(GoCell::new(Some("range called element".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut ch = GoChannel::<[i64; 2]>::new_buffered(1 as usize);
    { let __send_chan = &ch; let __send_value = { let __sent = Arc::new(GoCell::new(Some([0, 0]))); let __sent_guard = __sent.lock().unwrap(); __sent_guard.as_ref().cloned().unwrap_or_default() }; __send_chan.send(__send_value); }
    let ch_closure_clone = ch.clone(); r#try(
        Arc::new(GoCell::new(Some("range receive".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<[i64; 2]>>>>>>> = Arc::new(GoCell::new(None));
    let m_closure_clone = m.clone(); r#try(
        Arc::new(GoCell::new(Some("range map".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let mut e: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(3i64) as Box<dyn Any + Send + Sync>)));
    let e_closure_clone = e.clone(); r#try(
        Arc::new(GoCell::new(Some("range assert".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range literal".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("range func literal".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((1)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let ptrs_closure_clone = ptrs.clone(); r#try(
        Arc::new(GoCell::new(Some("range len".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((2)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("range conversion".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        for __range_index in 0..((4)) {
        let i = __range_index as i64;
        print!("{}", format!("{}", i));
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );

    let __cell_t_1_closure_clone = __cell_t_1.clone(); let p_closure_clone = p.clone(); r#try(
        Arc::new(GoCell::new(Some("len".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {} {}", format!("{}", 4usize), format!("{}", 4), format!("{}", ({ let __len = (*(*{ let __base = (*__cell_t_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_ref().unwrap()).len(); __len })), format!("{}", 4usize));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("len call".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", 4));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("len call deref".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __array_ptr = nil_arr(); let __len = (*__array_ptr.lock().unwrap()).as_ref().map(|_| 4usize).unwrap(); __len }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("cap call deref".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __array_ptr = nil_arr(); let __len = (*__array_ptr.lock().unwrap()).as_ref().map(|_| 4usize).unwrap(); __len }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("len call field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", ({ let __len = (*(*nil_t().lock().unwrap().as_ref().unwrap()).arr.lock().unwrap().as_ref().unwrap()).len(); __len })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let grid_closure_clone = grid.clone(); let k_closure_clone = k.clone(); let ptrs_closure_clone = ptrs.clone(); r#try(
        Arc::new(GoCell::new(Some("len element".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {}", format!("{}", { let __seq = { let __seq_holder = grid_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*k_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.len()), format!("{}", 2));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let grid_closure_clone = grid.clone(); let k_closure_clone = k.clone(); r#try(
        Arc::new(GoCell::new(Some("len called element".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", { let __seq = { let __seq_holder = grid_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(note(Arc::new(GoCell::new(Some({ let __arg_holder = k_closure_clone.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))))) as usize].clone() }.len()));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let k_closure_clone = k.clone(); let ptrs_closure_clone = ptrs.clone(); r#try(
        Arc::new(GoCell::new(Some("len called pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", 2));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("len blank".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = { let __array_ptr = nil_arr(); let __len = (*__array_ptr.lock().unwrap()).as_ref().map(|_| 4usize).unwrap(); __len };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn __go_nil_recv_e_inner(e: Arc<GoCell<Option<E>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("inner".to_string())))
}

pub fn __go_nil_recv_f_far(e: Arc<GoCell<Option<F>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("far".to_string())))
}

pub fn __go_nil_recv_n_quiet(n: Arc<GoCell<Option<N>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("n ran".to_string())))
}

pub fn __go_nil_recv_t_args(t: Arc<GoCell<Option<T>>>, __arg1: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("args".to_string())))
}

pub fn __go_nil_recv_t_quiet(t: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("ran".to_string())))
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
    pub v: Arc<GoCell<Option<T>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.v.clone();
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.v.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
