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

// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<block>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<mine>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ptrTo__string>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<again>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<count>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<handle>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<handleOf__int>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<mine>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<pairPtr__string__int>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<pinner>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<ptrTo__string>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<record>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<stats>() {
        format!("{}", v)
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<block>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<mine>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<ptrTo__string>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<again>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<count>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<handle>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<handleOf__int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<mine>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pairPtr__string__int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pinner>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<ptrTo__string>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<record>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<stats>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

// A readers-writer lock: any number of readers, or one writer. A clone is
// the same lock, as a *sync.RWMutex is. As in Go, a writer waiting for the
// lock holds off readers that come after it, and the readers that were
// waiting when a writer unlocks are admitted before the next writer.
#[derive(Clone, Debug, Default)]
pub struct GoRWMutex {
    inner: std::sync::Arc<(std::sync::Mutex<GoRWMutexState>, std::sync::Condvar)>,
}

#[derive(Debug, Default)]
pub struct GoRWMutexState {
    writer: bool,
    readers: usize,
    waiting_writers: usize,
    // A reader that has to wait takes a ticket. A writer's unlock admits
    // every ticket issued so far, and the next writer waits until the
    // admitted readers have taken the lock.
    waiting_readers: usize,
    next_ticket: u64,
    admit_below: u64,
    admitted_waiting: usize,
}

impl GoRWMutex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lock(&self) {
        go_cell_check_none_held("a sync.RWMutex");
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        held.waiting_writers += 1;
        while held.writer || held.readers > 0 || held.admitted_waiting > 0 {
            held = ready.wait(held).unwrap();
        }
        held.waiting_writers -= 1;
        held.writer = true;
    }

    pub fn unlock(&self) {
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if !held.writer {
            panic!("sync: Unlock of unlocked RWMutex");
        }
        held.writer = false;
        held.admit_below = held.next_ticket;
        held.admitted_waiting = held.waiting_readers;
        ready.notify_all();
    }

    pub fn r_lock(&self) {
        go_cell_check_none_held("a sync.RWMutex");
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if !held.writer && held.waiting_writers == 0 {
            held.readers += 1;
            return;
        }
        let ticket = held.next_ticket;
        held.next_ticket += 1;
        held.waiting_readers += 1;
        while held.writer || (held.waiting_writers > 0 && ticket >= held.admit_below) {
            held = ready.wait(held).unwrap();
        }
        held.waiting_readers -= 1;
        if ticket < held.admit_below {
            held.admitted_waiting -= 1;
        }
        held.readers += 1;
    }

    pub fn r_unlock(&self) {
        let (state, ready) = &*self.inner;
        let mut held = state.lock().unwrap();
        if held.readers == 0 {
            panic!("sync: RUnlock of unlocked RWMutex");
        }
        held.readers -= 1;
        if held.readers == 0 {
            ready.notify_all();
        }
    }
}

impl std::fmt::Display for GoRWMutex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RWMutex")
    }
}

#[derive(Clone, Debug)]
struct GoOnce {
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
    m: std::sync::Arc<std::sync::Mutex<()>>,
}

impl GoOnce {
    fn new() -> Self {
        GoOnce {
            done: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            m: std::sync::Arc::new(std::sync::Mutex::new(())),
        }
    }

    // Go's Once: the first caller runs f while it holds m, so no call
    // returns before f has finished, and f counts as done even if it
    // panics.
    fn r#do<F>(&self, mut f: F)
    where
        F: FnMut(),
    {
        if self.done.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let _running = self.m.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if !self.done.load(std::sync::atomic::Ordering::Acquire) {
            struct MarkDone<'a>(&'a std::sync::atomic::AtomicBool);
            impl Drop for MarkDone<'_> {
                fn drop(&mut self) {
                    self.0.store(true, std::sync::atomic::Ordering::Release);
                }
            }
            let _mark = MarkDone(&self.done);
            f();
        }
    }
}

impl Default for GoOnce {
    fn default() -> Self {
        Self::new()
    }
}

// A Locker a sync.Cond waits with.
trait GoCondLocker: Send + Sync {
    fn go_lock(&self);
    fn go_unlock(&self);
}

#[derive(Clone)]
struct GoCondLockerHandle(std::sync::Arc<dyn GoCondLocker>);

impl GoCondLockerHandle {
    fn lock(&self) {
        self.0.go_lock();
    }

    fn unlock(&self) {
        self.0.go_unlock();
    }
}

#[derive(Clone)]
struct GoCond {
    pub l: GoCondLockerHandle,
    // Tickets issued and tickets admitted.
    inner: std::sync::Arc<(std::sync::Mutex<(u64, u64)>, std::sync::Condvar)>,
    is_nil: bool,
}

impl GoCond {
    // A zero sync.Cond, which has no Locker yet.
    fn new() -> Self {
        GoCond::with_locker(GoCondNoLocker)
    }

    fn with_locker<L: GoCondLocker + 'static>(__locker: L) -> Self {
        GoCond {
            l: GoCondLockerHandle(std::sync::Arc::new(__locker)),
            inner: std::sync::Arc::new((std::sync::Mutex::new((0, 0)), std::sync::Condvar::new())),
            is_nil: false,
        }
    }

    // A nil *sync.Cond.
    fn nil() -> Self {
        GoCond { is_nil: true, ..GoCond::new() }
    }

    fn go_is_nil(&self) -> bool {
        self.is_nil
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        if left.is_nil || right.is_nil {
            return left.is_nil && right.is_nil;
        }
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn go_ptr_key(&self) -> usize {
        if self.is_nil { 0 } else { std::sync::Arc::as_ptr(&self.inner) as *const () as usize }
    }

    fn check_nil(&self) {
        if self.is_nil {
            panic!("runtime error: invalid memory address or nil pointer dereference");
        }
    }

    fn wait(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let __ticket = {
            let mut __tickets = __state.lock().unwrap();
            __tickets.0 += 1;
            __tickets.0 - 1
        };
        self.l.unlock();
        go_cell_check_none_held("a sync.Cond");
        {
            let mut __tickets = __state.lock().unwrap();
            while __tickets.1 <= __ticket {
                __tickets = __ready.wait(__tickets).unwrap();
            }
        }
        self.l.lock();
    }

    fn signal(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        if __tickets.1 < __tickets.0 {
            __tickets.1 += 1;
        }
        __ready.notify_all();
    }

    fn broadcast(&self) {
        self.check_nil();
        let (__state, __ready) = &*self.inner;
        let mut __tickets = __state.lock().unwrap();
        __tickets.1 = __tickets.0;
        __ready.notify_all();
    }
}

// A zero sync.Cond has no Locker: Wait on it panics, as on Go's nil L.
struct GoCondNoLocker;

impl GoCondLocker for GoCondNoLocker {
    fn go_lock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }

    fn go_unlock(&self) {
        panic!("runtime error: invalid memory address or nil pointer dereference");
    }
}

impl Default for GoCond {
    fn default() -> Self {
        GoCond::new()
    }
}

impl std::fmt::Debug for GoCond {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Cond")
    }
}

impl GoCondLocker for GoMutex {
    fn go_lock(&self) {
        self.lock();
    }

    fn go_unlock(&self) {
        self.unlock();
    }
}

impl GoCondLocker for GoRWMutex {
    fn go_lock(&self) {
        self.lock();
    }

    fn go_unlock(&self) {
        self.unlock();
    }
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
    if val.is::<Arc<GoCell<Option<block>>>>() { return "*main.block" }
    if val.is::<Arc<GoCell<Option<mine>>>>() { return "*main.mine" }
    if val.is::<Arc<GoCell<Option<ptrTo__string>>>>() { return "*main.ptrTo[string]" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<again>() { return "main.again" }
    if val.is::<count>() { return "main.count" }
    if val.is::<handle>() { return "main.handle" }
    if val.is::<handleOf__int>() { return "main.handleOf[int]" }
    if val.is::<mine>() { return "main.mine" }
    if val.is::<pairPtr__string__int>() { return "main.pairPtr[string,int]" }
    if val.is::<pinner>() { return "main.pinner" }
    if val.is::<ptrTo__string>() { return "main.ptrTo[string]" }
    if val.is::<record>() { return "main.record" }
    if val.is::<stats>() { return "main.stats" }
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

#[derive(Debug, Clone, Default)]
struct GoReflectStructTag {
    raw: Arc<GoCell<Option<String>>>,
}

impl GoReflectStructTag {
    fn get(&self, key: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        let raw = (*self.raw.lock().unwrap().as_ref().unwrap()).clone();
        let key = (*key.lock().unwrap().as_ref().unwrap()).clone();
        Arc::new(GoCell::new(Some(go_reflect_tag_get(&raw, &key))))
    }
}

#[derive(Debug, Clone, Default)]
struct GoReflectField {
    name: Arc<GoCell<Option<String>>>,
    tag: Arc<GoCell<Option<GoReflectStructTag>>>,
}

#[derive(Debug, Clone, Default)]
struct GoReflectType {
    name: Arc<GoCell<Option<String>>>,
    kind: Arc<GoCell<Option<reflect_Kind>>>,
    elem: Arc<GoCell<Option<Box<GoReflectType>>>>,
    fields: Arc<GoCell<Option<Vec<GoReflectField>>>>,
}

impl std::fmt::Display for GoReflectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name.lock().unwrap().as_ref().unwrap())
    }
}

impl PartialEq for GoReflectType {
    fn eq(&self, other: &Self) -> bool {
        *self.name.lock().unwrap() == *other.name.lock().unwrap() &&
            *self.kind.lock().unwrap() == *other.kind.lock().unwrap()
    }
}

impl Eq for GoReflectType {}

impl GoReflectType {
    fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some((*self.name.lock().unwrap().as_ref().unwrap()).clone())))
    }

    fn kind(&self) -> Arc<GoCell<Option<reflect_Kind>>> {
        self.kind.clone()
    }

    fn elem(&self) -> Arc<GoCell<Option<GoReflectType>>> {
        let elem_guard = self.elem.lock().unwrap();
        let elem = elem_guard.as_ref().expect("reflect.Type.Elem requires an element type").as_ref().clone();
        Arc::new(GoCell::new(Some(elem)))
    }

    fn num_field(&self) -> i64 {
        self.fields.lock().unwrap().as_ref().unwrap().len() as i64
    }

    fn field(&self, index: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<GoReflectField>>> {
        let index = *index.lock().unwrap().as_ref().unwrap() as usize;
        Arc::new(GoCell::new(Some(self.fields.lock().unwrap().as_ref().unwrap()[index].clone())))
    }
}

type GoReflectBoolGetter = Box<dyn Fn() -> bool + Send + Sync>;
type GoReflectBoolSetter = Box<dyn FnMut(Arc<GoCell<Option<bool>>>) -> () + Send + Sync>;

#[derive(Clone)]
struct GoReflectValue {
    typ: Arc<GoCell<Option<GoReflectType>>>,
    fields: Arc<GoCell<Option<Vec<GoReflectValue>>>>,
    bool_getter: Arc<GoCell<Option<GoReflectBoolGetter>>>,
    bool_setter: Arc<GoCell<Option<GoReflectBoolSetter>>>,
    unsupported: Option<&'static str>,
}

impl GoReflectValue {
    fn panic_if_unsupported(&self, op: &str) {
        if let Some(message) = self.unsupported {
            panic!("{}: {}", op, message);
        }
    }

    fn elem(&self) -> Arc<GoCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Elem");
        Arc::new(GoCell::new(Some(self.clone())))
    }

    fn r#type(&self) -> Arc<GoCell<Option<GoReflectType>>> {
        self.panic_if_unsupported("reflect.Value.Type");
        self.typ.clone()
    }

    fn kind(&self) -> Arc<GoCell<Option<reflect_Kind>>> {
        self.panic_if_unsupported("reflect.Value.Kind");
        self.typ.lock().unwrap().as_ref().unwrap().kind()
    }

    fn field(&self, index: i64) -> Arc<GoCell<Option<GoReflectValue>>> {
        self.panic_if_unsupported("reflect.Value.Field");
        let index = index as usize;
        Arc::new(GoCell::new(Some(self.fields.lock().unwrap().as_ref().unwrap()[index].clone())))
    }

    fn set<T>(&self, _value: T) {
        self.panic_if_unsupported("reflect.Value.Set");
        panic!("reflect.Value.Set requires typed lowering")
    }

    fn set_bool(&mut self, value: Arc<GoCell<Option<bool>>>) {
        self.panic_if_unsupported("reflect.Value.SetBool");
        let mut setter_guard = self.bool_setter.lock().unwrap();
        let setter = setter_guard.as_mut().expect("reflect.Value.SetBool requires a settable bool field");
        setter(value);
    }

    fn bool(&self) -> bool {
        self.panic_if_unsupported("reflect.Value.Bool");
        let getter_guard = self.bool_getter.lock().unwrap();
        let getter = getter_guard.as_ref().expect("reflect.Value.Bool requires a bool field");
        getter()
    }
}

fn go_reflect_tag_get(raw: &str, key: &str) -> String {
    let prefix = format!("{}:\"", key);
    let Some(start) = raw.find(&prefix) else {
        return String::new();
    };
    let rest = &raw[start + prefix.len()..];
    let mut value = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            value.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            break;
        } else {
            value.push(ch);
        }
    }
    value
}

fn __go_next_external_interface_id() -> usize {
    static NEXT_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
    NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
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
    pub fn load(&self) -> usize {
        panic!("atomic_Uintptr.load bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn store<T0>(&self, _arg0: T0) {
        panic!("atomic_Uintptr.store bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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



#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct reflect_Kind(pub u64);

impl PartialEq<u64> for reflect_Kind {
    fn eq(&self, other: &u64) -> bool {
        self.0 == *other
    }
}

impl PartialEq<reflect_Kind> for u64 {
    fn eq(&self, other: &reflect_Kind) -> bool {
        *self == other.0
    }
}

impl std::ops::BitAnd for reflect_Kind {
    type Output = reflect_Kind;
    fn bitand(self, other: Self) -> reflect_Kind {
        reflect_Kind(self.0 & other.0)
    }
}

impl std::ops::BitOr for reflect_Kind {
    type Output = reflect_Kind;
    fn bitor(self, other: Self) -> reflect_Kind {
        reflect_Kind(self.0 | other.0)
    }
}

impl std::fmt::Display for reflect_Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_Kind>")
    }
}


impl reflect_Kind {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct reflect_Value;

impl std::fmt::Display for reflect_Value {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_Value>")
    }
}


impl reflect_Value {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn pointer(&self) -> usize {
        panic!("reflect_Value.pointer bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct reflect_ValueError;

impl std::fmt::Display for reflect_ValueError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_ValueError>")
    }
}

impl std::error::Error for reflect_ValueError {}


impl reflect_ValueError {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        panic!("reflect_ValueError.error bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_BlockProfileRecord;

impl std::fmt::Display for runtime_BlockProfileRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_BlockProfileRecord>")
    }
}


impl runtime_BlockProfileRecord {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_Cleanup;

impl std::fmt::Display for runtime_Cleanup {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_Cleanup>")
    }
}


impl runtime_Cleanup {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn stop(&self) {
        panic!("runtime_Cleanup.stop bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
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
pub struct runtime_Func;

impl std::fmt::Display for runtime_Func {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_Func>")
    }
}


impl runtime_Func {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        panic!("runtime_Func.name bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_MemProfileRecord;

impl std::fmt::Display for runtime_MemProfileRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_MemProfileRecord>")
    }
}


impl runtime_MemProfileRecord {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn in_use_bytes(&self) -> i64 {
        panic!("runtime_MemProfileRecord.in_use_bytes bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone)]
pub struct runtime_MemStats {
    pub alloc: Arc<GoCell<Option<u64>>>,
}

impl Default for runtime_MemStats {
    fn default() -> Self {
        Self {
            alloc: Arc::new(GoCell::new(Some(0))),
        }
    }
}

impl std::fmt::Display for runtime_MemStats {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_MemStats>")
    }
}


impl runtime_MemStats {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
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
pub struct runtime_Pinner;

impl std::fmt::Display for runtime_Pinner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_Pinner>")
    }
}


impl runtime_Pinner {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn pin<T0>(&self, _arg0: T0) {
        panic!("runtime_Pinner.pin bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn unpin(&self) {
        panic!("runtime_Pinner.unpin bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Default)]
pub struct runtime_StackRecord {
    pub stack0: Arc<GoCell<Option<[usize; 32]>>>,
}

impl std::fmt::Display for runtime_StackRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_StackRecord>")
    }
}


impl runtime_StackRecord {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn stack(&self) -> Arc<GoCell<Option<Vec<usize>>>> {
        panic!("runtime_StackRecord.stack bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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


#[derive(Clone)]
pub struct sync_Locker {
    pub __go_id: usize,
    pub __go_value: Arc<dyn std::any::Any + Send + Sync>,
}

impl sync_Locker {
    pub fn __go_from<T: 'static + Send + Sync>(value: T) -> Self {
        Self { __go_id: __go_next_external_interface_id(), __go_value: Arc::new(value) }
    }
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.__go_value.as_ref().downcast_ref::<T>()
    }
    pub fn lock(&self) {
        panic!("sync_Locker.lock bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn unlock(&self) {
        panic!("sync_Locker.unlock bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}

impl Default for sync_Locker {
    fn default() -> Self {
        Self { __go_id: 0, __go_value: Arc::new(()) }
    }
}

impl std::fmt::Debug for sync_Locker {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<sync_Locker>")
    }
}

impl std::fmt::Display for sync_Locker {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<sync_Locker>")
    }
}

impl PartialEq for sync_Locker {
    fn eq(&self, other: &Self) -> bool {
        self.__go_id == other.__go_id
    }
}

impl Eq for sync_Locker {}

impl PartialOrd for sync_Locker {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for sync_Locker {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.__go_id.cmp(&other.__go_id)
    }
}


#[derive(Clone, Debug, PartialEq)]
pub enum GoSyncMapKey {
    Nil,
    Str(String),
    Int(&'static str, i128),
    Float(&'static str, f64),
    Bool(bool),
    Addr(usize),
    Other(&'static str, String),
}

impl Eq for GoSyncMapKey {}

impl std::hash::Hash for GoSyncMapKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            GoSyncMapKey::Nil => 0u8.hash(state),
            GoSyncMapKey::Str(value) => { 1u8.hash(state); value.hash(state) }
            GoSyncMapKey::Int(kind, value) => { 2u8.hash(state); kind.hash(state); value.hash(state) }
            // -0 and +0 are one key.
            GoSyncMapKey::Float(kind, value) => { 3u8.hash(state); kind.hash(state); (if *value == 0.0 { 0.0f64 } else { *value }).to_bits().hash(state) }
            GoSyncMapKey::Bool(value) => { 4u8.hash(state); value.hash(state) }
            GoSyncMapKey::Addr(value) => { 5u8.hash(state); value.hash(state) }
            GoSyncMapKey::Other(kind, value) => { 6u8.hash(state); kind.hash(state); value.hash(state) }
        }
    }
}

/// The key of a string, number or bool, by its Rust type and value.
fn go_sync_map_known_key(value: &dyn Any) -> Option<GoSyncMapKey> {
    macro_rules! ints {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() { return Some(GoSyncMapKey::Int(stringify!($t), *v as i128)); })*
        };
    }
    ints!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
    if let Some(v) = value.downcast_ref::<f64>() { return Some(GoSyncMapKey::Float("f64", *v)); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(GoSyncMapKey::Float("f32", *v as f64)); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(GoSyncMapKey::Str(v.clone())); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(GoSyncMapKey::Bool(*v)); }
    None
}

fn go_sync_map_key<K: Any + std::fmt::Debug>(key: &K) -> GoSyncMapKey {
    let any: &dyn Any = key;
    if let Some(handle) = any.downcast_ref::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>() {
        return match handle.lock().unwrap().as_ref() {
            None => GoSyncMapKey::Nil,
            Some(inner) => go_sync_map_known_key(&**inner).unwrap_or_else(|| GoSyncMapKey::Addr(&**inner as *const (dyn Any + Send + Sync) as *const () as usize)),
        };
    }
    go_sync_map_known_key(any).unwrap_or_else(|| GoSyncMapKey::Other(std::any::type_name::<K>(), format!("{:?}", key)))
}

/// A copy of a boxed string, number or bool, and the function that copies it.
fn go_sync_map_known_clone(value: &(dyn Any + Send + Sync)) -> Option<(Box<dyn Any + Send + Sync>, fn(&(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync>)> {
    macro_rules! known {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() {
                return Some((Box::new(v.clone()) as Box<dyn Any + Send + Sync>, |stored| Box::new(stored.downcast_ref::<$t>().unwrap().clone()) as Box<dyn Any + Send + Sync>));
            })*
        };
    }
    known!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, String, bool);
    None
}

pub enum GoSyncMapSlot {
    Nil,
    Owned(Box<dyn Any + Send + Sync>, fn(&(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync>),
    Shared(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>),
}

impl GoSyncMapSlot {
    fn new<V: Any + Clone + Send + Sync>(value: V) -> Self {
        let any: &dyn Any = &value;
        if let Some(handle) = any.downcast_ref::<Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>() {
            let guard = handle.lock().unwrap();
            let copy = match guard.as_ref() {
                None => return GoSyncMapSlot::Nil,
                Some(inner) => go_sync_map_known_clone(&**inner),
            };
            drop(guard);
            return match copy {
                Some((copy, clone)) => GoSyncMapSlot::Owned(copy, clone),
                None => GoSyncMapSlot::Shared(handle.clone()),
            };
        }
        GoSyncMapSlot::Owned(Box::new(value), |stored| Box::new(stored.downcast_ref::<V>().unwrap().clone()) as Box<dyn Any + Send + Sync>)
    }

    /// A new interface value holding a copy of the slot's value.
    fn handle(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        match self {
            GoSyncMapSlot::Nil => Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)),
            GoSyncMapSlot::Owned(value, clone) => Arc::new(GoCell::new(Some::<Box<dyn Any + Send + Sync>>(clone(&**value)))),
            GoSyncMapSlot::Shared(handle) => handle.clone(),
        }
    }

    /// Whether the slot holds a value equal to old, as == on interfaces.
    fn holds<O: Any + std::fmt::Debug>(&self, old: &O) -> bool {
        let have = match self {
            GoSyncMapSlot::Nil => GoSyncMapKey::Nil,
            GoSyncMapSlot::Shared(handle) => go_sync_map_key(handle),
            GoSyncMapSlot::Owned(value, _) => match go_sync_map_known_key(&**value) {
                Some(key) => key,
                None => match value.downcast_ref::<O>() {
                    Some(stored) => GoSyncMapKey::Other(std::any::type_name::<O>(), format!("{:?}", stored)),
                    None => return false,
                },
            },
        };
        have == go_sync_map_key(old)
    }
}

pub struct GoSyncMapEntry {
    key: GoSyncMapSlot,
    value: GoSyncMapSlot,
}

#[derive(Clone)]
pub struct sync_Map {
    __go_entries: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<GoSyncMapKey, GoSyncMapEntry>>>,
}

impl Default for sync_Map {
    fn default() -> Self {
        sync_Map { __go_entries: std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())) }
    }
}

impl std::fmt::Debug for sync_Map {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "sync_Map")
    }
}

impl std::fmt::Display for sync_Map {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<sync_Map>")
    }
}

impl PartialEq for sync_Map {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.__go_entries, &other.__go_entries)
    }
}

impl Eq for sync_Map {}

impl PartialOrd for sync_Map {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for sync_Map {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (std::sync::Arc::as_ptr(&self.__go_entries) as *const () as usize).cmp(&(std::sync::Arc::as_ptr(&other.__go_entries) as *const () as usize))
    }
}

impl sync_Map {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    pub fn load<K: Any + Clone + std::fmt::Debug + Send + Sync>(&self, key: K) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) {
        match self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(&go_sync_map_key(&key)) {
            Some(entry) => (entry.value.handle(), true),
            None => (Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), false),
        }
    }

    pub fn store<K: Any + Clone + std::fmt::Debug + Send + Sync, V: Any + Clone + Send + Sync>(&self, key: K, value: V) {
        let map_key = go_sync_map_key(&key);
        self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(map_key, GoSyncMapEntry { key: GoSyncMapSlot::new(key), value: GoSyncMapSlot::new(value) });
    }

    pub fn load_or_store<K: Any + Clone + std::fmt::Debug + Send + Sync, V: Any + Clone + Send + Sync>(&self, key: K, value: V) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) {
        let map_key = go_sync_map_key(&key);
        let mut entries = self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(entry) = entries.get(&map_key) {
            return (entry.value.handle(), true);
        }
        let entry = GoSyncMapEntry { key: GoSyncMapSlot::new(key), value: GoSyncMapSlot::new(value) };
        let actual = entry.value.handle();
        entries.insert(map_key, entry);
        (actual, false)
    }

    pub fn load_and_delete<K: Any + Clone + std::fmt::Debug + Send + Sync>(&self, key: K) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) {
        match self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).remove(&go_sync_map_key(&key)) {
            Some(entry) => (entry.value.handle(), true),
            None => (Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), false),
        }
    }

    pub fn delete<K: Any + Clone + std::fmt::Debug + Send + Sync>(&self, key: K) {
        self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).remove(&go_sync_map_key(&key));
    }

    pub fn swap<K: Any + Clone + std::fmt::Debug + Send + Sync, V: Any + Clone + Send + Sync>(&self, key: K, value: V) -> (Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, bool) {
        let map_key = go_sync_map_key(&key);
        let previous = self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(map_key, GoSyncMapEntry { key: GoSyncMapSlot::new(key), value: GoSyncMapSlot::new(value) });
        match previous {
            Some(entry) => (entry.value.handle(), true),
            None => (Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)), false),
        }
    }

    pub fn compare_and_swap<K: Any + Clone + std::fmt::Debug + Send + Sync, O: Any + std::fmt::Debug, V: Any + Clone + Send + Sync>(&self, key: K, old: O, new: V) -> bool {
        let mut entries = self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match entries.get_mut(&go_sync_map_key(&key)) {
            Some(entry) if entry.value.holds(&old) => {
                entry.value = GoSyncMapSlot::new(new);
                true
            }
            _ => false,
        }
    }

    pub fn compare_and_delete<K: Any + Clone + std::fmt::Debug + Send + Sync, O: Any + std::fmt::Debug>(&self, key: K, old: O) -> bool {
        let map_key = go_sync_map_key(&key);
        let mut entries = self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let matches = entries.get(&map_key).is_some_and(|entry| entry.value.holds(&old));
        if matches {
            entries.remove(&map_key);
        }
        matches
    }

    /// Calls f on a snapshot of the entries, so f may change the map.
    pub fn range(&self, f: Arc<GoCell<Option<std::sync::Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool + Send + Sync>>>>) {
        let entries: Vec<(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>)> = self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).values().map(|entry| (entry.key.handle(), entry.value.handle())).collect();
        for (key, value) in entries {
            let call = f.lock().unwrap().as_ref().expect("call of nil function").clone();
            if !call(key, value) {
                break;
            }
        }
    }

    pub fn clear(&self) {
        self.__go_entries.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clear();
    }
}

#[derive(Clone, Default)]
pub struct sync_Pool {
    pub new: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>>>>,
}

impl std::fmt::Display for sync_Pool {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<sync_Pool>")
    }
}


impl sync_Pool {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn get(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        let __new = self.new.lock().unwrap().clone();
        match __new {
            Some(__new) => __new(),
            None => Arc::new(GoCell::new(None)),
        }
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct unique_Handle;

impl std::fmt::Display for unique_Handle {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<unique_Handle>")
    }
}


impl unique_Handle {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct unique_Handle<String>;

impl std::fmt::Display for unique_Handle<String> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<unique_Handle<String>>")
    }
}


impl unique_Handle<String> {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn value(&self) -> Arc<GoCell<Option<String>>> {
        panic!("unique_Handle<String>.value bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct unique_Handle<i64>;

impl std::fmt::Display for unique_Handle<i64> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<unique_Handle<i64>>")
    }
}


impl unique_Handle<i64> {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn value(&self) -> i64 {
        panic!("unique_Handle<i64>.value bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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

    pub fn func_for_p_c<T0>(_arg0: T0) -> Arc<GoCell<Option<runtime_Func>>> {
        panic!("func_for_p_c bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn read_mem_stats<T0>(_arg0: T0) {
        panic!("read_mem_stats bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub mod unique {
    use super::*;
    pub fn make<T>(_arg0: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<unique_Handle<T>>>> {
        panic!("make bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Clone, Default)]
pub struct mine(pub GoMutex);

impl Display for mine {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct again(pub Arc<GoCell<Option<mine>>>);

impl Display for again {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct rw(pub GoRWMutex);

impl Display for rw {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct wg(pub WaitGroup);

impl Display for wg {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct once(pub GoOnce);

impl Display for once {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct pool(pub Arc<GoCell<Option<sync_Pool>>>);

impl Display for pool {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct smap(pub Arc<GoCell<Option<sync_Map>>>);

impl Display for smap {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct cond(pub GoCond);

impl Display for cond {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct locker(pub Arc<GoCell<Option<sync_Locker>>>);


#[derive(Clone, Default)]
pub struct count(pub Arc<GoCell<Option<atomic_Int64>>>);

impl Display for count {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct c32(pub Arc<GoCell<Option<atomic_Int32>>>);

impl Display for c32 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct u32(pub Arc<GoCell<Option<atomic_Uint32>>>);

impl Display for u32 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct u64(pub Arc<GoCell<Option<atomic_Uint64>>>);

impl Display for u64 {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct uptr(pub Arc<GoCell<Option<atomic_Uintptr>>>);

impl Display for uptr {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct flag(pub Arc<GoCell<Option<atomic_Bool>>>);

impl Display for flag {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct val(pub Arc<GoCell<Option<atomic_Value>>>);

impl Display for val {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct intPtr(pub Arc<GoCell<Option<GoAtomicPointer<i64>>>>);


#[derive(Clone, Default)]
pub struct ptrTo__string(pub Arc<GoCell<Option<GoAtomicPointer<String>>>>);


#[derive(Clone, Default)]
pub struct pairPtr__string__int(pub Arc<GoCell<Option<GoAtomicPointer<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>);


#[derive(Debug, Clone, Default)]
pub struct handle(pub Arc<GoCell<Option<unique_Handle<String>>>>);


#[derive(Debug, Clone, Default)]
pub struct handleOf__int(pub Arc<GoCell<Option<unique_Handle<i64>>>>);


#[derive(Debug, Clone, Default)]
pub struct stats(pub Arc<GoCell<Option<runtime_MemStats>>>);

impl Display for stats {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct frame(pub Arc<GoCell<Option<runtime_Frame>>>);

impl Display for frame {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct frames(pub Arc<GoCell<Option<runtime_Frames>>>);

impl Display for frames {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Debug, Clone, Default)]
pub struct r#fn(pub Arc<GoCell<Option<runtime_Func>>>);

impl Display for r#fn {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Debug, Clone, Default)]
pub struct record(pub Arc<GoCell<Option<runtime_StackRecord>>>);

impl Display for record {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct block(pub Arc<GoCell<Option<runtime_BlockProfileRecord>>>);

impl Display for block {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Debug, Clone, Default)]
pub struct memrec(pub Arc<GoCell<Option<runtime_MemProfileRecord>>>);

impl Display for memrec {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct nilErr(pub Arc<GoCell<Option<runtime_PanicNilError>>>);

impl Display for nilErr {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct taErr(pub Arc<GoCell<Option<runtime_TypeAssertionError>>>);

impl Display for taErr {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct pinner(pub Arc<GoCell<Option<runtime_Pinner>>>);

impl Display for pinner {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Debug, Clone, Default)]
pub struct cleanup(pub Arc<GoCell<Option<runtime_Cleanup>>>);

impl Display for cleanup {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lock().unwrap().as_ref().unwrap())
    }
}


#[derive(Clone, Default)]
pub struct rterr(pub Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>);


#[derive(Clone)]
pub struct guarded {
    pub mine: Arc<GoCell<Option<mine>>>,
    pub n: Arc<GoCell<Option<i64>>>,
    pub total: Arc<GoCell<Option<count>>>,
    pub sets: Arc<GoCell<Option<[again; 2]>>>,
}

impl guarded {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.mine.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.total.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_3_0 = { let __guard = self.sets.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.each_ref().map(|__go_elem| __go_elem.__go_value_clone())))) };
        Self {
            mine: __go_clone_0_0,
            n: __go_clone_1_0,
            total: __go_clone_2_0,
            sets: __go_clone_3_0,
        }
    }
}


impl Default for guarded {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| again::default()))));
        Self {
            mine: __go_default_0_0,
            n: __go_default_1_0,
            total: __go_default_2_0,
            sets: __go_default_3_0,
        }
    }
}

impl std::fmt::Display for guarded {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.mine.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.total.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", format_slice(&self.sets));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn stack(&self) -> Arc<GoCell<Option<Vec<usize>>>>;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

impl mine {
    pub fn lock(&self) {
        if let Some(mut m) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        let __mutex_guard_source_1045 = Arc::new(GoCell::new(Some(GoMutex::default()))).clone(); let __mutex_guard_1045 = __mutex_guard_source_1045.guard();
        } else {
        let __mutex_guard_source_1045 = Arc::new(GoCell::new(Some(GoMutex::default()))).clone(); let __mutex_guard_1045 = __mutex_guard_source_1045.guard();
        }
    }

    pub fn unlock(&self) {
        if let Some(mut m) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        Arc::new(GoCell::new(Some(GoMutex::default()))).unlock();
        } else {
        Arc::new(GoCell::new(Some(GoMutex::default()))).unlock();
        }
    }
}

impl locker for mine {
    fn lock(&self) {
        mine::lock(self)
    }
    fn unlock(&self) {
        mine::unlock(self)
    }
    fn __go_clone_box_locker(&self) -> Box<dyn locker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn locker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_locker(&self, other: &(dyn locker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<mine>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct minePtr(pub Arc<GoCell<Option<mine>>>);

impl std::fmt::Display for minePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl locker for minePtr {
    fn lock(&self) {
        let __recv_ptr = go_hint_receiver(&self.0);
        let __recv = unsafe { &*__recv_ptr };
        mine::lock(__recv)
    }
    fn unlock(&self) {
        let __recv_ptr = go_hint_receiver(&self.0);
        let __recv = unsafe { &*__recv_ptr };
        mine::unlock(__recv)
    }
    fn __go_clone_box_locker(&self) -> Box<dyn locker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn locker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_locker(&self, other: &(dyn locker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<minePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl count {
    pub fn up(&self) -> i64 {
        if let Some(mut c) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        return {
            let __recv = Arc::new(GoCell::new(Some(atomic_Int64::default())));
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).add(
                1 as i64,
            );
            __result
        };
        } else {
        {
            let __recv = Arc::new(GoCell::new(Some(atomic_Int64::default())));
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).add(
                1 as i64,
            );
            __result
        }
        }
    }
}

impl ptrTo__string {
    pub fn get(&self) -> Arc<GoCell<Option<String>>> {
    let mut t: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));

        if let Some(mut p) = go_take_receiver_handle::<Self>(self as *const Self as usize) {
        return Arc::new(GoCell::new(Some({ let __ptr_handle = {
    let __recv = Arc::new(GoCell::new(Some(GoAtomicPointer<String>::default())));
    let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
    __result
}; let __ptr_value = __ptr_handle.borrow(); __ptr_value.as_ref().unwrap().clone() })));
        } else {
        Arc::new(GoCell::new(Some({ let __ptr_handle = {
    let __recv = Arc::new(GoCell::new(Some(GoAtomicPointer<String>::default())));
    let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
    __result
}; let __ptr_value = __ptr_handle.borrow(); __ptr_value.as_ref().unwrap().clone() })))
        }
    }
}

impl block {
}

impl AnonymousInterface1 for block {
    fn stack(&self) -> Arc<GoCell<Option<Vec<usize>>>> {
        block::stack(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<block>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct blockPtr(pub Arc<GoCell<Option<block>>>);

impl std::fmt::Display for blockPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for blockPtr {
    fn stack(&self) -> Arc<GoCell<Option<Vec<usize>>>> {
        let __recv_ptr: *const block = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const block };
        let __recv = unsafe { &*__recv_ptr };
        block::stack(__recv)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<blockPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl guarded {
    pub fn lock(&self) {
        // Forward to embedded type's method
        let embedded = self.mine.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.lock()
    }

    pub fn unlock(&self) {
        // Forward to embedded type's method
        let embedded = self.mine.clone();
        let __recv_ptr = go_hint_receiver(&embedded);
        let embedded_ref = unsafe { &*__recv_ptr };
        embedded_ref.unlock()
    }
}

impl locker for guarded {
    fn lock(&self) {
        guarded::lock(self)
    }
    fn unlock(&self) {
        guarded::unlock(self)
    }
    fn __go_clone_box_locker(&self) -> Box<dyn locker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn locker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_locker(&self, other: &(dyn locker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<guarded>() {
            false
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct guardedPtr(pub Arc<GoCell<Option<guarded>>>);

impl std::fmt::Display for guardedPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl locker for guardedPtr {
    fn lock(&self) {
        let __recv_ptr: *const guarded = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const guarded };
        let __recv = unsafe { &*__recv_ptr };
        guarded::lock(__recv)
    }
    fn unlock(&self) {
        let __recv_ptr: *const guarded = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const guarded };
        let __recv = unsafe { &*__recv_ptr };
        guarded::unlock(__recv)
    }
    fn __go_clone_box_locker(&self) -> Box<dyn locker + Send + Sync> {
        Box::new(self.clone()) as Box<dyn locker + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_locker(&self, other: &(dyn locker + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<guardedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn get(s: Arc<GoCell<Option<stats>>>) -> u64 {
    return (*(*s.lock().unwrap().as_ref().unwrap()).alloc.lock().unwrap().as_ref().unwrap());
}

pub fn new_frame() -> Arc<GoCell<Option<frame>>> {
    Arc::new(GoCell::new(Some(frame { file: Arc::new(GoCell::new(Some("f.go".to_string()))), line: Arc::new(GoCell::new(Some(3))), ..Default::default() })))
}

pub fn new_block() -> Arc<GoCell<Option<block>>> {
    Arc::new(GoCell::new(Some(block { count: Arc::new(GoCell::new(Some(2 as i64))), stack_record: Arc::new(GoCell::new(Some(runtime_StackRecord { stack0: Arc::new(GoCell::new(Some([7 as usize, 8 as usize, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))), ..Default::default() }))), ..Default::default() })))
}

pub fn r#try(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            println!("{} {}", format!("{}", "panic:".to_string()), format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));;
        }
    }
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

fn main() {
    go_install_panic_exit();
    let mut m = Arc::new(GoCell::new(Some(mine::default())));
    let __mutex_guard_source_1711 = Arc::new(GoCell::new(Some(GoMutex::default()))).clone(); let __mutex_guard_1711 = __mutex_guard_source_1711.guard();
    println!("{} {} {}", format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoMutex::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).try_lock();
        __result
    }), format!("{}", { let __tmp_x = { let __v = (*m.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; let __tmp_y = mine::default(); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = mine(Arc::new(GoCell::new(Some(GoMutex { ..Default::default() })))); let __tmp_y = mine::default(); __tmp_x == __tmp_y }));
    { let __recv = m.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.unlock(); __result };
    println!("{} {} {}", format!("{}", { let __tmp_x = { let __v = (*m.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; let __tmp_y = mine::default(); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = (*{ let __v = (*m.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }.lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = GoMutex { ..Default::default() }; __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = again(Arc::new(GoCell::new(Some({ let __v = (*m.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })))); let __tmp_y = again::default(); __tmp_x == __tmp_y }));
    let mut a = Arc::new(GoCell::new(Some(again::default())));
    {
        let __recv = Arc::new(GoCell::new(Some(mine::default())));
        let __recv_ptr: *const mine = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const mine };
        let __result = unsafe { &*__recv_ptr }.lock();
        __result
    };
    println!("{}", format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoMutex::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).try_lock();
        __result
    }));

    let mut g: Arc<GoCell<Option<guarded>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut w: Arc<GoCell<Option<wg>>> = Arc::new(GoCell::new(Some(Default::default())));
    for _ in 0..((8) as i64) {
        let g_closure_clone = g.clone(); {
            let __recv = { let __layout_source = w.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(WaitGroup { no_copy: __layout_value.no_copy.clone(), state: __layout_value.state.clone(), sema: __layout_value.sema.clone() }))), None => Arc::new(GoCell::new(None::<WaitGroup>)) } };
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).go(
                Arc::new(GoCell::new(Some(Arc::new(move || {
        for _ in 0..((100) as i64) {
        { let __recv = g_closure_clone.clone(); let __recv_ptr: *const guarded = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const guarded }; let __result = unsafe { &*__recv_ptr }.lock(); __result };
        { let __target = (*g_closure_clone.lock().unwrap().as_ref().unwrap()).n.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
        { let __recv = g_closure_clone.clone(); let __recv_ptr: *const guarded = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const guarded }; let __result = unsafe { &*__recv_ptr }.unlock(); __result };
        { let __recv = (*g_closure_clone.lock().unwrap().as_ref().unwrap()).total.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.up(); __result };
        { let __mutex = Arc::new(GoCell::new(Some(GoMutex::default()))).clone(); __mutex.lock(); }
        Arc::new(GoCell::new(Some(GoMutex::default()))).unlock();
    }
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
            );
            __result
        };
    }
    {
        let __recv = { let __layout_source = w.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(WaitGroup { no_copy: __layout_value.no_copy.clone(), state: __layout_value.state.clone(), sema: __layout_value.sema.clone() }))), None => Arc::new(GoCell::new(None::<WaitGroup>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).wait();
        __result
    };
    { let __go_print_arg_1 = {
    let __recv = Arc::new(GoCell::new(Some(atomic_Int64::default())));
    let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
    __result
}; let __go_print_arg_2 = Arc::new(GoCell::new(Some(std::mem::size_of::<mine>()))); let __go_print_value = println!("{} {} {}", format!("{}", (*{ let __field = (*g.lock().unwrap().as_ref().unwrap()).n.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", __go_print_arg_1), format!("{}", { let __v = (*__go_print_arg_2.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };

    let mut l: Arc<GoCell<Option<sync_Locker>>> = Arc::new(GoCell::new(Some(sync_Locker::__go_from({ let __field_address = (*g.lock().unwrap().as_ref().unwrap()).mine.clone(); __field_address }))));
    (*l.lock().unwrap().as_ref().unwrap()).lock();
    let mut ll: Arc<GoCell<Option<Box<dyn locker + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = l.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn locker + Send + Sync>)));
    { let __recv = (*ll.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.unlock(); __result };
    println!("{}", format!("{}", {
        let __recv = { let __layout_source = Arc::new(GoCell::new(Some(rw::default()))); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(GoRWMutex { w: __layout_value.w.clone(), writer_sem: __layout_value.writer_sem.clone(), reader_sem: __layout_value.reader_sem.clone(), reader_count: __layout_value.reader_count.clone(), reader_wait: __layout_value.reader_wait.clone() }))), None => Arc::new(GoCell::new(None::<GoRWMutex>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).try_r_lock();
        __result
    }));

    let mut o: Arc<GoCell<Option<once>>> = Arc::new(GoCell::new(Some(Default::default())));
    for _ in 0..((3) as i64) {
        { let __once = Arc::new(GoCell::new(Some(GoOnce::default()))).clone(); __once.r#do(|| {
        println!("{}", format!("{}", "once".to_string()));
    }); };
    }
    let mut p = Arc::new(GoCell::new(Some(pool { new: Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Box::new("new".to_string()) as Box<dyn Any + Send + Sync>)))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>))), ..Default::default() })));
    println!("{} {} {}", format!("{}", { let __text = match ({
        let __recv = { let __layout_source = p.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(sync_Pool { no_copy: __layout_value.no_copy.clone(), local: __layout_value.local.clone(), local_size: __layout_value.local_size.clone(), victim: __layout_value.victim.clone(), victim_size: __layout_value.victim_size.clone(), new: __layout_value.new.clone() }))), None => Arc::new(GoCell::new(None::<sync_Pool>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).get();
        __result
    }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __f_holder = (*p.lock().unwrap().as_ref().unwrap()).new.clone(); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __nil_target = pool::default().new.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }));
    { let new_val = Arc::new(move || -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        Arc::new(GoCell::new(Some(Box::new("newer".to_string()) as Box<dyn Any + Send + Sync>)))
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync>; *(*p.lock().unwrap().as_ref().unwrap()).new.lock().unwrap() = Some(new_val); };
    println!("{} {}", format!("{}", { let __text = match ({
        let __recv = { let __layout_source = p.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(sync_Pool { no_copy: __layout_value.no_copy.clone(), local: __layout_value.local.clone(), local_size: __layout_value.local_size.clone(), victim: __layout_value.victim.clone(), victim_size: __layout_value.victim_size.clone(), new: __layout_value.new.clone() }))), None => Arc::new(GoCell::new(None::<sync_Pool>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).get();
        __result
    }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __text = match ({ let __f_holder = (*{ let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }.lock().unwrap().as_ref().unwrap()).new.clone(); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
    let mut s: Arc<GoCell<Option<smap>>> = Arc::new(GoCell::new(Some(Default::default())));
    {
        let __recv = Arc::new(GoCell::new(Some(sync_Map::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            (1 as i64),
            "one".to_string(),
        );
        __result
    };
    let (mut __go_mv_1_0, mut __go_mv_1_1) = {
        let __recv = Arc::new(GoCell::new(Some(sync_Map::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load(
            (1 as i64),
        );
        __result
    };
    println!("{} {}", format!("{}", { let __text = match __go_mv_1_0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", __go_mv_1_1));
    let mut c = Arc::new(GoCell::new(Some(cond { l: GoMutex::new(), ..Default::default() })));
    (*(*c.lock().unwrap().as_ref().unwrap()).l.lock().unwrap().as_ref().unwrap()).lock();
    {
        let __recv = { let __layout_source = c.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(GoCond { no_copy: __layout_value.no_copy.clone(), l: __layout_value.l.clone(), notify: __layout_value.notify.clone(), checker: __layout_value.checker.clone() }))), None => Arc::new(GoCell::new(None::<GoCond>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).signal();
        __result
    };
    (*(*c.lock().unwrap().as_ref().unwrap()).l.lock().unwrap().as_ref().unwrap()).unlock();

    let mut i: Arc<GoCell<Option<c32>>> = Arc::new(GoCell::new(Some(Default::default())));let mut u: Arc<GoCell<Option<u32>>> = Arc::new(GoCell::new(Some(Default::default())));let mut uu: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some(Default::default())));let mut up: Arc<GoCell<Option<uptr>>> = Arc::new(GoCell::new(Some(Default::default())));let mut b: Arc<GoCell<Option<flag>>> = Arc::new(GoCell::new(Some(Default::default())));let mut v: Arc<GoCell<Option<val>>> = Arc::new(GoCell::new(Some(Default::default())));let mut ip: Arc<GoCell<Option<intPtr>>> = Arc::new(GoCell::new(Some(Default::default())));let mut sp: Arc<GoCell<Option<ptrTo__string>>> = Arc::new(GoCell::new(Some(Default::default())));let mut mp: Arc<GoCell<Option<pairPtr__string__int>>> = Arc::new(GoCell::new(Some(Default::default())));let mut num = Arc::new(GoCell::new(Some(5i64)));let mut str = Arc::new(GoCell::new(Some("s".to_string())));
    {
        let __recv = Arc::new(GoCell::new(Some(atomic_Int32::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            -4 as i32,
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(atomic_Uint32::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            4 as u32,
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(atomic_Uint64::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            ((1 as u64) << (40 as u64)) as u64,
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(atomic_Uintptr::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            9 as usize,
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(atomic_Bool::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            true,
        );
        __result
    };
    {
        let __recv = { let __layout_source = v.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(atomic_Value { v: __layout_value.v.clone() }))), None => Arc::new(GoCell::new(None::<atomic_Value>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            Arc::new(GoCell::new(Some(Box::new("v".to_string()) as Box<dyn Any + Send + Sync>))),
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(GoAtomicPointer<i64>::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            GoPtr::local(num.clone()),
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(GoAtomicPointer<String>::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            GoPtr::local(str.clone()),
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(GoAtomicPointer<BTreeMap<String, Arc<GoCell<Option<i64>>>>>::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).store(
            GoPtr::local(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1i64))))]))))),
        );
        __result
    };
    println!("{} {} {} {} {} {} {} {} {}", format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(atomic_Int32::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(atomic_Uint32::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(atomic_Uint64::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(atomic_Uintptr::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
        __result
    }), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(atomic_Bool::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
        __result
    }), format!("{}", { let __text = match (go_any_handle_copy(&{
        let __recv = { let __layout_source = v.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(atomic_Value { v: __layout_value.v.clone() }))), None => Arc::new(GoCell::new(None::<atomic_Value>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
        __result
    })).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", { let __ptr_handle = {
    let __recv = Arc::new(GoCell::new(Some(GoAtomicPointer<i64>::default())));
    let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
    __result
}; let __ptr_value = __ptr_handle.borrow(); __ptr_value.as_ref().unwrap().clone() }), format!("{}", (*{ let __recv = sp.clone(); let __recv_ptr = go_hint_receiver(&__recv); let __result = unsafe { &*__recv_ptr }.get(); __result }.lock().unwrap().as_ref().unwrap())), format!("{}", format_map(&{
    let __recv = Arc::new(GoCell::new(Some(GoAtomicPointer<BTreeMap<String, Arc<GoCell<Option<i64>>>>>::default())));
    let __result = (*__recv.lock().unwrap().as_mut().unwrap()).load();
    __result
}.clone())));

    let (mut h, mut k) = ({ let __tuple_value = Arc::new(GoCell::new(Some({ let __go_converted = { let __go_converted_cell = unique::make("x".to_string()); let __go_converted_value = (*__go_converted_cell.lock().unwrap().as_ref().unwrap()).clone(); __go_converted_value }; handle { value: __go_converted.value, ..Default::default() } }))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some({ let __go_converted = { let __go_converted_cell = unique::make(3); let __go_converted_value = (*__go_converted_cell.lock().unwrap().as_ref().unwrap()).clone(); __go_converted_value }; handleOf__int { value: __go_converted.value, ..Default::default() } }))); __tuple_value });
    println!("{} {} {}", format!("{}", { let __tmp_x = ({ let __v = (*h.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }); let __tmp_y = (*Arc::new(GoCell::new(Some({ let __go_converted = { let __go_converted_cell = unique::make("x".to_string()); let __go_converted_value = (*__go_converted_cell.lock().unwrap().as_ref().unwrap()).clone(); __go_converted_value }; handle { value: __go_converted.value, ..Default::default() } }))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }), format!("{}", (*{
        let __recv = { let __v = (*h.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).value();
        __result
    }.lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __recv = { let __v = (*k.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).value();
        __result
    }));

    let mut ms: Arc<GoCell<Option<stats>>> = Arc::new(GoCell::new(Some(Default::default())));
    runtime::read_mem_stats({ let __layout_source = ms.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(runtime_MemStats { alloc: __layout_value.alloc.clone(), total_alloc: __layout_value.total_alloc.clone(), sys: __layout_value.sys.clone(), lookups: __layout_value.lookups.clone(), mallocs: __layout_value.mallocs.clone(), frees: __layout_value.frees.clone(), heap_alloc: __layout_value.heap_alloc.clone(), heap_sys: __layout_value.heap_sys.clone(), heap_idle: __layout_value.heap_idle.clone(), heap_inuse: __layout_value.heap_inuse.clone(), heap_released: __layout_value.heap_released.clone(), heap_objects: __layout_value.heap_objects.clone(), stack_inuse: __layout_value.stack_inuse.clone(), stack_sys: __layout_value.stack_sys.clone(), m_span_inuse: __layout_value.m_span_inuse.clone(), m_span_sys: __layout_value.m_span_sys.clone(), m_cache_inuse: __layout_value.m_cache_inuse.clone(), m_cache_sys: __layout_value.m_cache_sys.clone(), buck_hash_sys: __layout_value.buck_hash_sys.clone(), g_c_sys: __layout_value.g_c_sys.clone(), other_sys: __layout_value.other_sys.clone(), next_g_c: __layout_value.next_g_c.clone(), last_g_c: __layout_value.last_g_c.clone(), pause_total_ns: __layout_value.pause_total_ns.clone(), pause_ns: __layout_value.pause_ns.clone(), pause_end: __layout_value.pause_end.clone(), num_g_c: __layout_value.num_g_c.clone(), num_forced_g_c: __layout_value.num_forced_g_c.clone(), g_c_c_p_u_fraction: __layout_value.g_c_c_p_u_fraction.clone(), enable_g_c: __layout_value.enable_g_c.clone(), debug_g_c: __layout_value.debug_g_c.clone(), by_size: __layout_value.by_size.clone() }))), None => Arc::new(GoCell::new(None::<runtime_MemStats>)) } });
    { let __go_print_arg_3 = Arc::new(GoCell::new(Some({ let __tmp_x = get(Arc::new(GoCell::new(Some({ let __arg_holder = ms.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))); let __tmp_y = (*{ let __field = (*ms.lock().unwrap().as_ref().unwrap()).alloc.clone(); __field }.lock().unwrap().as_ref().unwrap()); __tmp_x == __tmp_y }))); let __go_print_arg_4 = Arc::new(GoCell::new(Some(256i64 as i64))); let __go_print_arg_5 = Arc::new(GoCell::new(Some(61i64 as i64))); let __go_print_value = println!("{} {} {} {}", format!("{}", { let __tmp_x = (*{ let __field = (*ms.lock().unwrap().as_ref().unwrap()).alloc.clone(); __field }.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0 as u64; __tmp_x > __tmp_y }), format!("{}", { let __v = (*__go_print_arg_3.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_4.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_5.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    { let new_val = 7 as u64; *(*ms.lock().unwrap().as_ref().unwrap()).alloc.lock().unwrap() = Some(new_val); };
    { let __idx = (3) as usize; let __rhs = 4 as u64; (*(*ms.lock().unwrap().as_ref().unwrap()).pause_ns.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    let mut pa = { let __field_address = (*ms.lock().unwrap().as_ref().unwrap()).alloc.clone(); __field_address };
    { let mut guard = pa.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    println!("{} {} {}", format!("{}", (*{ let __field = (*ms.lock().unwrap().as_ref().unwrap()).alloc.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __seq = { let __seq_holder = (*ms.lock().unwrap().as_ref().unwrap()).pause_ns.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(3) as usize].clone() }), format!("{}", (*(*{ let __v = (*ms.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }.lock().unwrap().as_ref().unwrap()).alloc.lock().unwrap().as_ref().unwrap())));

    let mut f = new_frame();
    { let __target = (*f.lock().unwrap().as_ref().unwrap()).line.clone(); let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    { let __go_print_arg_6 = Arc::new(GoCell::new(Some({ let __selector_holder = (*new_frame().lock().unwrap().as_ref().unwrap()).line.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))); let __go_print_value = println!("{} {} {} {} {}", format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).file.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).line.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __v = (*__go_print_arg_6.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*(*{ let __v = (*f.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }.lock().unwrap().as_ref().unwrap()).line.lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = frame { function: Arc::new(GoCell::new(Some("x".to_string()))), ..Default::default() }; let __tmp_y = frame { function: Arc::new(GoCell::new(Some("x".to_string()))), ..Default::default() }; __tmp_x == __tmp_y })); __go_print_value };
    let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (1) as usize])));
    runtime::callers(1, pcs.clone());
    let mut fs = { let __layout_source = runtime::callers_frames(pcs.clone()); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(frames { callers: __layout_value.callers.clone(), next_p_c: __layout_value.next_p_c.clone(), frames: __layout_value.frames.clone(), frame_store: __layout_value.frame_store.clone() }))), None => Arc::new(GoCell::new(None::<frames>)) } };
    let (mut fr, mut more) = {
        let __recv = { let __layout_source = fs.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(runtime_Frames { callers: __layout_value.callers.clone(), next_p_c: __layout_value.next_p_c.clone(), frames: __layout_value.frames.clone(), frame_store: __layout_value.frame_store.clone() }))), None => Arc::new(GoCell::new(None::<runtime_Frames>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).next();
        __result
    };
    println!("{} {} {}", format!("{}", (*{ let __field = (*fr.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", more), format!("{}", (*{
        let __recv = { let __layout_source = { let __layout_source = runtime::func_for_p_c({
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pointer();
            __result
        }); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(r#fn { opaque: __layout_value.opaque.clone() }))), None => Arc::new(GoCell::new(None::<r#fn>)) } }; let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(runtime_Func { opaque: __layout_value.opaque.clone() }))), None => Arc::new(GoCell::new(None::<runtime_Func>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).name();
        __result
    }.lock().unwrap().as_ref().unwrap())));

    let mut r = Arc::new(GoCell::new(Some(record { stack0: Arc::new(GoCell::new(Some([1 as usize, 2 as usize, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))), ..Default::default() })));
    { let __idx = (2) as usize; let __rhs = 3 as usize; (*(*r.lock().unwrap().as_ref().unwrap()).stack0.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    println!("{}", format!("{}", format_slice(&{
        let __recv = { let __layout_source = r.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(runtime_StackRecord { stack0: __layout_value.stack0.clone() }))), None => Arc::new(GoCell::new(None::<runtime_StackRecord>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).stack();
        __result
    })));
    let mut bl = new_block();
    { let __idx = (1) as usize; let __seq_holder = (*(*bl.lock().unwrap().as_ref().unwrap()).stack_record.lock().unwrap().as_ref().unwrap()).stack0.clone(); let mut __seq_guard = __seq_holder.lock().unwrap(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    { let new_val = 6 as i64; *(*bl.lock().unwrap().as_ref().unwrap()).cycles.lock().unwrap() = Some(new_val); };
    { let __go_print_arg_7 = { let __recv = bl.clone(); let __recv_ptr: *mut block = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut block }; let __result = unsafe { &mut *__recv_ptr }.stack(); __result };
let mut __go_print_arg_7 = { let __slice_header = GoSliceHeader::go_slice_header(&__go_print_arg_7); Arc::new(GoCell::new(__slice_header)) }; let __go_print_arg_8 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = (*(*new_block().lock().unwrap().as_ref().unwrap()).stack_record.lock().unwrap().as_ref().unwrap()).stack0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }))); let __go_print_value = println!("{} {} {} {} {}", format!("{}", format_slice(&__go_print_arg_7)), format!("{}", (*{ let __field = (*bl.lock().unwrap().as_ref().unwrap()).count.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*bl.lock().unwrap().as_ref().unwrap()).cycles.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __seq = { let __seq_holder = (*(*bl.lock().unwrap().as_ref().unwrap()).stack_record.lock().unwrap().as_ref().unwrap()).stack0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }), format!("{}", { let __v = (*__go_print_arg_8.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };
    let mut st: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(blockPtr(bl.clone().clone())) as Box<dyn AnonymousInterface1 + Send + Sync>)));
    println!("{} {}", format!("{}", format_slice(&{ let __recv = (*st.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.stack(); __result })), format!("{}", format_slice(&{ let __recv = bl.clone(); let __recv_ptr: *mut block = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut block }; let __result = unsafe { &mut *__recv_ptr }.stack(); __result })));
    let mut mr = Arc::new(GoCell::new(Some(memrec { alloc_bytes: Arc::new(GoCell::new(Some(9 as i64))), free_bytes: Arc::new(GoCell::new(Some(4 as i64))), ..Default::default() })));
    println!("{} {}", format!("{}", {
        let __recv = { let __layout_source = mr.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(runtime_MemProfileRecord { alloc_bytes: __layout_value.alloc_bytes.clone(), free_bytes: __layout_value.free_bytes.clone(), alloc_objects: __layout_value.alloc_objects.clone(), free_objects: __layout_value.free_objects.clone(), stack0: __layout_value.stack0.clone() }))), None => Arc::new(GoCell::new(None::<runtime_MemProfileRecord>)) } };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).in_use_bytes();
        __result
    }), format!("{}", (*{ let __field = (*mr.lock().unwrap().as_ref().unwrap()).alloc_bytes.clone(); __field }.lock().unwrap().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*{
        let __recv = Arc::new(GoCell::new(Some(runtime_PanicNilError::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).error();
        __result
    }.lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = taErr::default(); let __tmp_y = taErr::default(); __tmp_x == __tmp_y }));
    let mut pin: Arc<GoCell<Option<pinner>>> = Arc::new(GoCell::new(Some(Default::default())));
    {
        let __recv = Arc::new(GoCell::new(Some(runtime_Pinner::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).pin(
            num.clone(),
        );
        __result
    };
    {
        let __recv = Arc::new(GoCell::new(Some(runtime_Pinner::default())));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).unpin();
        __result
    };
    {
        let __recv = cleanup::default();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).stop();
        __result
    };
    r#try(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{
            let __recv = Arc::new(GoCell::new(Some(Box::new((*({
        let val = go_recover().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            { if let Some(__err_handle) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>().filter(|__h| (*__h.lock().unwrap()).as_ref().is_some_and(|__e| (__e.downcast_ref::<GoRuntimeError>().is_some()))) { (*__err_handle.lock().unwrap()).clone().expect("type assertion failed") } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else { panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "runtime.Error") } }
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "runtime.Error")
        }
    }).lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn rterr + Send + Sync>)));
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.error();
            __result
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut np: Arc<GoCell<Option<stats>>> = Arc::new(GoCell::new(None));
        println!("{}", format!("{}", (*{ let __field = (*np.lock().unwrap().as_ref().unwrap()).alloc.clone(); __field }.lock().unwrap().as_ref().unwrap())));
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
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    r#try(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut np: Arc<GoCell<Option<guarded>>> = Arc::new(GoCell::new(None));
        { let __recv = np.clone(); let __recv_ptr: *const guarded = { let __recv_guard = __recv.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const guarded }; let __result = unsafe { &*__recv_ptr }.lock(); __result };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));

    type plain = AnonymousStruct1;
    let mut pl = Arc::new(GoCell::new(Some({ let __go_converted = { let __v = (*r.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; plain { stack0: __go_converted.stack0, ..Default::default() } })));
    println!("{} {} {} {}", format!("{}", { let __seq = { let __seq_holder = (*pl.lock().unwrap().as_ref().unwrap()).stack0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }), format!("{}", { let __seq = { let __seq_holder = (*Arc::new(GoCell::new(Some({ let __go_converted = { let __v = (*pl.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }; record { stack0: __go_converted.stack0, ..Default::default() } }))).lock().unwrap().as_ref().unwrap()).stack0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(2) as usize].clone() }), format!("{}", { let __seq = { let __seq_holder = (*{ let __layout_source = pl.clone(); let __layout_guard = __layout_source.lock().unwrap(); match __layout_guard.as_ref() { Some(__layout_value) => Arc::new(GoCell::new(Some(record { stack0: __layout_value.stack0.clone() }))), None => Arc::new(GoCell::new(None::<record>)) } }.lock().unwrap().as_ref().unwrap()).stack0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }), format!("{}", { let __seq = { let __seq_holder = (*{ let __v = (*r.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }.lock().unwrap().as_ref().unwrap()).stack0.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));

    { let __range_values = vec![
    Box::new(mine::default()) as Box<dyn Any + Send + Sync>,
    Box::new(again::default()) as Box<dyn Any + Send + Sync>,
    Box::new({ let __field_address = (*g.lock().unwrap().as_ref().unwrap()).mine.clone(); __field_address }.clone()) as Box<dyn Any + Send + Sync>,
    Box::new(count::default()) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*sp.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new(sp.clone().clone()) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*mp.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*h.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*k.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*ms.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*r.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
    Box::new(bl.clone().clone()) as Box<dyn Any + Send + Sync>,
    Box::new({ let __element = (*pin.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __element }) as Box<dyn Any + Send + Sync>,
]; for x in __range_values.into_iter() {
        let mut t = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let (_, mut isLocker) = ({
        let val = Arc::new(GoCell::new(Some(go_any_clone(x.as_ref()))));
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<sync_Locker>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(None::<sync_Locker>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<sync_Locker>)), false)
        }
    });
        let (_, mut isMutex) = ({
        let val = Arc::new(GoCell::new(Some(go_any_clone(x.as_ref()))));
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GoMutex>() {
                (Arc::new(GoCell::new(Some(typed_val.clone()))), true)
            } else {
                (Arc::new(GoCell::new(Some(Default::default()))), false)
            }
        } else {
            (Arc::new(GoCell::new(Some(Default::default()))), false)
        }
    });
        print!("{} {} {} {} {} {} {}\n", format!("{}", __go_type_name(x.as_ref())), format!("{}", (*(*t.lock().unwrap().as_ref().unwrap()).name().lock().unwrap().as_ref().unwrap())), format!("{}", (*(*t.lock().unwrap().as_ref().unwrap()).kind().lock().unwrap().as_ref().unwrap())), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).size()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).num_method()), format!("{}", isLocker), format!("{}", isMutex));
    } }
    let mut arr = Arc::new(GoCell::new(Some(BTreeMap::<mine, Arc<GoCell<Option<i64>>>>::from([(mine { ..Default::default() }, Arc::new(GoCell::new(Some(1i64))))]))));
    { let __map_holder = arr.clone(); let __key = mine::default(); let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    let mut ch = GoChannel::<again>::new_buffered(1 as usize);
    { let __send_chan = &ch; let __send_value = again::default(); __send_chan.send(__send_value); }
    println!("{} {} {}", format!("{}", { let __map = { let __map_holder = arr.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&{ let __v = (*Arc::new(GoCell::new(Some(mine::default()))).lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __tmp_x = ch.recv().unwrap_or_default(); let __tmp_y = again::default(); __tmp_x == __tmp_y }), format!("{}", {
        let __tmp_x = { let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![mine { ..Default::default() }, mine { ..Default::default() }]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }.__go_value_clone();
        let __tmp_y = mine::default();
        __tmp_x == __tmp_y
    }));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub stack0: Arc<GoCell<Option<[usize; 32]>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.stack0.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            stack0: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 32, _>(|_| 0))));
        Self {
            stack0: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.stack0));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
