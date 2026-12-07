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
fn format_nested_slice<T, C, Inner>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Inner]>,
    Inner: AsRef<[T]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        format_nested_slice_values(s.as_ref())
    } else {
        "[]".to_string()
    }
}
fn format_nested_slice_values<T, Inner>(slice: &[Inner]) -> String
where
    Inner: AsRef<[T]>,
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|inner| format_slice_values(inner.as_ref())).collect();
    format!("[{}]", formatted.join(" "))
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
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

// Prints a value held inside the one being printed. Nothing this program
// puts in an interface prints differently there.
fn format_any_nested(value: &(dyn Any + Send + Sync)) -> String {
    format_any(value)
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
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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
    if val.is::<GoNilAny>() { return "<nil>" }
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

#[derive(Debug, Clone, Default)]
pub struct r#box {
    pub m: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
}

impl r#box {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.m.clone();
        Self {
            m: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for r#box {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.m));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct Node {
    pub v: Arc<GoCell<Option<i64>>>,
    pub next: Arc<GoCell<Option<Node>>>,
}

impl Node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.next.clone();
        Self {
            v: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}


impl Default for Node {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            v: __go_default_0_0,
            next: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left_some = self.next.lock().unwrap().is_some(); let __right_some = other.next.lock().unwrap().is_some(); (!__left_some && !__right_some) || (__left_some && __right_some && Arc::ptr_eq(&self.next, &other.next)) }
        )
    }
}


#[derive(Debug, Clone)]
pub struct inner {
    pub x: Arc<GoCell<Option<i64>>>,
}

impl inner {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
        }
    }
}


impl Default for inner {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for inner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for inner {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.x.lock().unwrap().as_ref().cloned() }; let __right = { other.x.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct outer {
    pub r#in: Arc<GoCell<Option<inner>>>,
}

impl outer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.r#in.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            r#in: __go_clone_0_0,
        }
    }
}


impl Default for outer {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(inner::default())));
        Self {
            r#in: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for outer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.r#in.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for outer {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.r#in.lock().unwrap().as_ref().cloned() }; let __right = { other.r#in.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Clone, Default)]
pub struct anyBox {
    pub v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
}

impl anyBox {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.v.clone();
        Self {
            v: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for anyBox {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", match self.v.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for anyBox {
    fn eq(&self, other: &Self) -> bool {
        (
            go_any_eq(&self.v, &other.v)
        )
    }
}


#[derive(Debug, Clone)]
pub struct itemsBox {
    pub items: Arc<GoCell<Option<Vec<i64>>>>,
    pub n: Arc<GoCell<Option<i64>>>,
}

impl itemsBox {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for itemsBox {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(None));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            items: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for itemsBox {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.items));
        let __go_fmt_1 = format!("{}", (*self.n.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct ints(pub Arc<GoCell<Option<Vec<i64>>>>);

impl Display for ints {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Clone, Default)]
pub struct __ptrSlot_Node {
    pub get: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<Node>>> + Send + Sync>>>>,
    pub set: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> () + Send + Sync>>>>,
}

impl __ptrSlot_Node {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.get.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.set.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            get: __go_clone_0_0,
            set: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for __ptrSlot_Node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone, Default)]
pub struct __ptrSlot_int {
    pub get: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync>>>>,
    pub set: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync>>>>,
}

impl __ptrSlot_int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.get.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.set.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            get: __go_clone_0_0,
            set: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for __ptrSlot_int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Clone, Default)]
pub struct __ptrSlot_map_string_int {
    pub get: Arc<GoCell<Option<Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> + Send + Sync>>>>,
    pub set: Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync>>>>,
}

impl __ptrSlot_map_string_int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.get.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.set.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            get: __go_clone_0_0,
            set: __go_clone_1_0,
        }
    }
}

impl std::fmt::Display for __ptrSlot_map_string_int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", "<func>");
        let __go_fmt_1 = format!("{}", "<func>");
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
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

pub(crate) static global: std::sync::LazyLock<GoGlobalMapSync<BTreeMap<String, Arc<GoCell<Option<i64>>>>>> = std::sync::LazyLock::new(GoGlobalMapSync::new);

pub(crate) static calls: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<String>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static keyOf: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static num: std::sync::LazyLock<std::sync::Arc<GoCell<Option<i64>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static held_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<anyBox>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static flagged: std::sync::LazyLock<std::sync::Arc<GoCell<Option<bool>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static sliced: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<i64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static other2: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<i64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static label_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<String>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static addressed: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<i64>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *global.lock().unwrap() = None;
    *calls.lock().unwrap() = Some(Vec::nil());
    *keyOf.lock().unwrap() = Some(String::new());
    *num.lock().unwrap() = Some(0);
    *held_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *flagged.lock().unwrap() = Some(false);
    *sliced.lock().unwrap() = Some(Vec::nil());
    *other2.lock().unwrap() = Some(Vec::nil());
    *label_1.lock().unwrap() = Some(String::new());
    *addressed.lock().unwrap() = Some(Vec::nil());
    {
        let mut __go_map = BTreeMap::<String, Arc<GoCell<Option<i64>>>>::new();
        __go_map.insert("a".to_string(), Arc::new(GoCell::new(Some(1))));
        *global.lock().unwrap() = Some(__go_map);
    }
    *keyOf.lock().unwrap() = Some("a".to_string());
    *num.lock().unwrap() = Some(0);
    *held_1.lock().unwrap() = Some(Arc::new(GoCell::new(Some(anyBox { v: Arc::new(GoCell::new(Some(Box::new(10i64) as Box<dyn Any + Send + Sync>))), ..Default::default() }))));
    *flagged.lock().unwrap() = Some(false);
    {
        let mut __go_slice = Vec::<i64>::with_capacity(1);
        __go_slice.push(0i64);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *sliced.lock().unwrap() = Some(__go_slice);
    }
    {
        let mut __go_slice = Vec::<i64>::with_capacity(1);
        __go_slice.push(0i64);
        let __go_slice = Vec::from(__go_slice.into_boxed_slice().into_vec());
        *other2.lock().unwrap() = Some(__go_slice);
    }
    *label_1.lock().unwrap() = Some("ab".to_string());
}


pub fn f() -> i64 {
    { let new_val = { let __collection_holder = { let __append_target = calls.clone(); let __append_value = "f".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *calls.lock().unwrap() = new_val; };
    1
}

pub fn g() -> Arc<GoCell<Option<__ptrSlot_map_string_int>>> {
    { let new_val = { let __collection_holder = { let __append_target = calls.clone(); let __append_value = "g".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *calls.lock().unwrap() = new_val; };
    return Arc::new(GoCell::new(Some(__ptrSlot_map_string_int {
        get: Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
        global.clone()
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> + Send + Sync>))),
        set: Arc::new(GoCell::new(Some(Arc::new(move |__slot_v1: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>| {
        { let new_val = __slot_v1.clone(); global.set(new_val); };
    }) as Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync>))),
        ..Default::default()
    })));
}

pub fn lookup(k: Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<Node>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    if { let __tmp_x = ({ let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = "".to_string(); __tmp_x == __tmp_y } {
        return (
            Arc::new(GoCell::new(None)),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("empty".to_string())))))
        );
    }
    (
        { let __arg_value = Arc::new(GoCell::new(Some(Node { v: Arc::new(GoCell::new(Some(({ let __len = (*k.lock().unwrap().as_ref().unwrap()).len(); __len }) as i64))), ..Default::default() }))); __arg_value },
        Arc::new(GoCell::new(None))
    )
}

pub fn array_element_after_slot(i: Arc<GoCell<Option<i64>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (mut x, mut y) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2i64))));
        let mut p = x.clone();
        let mut __cell_p_1 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: p.clone() })));
        let __cell_p_1_closure_clone = __cell_p_1.clone(); let mut pp = Arc::new(GoCell::new(Some(__ptrSlot_int {
            get: Arc::new(GoCell::new(Some({ let __cell_p_1_closure_clone_closure_clone = __cell_p_1_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_p_1_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
            set: Arc::new(GoCell::new(Some({ let __cell_p_1_closure_clone_closure_clone = __cell_p_1_closure_clone.clone(); Arc::new(move |__slot_v2: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v2.clone(); (*__cell_p_1_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
            ..Default::default()
        })));
        let __cell_p_1_defer_captured = __cell_p_1.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {}", format!("{}", "array element:".to_string()), format!("{}", !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }), format!("{}", { let __v = (*(*__cell_p_1_defer_captured.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut a: Arc<GoCell<Option<[[i64; 1]; 1]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1, _>(|_| std::array::from_fn::<_, 1, _>(|_| 0)))));
        {
            let mut __slot_v3: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
            let mut __slot_v5: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
            {
                let __tmp_0 = y.clone();
                let __tmp_1 = 1;
                __slot_v3 = __tmp_0.clone();
                *__slot_v5.lock().unwrap() = Some(__tmp_1);
            };
            let mut __slot_s4 = { let __owned = pp.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
            let mut __slot_o6 = { let __owned = i.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
            let mut __slot_o7: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
            { let __f_holder = (*__slot_s4.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v3.clone()) };
            { let __outer_idx = ({ let __v = (*__slot_o6.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __idx = ({ let __v = (*__slot_o7.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v5.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*a.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
        }
        println!("{} {} {}", format!("{}", "written".to_string()), format!("{}", { let __v = (*(*__cell_p_1.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_nested_slice(&a)));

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

pub fn slice_element_after_slot(i: Arc<GoCell<Option<i64>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (mut x, mut y) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2i64))));
        let mut p = x.clone();
        let mut __cell_p_2 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: p.clone() })));
        let __cell_p_2_closure_clone = __cell_p_2.clone(); let mut pp = Arc::new(GoCell::new(Some(__ptrSlot_int {
            get: Arc::new(GoCell::new(Some({ let __cell_p_2_closure_clone_closure_clone = __cell_p_2_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_p_2_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
            set: Arc::new(GoCell::new(Some({ let __cell_p_2_closure_clone_closure_clone = __cell_p_2_closure_clone.clone(); Arc::new(move |__slot_v8: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v8.clone(); (*__cell_p_2_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
            ..Default::default()
        })));
        let __cell_p_2_defer_captured = __cell_p_2.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {}", format!("{}", "slice element:".to_string()), format!("{}", !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }), format!("{}", { let __v = (*(*__cell_p_2_defer_captured.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut s = Arc::new(GoCell::new(Some(vec![std::array::from_fn::<_, 1, _>(|_| 0); (1) as usize])));
        {
            let mut __slot_v9: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
            let mut __slot_v11: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
            {
                let __tmp_0 = y.clone();
                let __tmp_1 = 1;
                __slot_v9 = __tmp_0.clone();
                *__slot_v11.lock().unwrap() = Some(__tmp_1);
            };
            let mut __slot_s10 = { let __owned = pp.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
            let mut __slot_o12 = Arc::new(GoCell::new(s.lock().unwrap().clone()));
            let mut __slot_o13 = { let __owned = i.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
            let mut __slot_o14: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
            { let __f_holder = (*__slot_s10.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v9.clone()) };
            { let __outer_idx = ({ let __v = (*__slot_o13.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __idx = ({ let __v = (*__slot_o14.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v11.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o12.lock().unwrap().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
        }
        println!("{} {} {}", format!("{}", "written".to_string()), format!("{}", { let __v = (*(*__cell_p_2.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", format_nested_slice(&s)));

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

pub fn field_after_slot(o: Arc<GoCell<Option<outer>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (mut x, mut y) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2i64))));
        let mut p = x.clone();
        let mut __cell_p_3 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: p.clone() })));
        let __cell_p_3_closure_clone = __cell_p_3.clone(); let mut pp = Arc::new(GoCell::new(Some(__ptrSlot_int {
            get: Arc::new(GoCell::new(Some({ let __cell_p_3_closure_clone_closure_clone = __cell_p_3_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_p_3_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
            set: Arc::new(GoCell::new(Some({ let __cell_p_3_closure_clone_closure_clone = __cell_p_3_closure_clone.clone(); Arc::new(move |__slot_v15: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v15.clone(); (*__cell_p_3_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
            ..Default::default()
        })));
        let __cell_p_3_defer_captured = __cell_p_3.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {}", format!("{}", "field:".to_string()), format!("{}", !{ let __nil_result = (*go_recover().lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }), format!("{}", { let __v = (*(*__cell_p_3_defer_captured.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let mut __slot_v16: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
            let mut __slot_v18: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
            {
                let __tmp_0 = y.clone();
                let __tmp_1 = 3;
                __slot_v16 = __tmp_0.clone();
                *__slot_v18.lock().unwrap() = Some(__tmp_1);
            };
            let mut __slot_s17 = { let __owned = pp.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
            let mut __slot_o19 = o.clone();
            { let __f_holder = (*__slot_s17.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v16.clone()) };
            { let new_val = __slot_v18.lock().unwrap().as_ref().unwrap().clone(); *(*(*__slot_o19.lock().unwrap().as_ref().unwrap()).r#in.lock().unwrap().as_ref().unwrap()).x.lock().unwrap() = Some(new_val); };
        }
        println!("{} {} {}", format!("{}", "written".to_string()), format!("{}", { let __v = (*(*__cell_p_3.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", (*(*(*o.lock().unwrap().as_ref().unwrap()).r#in.lock().unwrap().as_ref().unwrap()).x.lock().unwrap().as_ref().unwrap())));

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

pub fn key_call() -> Arc<GoCell<Option<String>>> {
    { let new_val = { let __collection_holder = { let __append_target = calls.clone(); let __append_value = "keyCall".to_string(); let mut __appended: Vec<String> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.push(__append_value); Arc::new(GoCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *calls.lock().unwrap() = new_val; };
    Arc::new(GoCell::new(Some("b".to_string())))
}

pub fn pointer_moved_by_value() {
    let (mut a, mut b) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2i64))));
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut __cell_x_4 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: x.clone() })));
    let mut __cell_y_5 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: y.clone() })));
    let __cell_x_4_closure_clone = __cell_x_4.clone(); let mut p = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_x_4_closure_clone_closure_clone = __cell_x_4_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_x_4_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_x_4_closure_clone_closure_clone = __cell_x_4_closure_clone.clone(); Arc::new(move |__slot_v20: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v20.clone(); (*__cell_x_4_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    let mut keyed = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([]))));
    let __cell_y_5_closure_clone = __cell_y_5.clone(); let mut p_closure_clone = p.clone(); let mut r#move = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        let mut p_closure_clone = p_closure_clone.clone();
        let __cell_y_5_closure_clone_closure_clone = __cell_y_5_closure_clone.clone(); {
            let new_val = __ptrSlot_int {
            get: Arc::new(GoCell::new(Some({ let __cell_y_5_closure_clone_closure_clone_closure_clone = __cell_y_5_closure_clone_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_y_5_closure_clone_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
            set: Arc::new(GoCell::new(Some({ let __cell_y_5_closure_clone_closure_clone_closure_clone = __cell_y_5_closure_clone_closure_clone.clone(); Arc::new(move |__slot_v21: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v21.clone(); (*__cell_y_5_closure_clone_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
            ..Default::default()
        };
            *p_closure_clone.lock().unwrap() = Some(new_val);
        };
        { let new_val = "c".to_string(); *keyOf.lock().unwrap() = Some(new_val); };
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync>)));
    {
        let mut __slot_c30 = key_call();
        let mut __slot_v22: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v24: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        let mut __slot_v27: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = r#move.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = 1;
            let __tmp_2 = 2;
            __slot_v22 = __tmp_0.clone();
            *__slot_v24.lock().unwrap() = Some(__tmp_1);
            *__slot_v27.lock().unwrap() = Some(__tmp_2);
        };
        let mut __slot_s23 = { let __owned = p.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o25 = keyed.clone();
        let mut __slot_o26 = { let __owned = keyOf.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o28 = keyed.clone();
        let mut __slot_o29 = { let __owned = __slot_c30.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s23.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v22.clone()) };
        { let __map_key = ({ let __v = (*__slot_o26.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some((*__slot_v24.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o25.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = ({ let __v = (*__slot_o29.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some((*__slot_v27.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o28.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {} {}", format!("{}", { let __nil_target = (*__cell_x_4.lock().unwrap().as_ref().unwrap()).v.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __nil_target = (*__cell_y_5.lock().unwrap().as_ref().unwrap()).v.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", format_map(&keyed)));
    { let new_val = None; *calls.lock().unwrap() = new_val; };
}

pub fn bump_num() -> i64 {
    { let new_val = 1; *num.lock().unwrap() = Some(new_val); };
    1
}

pub fn num_mover() -> Arc<GoCell<Option<i64>>> {
    { let new_val = 10; *num.lock().unwrap() = Some(new_val); };
    return Arc::new(GoCell::new(None));
}

pub fn operand_call_before_values() {
    let mut numbered = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut q: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
    let mut __cell_q_6 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: q.clone() })));
    let __cell_q_6_closure_clone = __cell_q_6.clone(); let mut pq = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_q_6_closure_clone_closure_clone = __cell_q_6_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_q_6_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_q_6_closure_clone_closure_clone = __cell_q_6_closure_clone.clone(); Arc::new(move |__slot_v31: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v31.clone(); (*__cell_q_6_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    {
        let mut __slot_c37 = bump_num();
        let mut __slot_v32: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v34: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = num_mover();
            let __tmp_1 = 3;
            __slot_v32 = __tmp_0.clone();
            *__slot_v34.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s33 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o35 = numbered.clone();
        let mut __slot_o36 = Arc::new(GoCell::new(Some({ let __tmp_x = (*num.lock().unwrap().as_ref().unwrap()); let __tmp_y = __slot_c37; __tmp_x + __tmp_y })));
        { let __f_holder = (*__slot_s33.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v32.clone()) };
        { let __map_key = { let __v = (*__slot_o36.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v34.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o35.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {}", format!("{}", format_map(&numbered)), format!("{}", { let __nil_target = (*__cell_q_6.lock().unwrap().as_ref().unwrap()).v.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }));
}

pub fn zero_int() -> i64 {
    0
}

pub fn move_box() -> Arc<GoCell<Option<i64>>> {
    { let new_val = Box::new(20i64) as Box<dyn Any + Send + Sync>; *(*(*held_1.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).v.lock().unwrap() = Some(new_val); };
    { let new_val = true; *flagged.lock().unwrap() = Some(new_val); };
    return Arc::new(GoCell::new(None));
}

pub fn asserted_operand_before_values() {
    let mut byInt = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut byFlag = Arc::new(GoCell::new(Some(BTreeMap::<bool, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut q: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
    let mut __cell_q_7 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: q.clone() })));
    let __cell_q_7_closure_clone = __cell_q_7.clone(); let mut pq = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_q_7_closure_clone_closure_clone = __cell_q_7_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_q_7_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_q_7_closure_clone_closure_clone = __cell_q_7_closure_clone.clone(); Arc::new(move |__slot_v38: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v38.clone(); (*__cell_q_7_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    {
        let mut __slot_c44 = Arc::new(GoCell::new(Some(({
        let val = (*(*held_1.lock().unwrap().as_ref().unwrap()).lock().unwrap().as_ref().unwrap()).v.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    }))));
        let mut __slot_c45 = zero_int();
        let mut __slot_c49 = Arc::new(GoCell::new(Some((*flagged.lock().unwrap().as_ref().unwrap()) && true)));
        let mut __slot_v39: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v41: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        let mut __slot_v46: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = move_box();
            let __tmp_1 = 9;
            let __tmp_2 = 1;
            __slot_v39 = __tmp_0.clone();
            *__slot_v41.lock().unwrap() = Some(__tmp_1);
            *__slot_v46.lock().unwrap() = Some(__tmp_2);
        };
        let mut __slot_s40 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o42 = byInt.clone();
        let mut __slot_o43 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*__slot_c44.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = __slot_c45; __tmp_x + __tmp_y })));
        let mut __slot_o47 = byFlag.clone();
        let mut __slot_o48 = { let __owned = __slot_c49.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s40.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v39.clone()) };
        { let __map_key = { let __v = (*__slot_o43.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v41.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o42.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = { let __v = (*__slot_o48.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v46.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o47.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {}", format!("{}", format_map(&byInt)), format!("{}", format_map(&byFlag)));
}

pub fn rebind() -> Arc<GoCell<Option<i64>>> {
    { let new_val = { let __collection_holder = other2.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *sliced.lock().unwrap() = new_val; };
    { let new_val = "".to_string(); *label_1.lock().unwrap() = Some(new_val); };
    return Arc::new(GoCell::new(None));
}

pub fn one() -> i64 {
    1
}

pub fn rebind_addressed() -> Arc<GoCell<Option<i64>>> {
    { let new_val = { let __collection_holder = Arc::new(GoCell::new(Some(vec![0i64]))).clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *addressed.lock().unwrap() = new_val; };
    Arc::new(GoCell::new(Some(i64::default())))
}

pub fn addressed_literal_after_slot() {
    let mut a = Arc::new(GoCell::new(Some(vec![0i64])));
    { let new_val = { let __collection_holder = a.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *addressed.lock().unwrap() = new_val; };
    let mut q = Arc::new(GoCell::new(Some(i64::default())));
    let mut __cell_q_8 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: q.clone() })));
    let __cell_q_8_closure_clone = __cell_q_8.clone(); let mut pp = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_q_8_closure_clone_closure_clone = __cell_q_8_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_q_8_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_q_8_closure_clone_closure_clone = __cell_q_8_closure_clone.clone(); Arc::new(move |__slot_v50: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v50.clone(); (*__cell_q_8_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    {
        let mut __slot_c55 = one();
        let mut __slot_v51: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v53: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = rebind_addressed();
            let __tmp_1 = 9;
            __slot_v51 = __tmp_0.clone();
            *__slot_v53.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s52 = { let __owned = pp.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o54 = (*(Arc::new(GoCell::new(Some(itemsBox { items: { let __slice_header = GoSliceHeader::go_slice_header(&(*addressed.lock().unwrap())).filter(|__header| !__header.is_nil()); Arc::new(GoCell::new(__slice_header)) }, n: Arc::new(GoCell::new(Some(__slot_c55))), ..Default::default() })))).lock().unwrap().as_ref().unwrap()).items.clone();
        let mut __slot_o54 = { let __slice_header = GoSliceHeader::go_slice_header(&__slot_o54); Arc::new(GoCell::new(__slice_header)) };
        let mut __slot_o56: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        { let __f_holder = (*__slot_s52.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v51.clone()) };
        { let __idx = ({ let __v = (*__slot_o56.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v53.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o54.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    println!("{} {}", format!("{}", { let __seq = { let __seq_holder = a.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }), format!("{}", { let __seq = { let __seq_holder = addressed.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
}

pub fn sliced_operand_before_values() {
    let mut q: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
    let mut __cell_q_9 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: q.clone() })));
    let __cell_q_9_closure_clone = __cell_q_9.clone(); let mut pq = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_q_9_closure_clone_closure_clone = __cell_q_9_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_q_9_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_q_9_closure_clone_closure_clone = __cell_q_9_closure_clone.clone(); Arc::new(move |__slot_v57: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v57.clone(); (*__cell_q_9_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    {
        let mut __slot_c62 = Arc::new(GoCell::new(Some({
            let __seq_holder = sliced.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
        let mut __slot_c66 = Arc::new(GoCell::new(Some(((*label_1.lock().unwrap().as_ref().unwrap())).as_bytes().to_go_slice())));
        let mut __slot_v58: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v60: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        let mut __slot_v64: Arc<GoCell<Option<u8>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = rebind();
            let __tmp_1 = 3;
            let __tmp_2 = ('x' as u8);
            __slot_v58 = __tmp_0.clone();
            *__slot_v60.lock().unwrap() = Some(__tmp_1);
            *__slot_v64.lock().unwrap() = Some(__tmp_2 as u8);
        };
        let mut __slot_s59 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o61 = Arc::new(GoCell::new(__slot_c62.lock().unwrap().clone()));
        let mut __slot_o63: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        let mut __slot_o65 = Arc::new(GoCell::new(__slot_c66.lock().unwrap().clone()));
        let mut __slot_o67: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(1)));
        { let __f_holder = (*__slot_s59.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v58.clone()) };
        { let __idx = ({ let __v = (*__slot_o63.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v60.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o61.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let __idx = ({ let __v = (*__slot_o67.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v64.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o65.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    println!("{} {} {}", format!("{}", format_slice(&sliced.clone())), format!("{}", format_slice(&other2.clone())), format!("{}", ({ let __len = (*label_1.lock().unwrap().as_ref().unwrap()).len(); __len })));

    let mut row = Arc::new(GoCell::new(Some(vec![0i64])));
    let mut first = Arc::new(GoCell::new(row.lock().unwrap().clone()));
    let mut row_closure_clone = row.clone(); let mut swap = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        let mut row_closure_clone = row_closure_clone.clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&(Arc::new(GoCell::new(Some(vec![0i64]))))); *row_closure_clone.lock().unwrap() = __slice_header; };
        return Arc::new(GoCell::new(None));
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync>)));
    {
        let mut __slot_c72 = Arc::new(GoCell::new(Some(BTreeMap::<i64, Arc<GoCell<Option<Vec<i64>>>>>::from([(0i64, { let __slice_header = GoSliceHeader::go_slice_header(&row); Arc::new(GoCell::new(__slice_header)) })]))));
        let mut __slot_v68: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v70: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = swap.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = 5;
            __slot_v68 = __tmp_0.clone();
            *__slot_v70.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s69 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o71 = { let __map = { let __map_holder = __slot_c72.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&0)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) };
        let mut __slot_o71 = { let __slice_header = GoSliceHeader::go_slice_header(&__slot_o71); Arc::new(GoCell::new(__slice_header)) };
        let mut __slot_o73: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        { let __f_holder = (*__slot_s69.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v68.clone()) };
        { let __idx = ({ let __v = (*__slot_o73.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v70.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o71.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    println!("{} {}", format!("{}", format_slice(&first)), format!("{}", format_slice(&row)));
}

pub fn literal_operands_after_values() {
    let mut y = Arc::new(GoCell::new(Some(2i64)));
    let mut q = y.clone();
    let mut __cell_q_10 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: q.clone() })));
    let __cell_q_10_closure_clone = __cell_q_10.clone(); let mut pq = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_q_10_closure_clone_closure_clone = __cell_q_10_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_q_10_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_q_10_closure_clone_closure_clone = __cell_q_10_closure_clone.clone(); Arc::new(move |__slot_v74: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v74.clone(); (*__cell_q_10_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    let mut s = Arc::new(GoCell::new(Some(vec![0i64])));
    let mut first = Arc::new(GoCell::new(s.lock().unwrap().clone()));
    let mut s_closure_clone = s.clone(); let y_closure_clone = y.clone(); let mut swap = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        let mut s_closure_clone = s_closure_clone.clone();
        { let __slice_header = GoSliceHeader::go_slice_header(&(Arc::new(GoCell::new(Some(vec![0i64]))))); *s_closure_clone.lock().unwrap() = __slice_header; };
        return y_closure_clone.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync>)));
    {
        let mut __slot_v75: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v77: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = swap.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = 7;
            __slot_v75 = __tmp_0.clone();
            *__slot_v77.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s76 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o78 = Arc::new(GoCell::new(Some(ints({ let __slice_header = GoSliceHeader::go_slice_header(&(s.clone())); Arc::new(GoCell::new(__slice_header)) }))));
        let mut __slot_o79: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        { let __f_holder = (*__slot_s76.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v75.clone()) };
        { let __idx = ({ let __v = (*__slot_o79.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v77.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*{ let __named_slice = __slot_o78.lock().unwrap().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Arc::new(GoCell::new(None))); __named_slice }.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    println!("{} {}", format!("{}", format_slice(&first)), format!("{}", format_slice(&s)));
    { let __slice_header = GoSliceHeader::go_slice_header(&s); *first.lock().unwrap() = __slice_header; };
    {
        let mut __slot_v80: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v82: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = swap.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = 9;
            __slot_v80 = __tmp_0.clone();
            *__slot_v82.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s81 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o83 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some([{ let __slice_holder = s.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
        let mut __slot_o83 = { let __slice_header = GoSliceHeader::go_slice_header(&__slot_o83); Arc::new(GoCell::new(__slice_header)) };
        let mut __slot_o84: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        { let __f_holder = (*__slot_s81.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v80.clone()) };
        { let __idx = ({ let __v = (*__slot_o84.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v82.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o83.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    println!("{} {}", format!("{}", format_slice(&first)), format!("{}", format_slice(&s)));
    { let __slice_header = GoSliceHeader::go_slice_header(&s); *first.lock().unwrap() = __slice_header; };
    {
        let mut __slot_v85: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v87: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = swap.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = 11;
            __slot_v85 = __tmp_0.clone();
            *__slot_v87.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s86 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o88 = Arc::new(GoCell::new(Some({ let __seq = { let __seq_holder = Arc::new(GoCell::new(Some(vec![{ let __slice_holder = s.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
        let mut __slot_o88 = { let __slice_header = GoSliceHeader::go_slice_header(&__slot_o88); Arc::new(GoCell::new(__slice_header)) };
        let mut __slot_o89: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        { let __f_holder = (*__slot_s86.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v85.clone()) };
        { let __idx = ({ let __v = (*__slot_o89.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v87.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o88.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    println!("{} {}", format!("{}", format_slice(&first)), format!("{}", format_slice(&s)));
    { let __slice_header = GoSliceHeader::go_slice_header(&s); *first.lock().unwrap() = __slice_header; };
    {
        let mut __slot_v90: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v92: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = swap.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = 12;
            __slot_v90 = __tmp_0.clone();
            *__slot_v92.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s91 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o93 = AnonymousStruct2 { items: { let __slice_header = GoSliceHeader::go_slice_header(&s); Arc::new(GoCell::new(__slice_header)) } }.items.clone();
        let mut __slot_o93 = { let __slice_header = GoSliceHeader::go_slice_header(&__slot_o93); Arc::new(GoCell::new(__slice_header)) };
        let mut __slot_o94: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        { let __f_holder = (*__slot_s91.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v90.clone()) };
        { let __idx = ({ let __v = (*__slot_o94.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v92.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o93.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    println!("{} {}", format!("{}", format_slice(&first)), format!("{}", format_slice(&s)));
    let mut n = Arc::new(GoCell::new(Some(3i64)));
    let mut byShift = Arc::new(GoCell::new(Some(BTreeMap::<u64, Arc<GoCell<Option<i64>>>>::from([]))));
    {
        let mut __slot_v95: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v97: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = y.clone();
            let __tmp_1 = 8;
            __slot_v95 = __tmp_0.clone();
            *__slot_v97.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s96 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o98 = byShift.clone();
        let mut __slot_o99: Arc<GoCell<Option<u64>>> = Arc::new(GoCell::new(Some({ let __shift_x = 1u64; let __shift_c = (({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })));
        { let __f_holder = (*__slot_s96.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v95.clone()) };
        { let __map_key = { let __v = (*__slot_o99.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v97.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o98.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{}", format!("{}", format_map(&byShift)));
}

pub fn boxed_literal_elements_before_values() {
    let mut y = Arc::new(GoCell::new(Some(2i64)));
    let mut q = y.clone();
    let mut __cell_q_11 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: q.clone() })));
    let __cell_q_11_closure_clone = __cell_q_11.clone(); let mut pq = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_q_11_closure_clone_closure_clone = __cell_q_11_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_q_11_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_q_11_closure_clone_closure_clone = __cell_q_11_closure_clone.clone(); Arc::new(move |__slot_v100: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v100.clone(); (*__cell_q_11_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    let mut k = Arc::new(GoCell::new(Some(1i64)));
    let mut byOK = Arc::new(GoCell::new(Some(BTreeMap::<bool, Arc<GoCell<Option<i64>>>>::from([]))));
    let mut k_closure_clone = k.clone(); let y_closure_clone = y.clone(); let mut setK = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        let mut k_closure_clone = k_closure_clone.clone();
        { let new_val = 5; *k_closure_clone.lock().unwrap() = Some(new_val); };
        return y_closure_clone.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync>)));
    {
        let mut __slot_c106 = { let __owned = k.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_c110 = Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 10; __tmp_x + __tmp_y })));
        let mut __slot_v101: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v103: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        let mut __slot_v107: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = {
                let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = setK.lock().unwrap().as_ref().unwrap().clone();
                (__f)(

                )
            };
            let __tmp_1 = 9;
            let __tmp_2 = 8;
            __slot_v101 = __tmp_0.clone();
            *__slot_v103.lock().unwrap() = Some(__tmp_1);
            *__slot_v107.lock().unwrap() = Some(__tmp_2);
        };
        let mut __slot_s102 = { let __owned = pq.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o104 = byOK.clone();
        let mut __slot_o105 = Arc::new(GoCell::new(Some({ let __right_holder = Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>))); go_any_eq(&Arc::new(GoCell::new(Some({ let __idx = (0) as usize; let __seq_holder = Arc::new(GoCell::new(Some([Box::new({ let __element = (*__slot_c106.lock().unwrap().as_ref().unwrap()).clone(); __element }) as Box<dyn Any + Send + Sync>]))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); go_any_clone(__seq_guard.as_ref().unwrap()[__idx].as_ref()) }))), &__right_holder) })));
        let mut __slot_o108 = byOK.clone();
        let mut __slot_o109 = Arc::new(GoCell::new(Some({ let __right_holder = Arc::new(GoCell::new(Some(Box::new(15i64) as Box<dyn Any + Send + Sync>))); go_any_eq(&AnonymousStruct3 { k: Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = __slot_c110.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync>))) }.k, &__right_holder) })));
        { let __f_holder = (*__slot_s102.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v101.clone()) };
        { let __map_key = { let __v = (*__slot_o105.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v103.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o104.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
        { let __map_key = { let __v = (*__slot_o109.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v107.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o108.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {}", format!("{}", format_map(&byOK)), format!("{}", { let __v = (*k.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn slot_nil_compare_key() {
    let (mut x, mut y) = (Arc::new(GoCell::new(Some(1i64))), Arc::new(GoCell::new(Some(2i64))));
    let (mut px, mut py) = (x.clone(), y.clone());
    let mut __cell_px_12 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: px.clone() })));
    let mut __cell_py_13 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: py.clone() })));
    let __cell_px_12_closure_clone = __cell_px_12.clone(); let __cell_py_13_closure_clone = __cell_py_13.clone(); let (mut p, mut q) = ({ let __tuple_value = Arc::new(GoCell::new(Some(__ptrSlot_int {
    get: Arc::new(GoCell::new(Some({ let __cell_px_12_closure_clone_closure_clone = __cell_px_12_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_px_12_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
    set: Arc::new(GoCell::new(Some({ let __cell_px_12_closure_clone_closure_clone = __cell_px_12_closure_clone.clone(); Arc::new(move |__slot_v111: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v111.clone(); (*__cell_px_12_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
    ..Default::default()
}))); __tuple_value }, { let __tuple_value = Arc::new(GoCell::new(Some(__ptrSlot_int {
    get: Arc::new(GoCell::new(Some({ let __cell_py_13_closure_clone_closure_clone = __cell_py_13_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_py_13_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
    set: Arc::new(GoCell::new(Some({ let __cell_py_13_closure_clone_closure_clone = __cell_py_13_closure_clone.clone(); Arc::new(move |__slot_v112: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v112.clone(); (*__cell_py_13_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
    ..Default::default()
}))); __tuple_value });
    let mut byNil = Arc::new(GoCell::new(Some(BTreeMap::<bool, Arc<GoCell<Option<i64>>>>::from([]))));
    {
        let mut __slot_v113: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v115: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = Arc::new(GoCell::new(None));
            let __tmp_1 = 7;
            __slot_v113 = __tmp_0.clone();
            *__slot_v115.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s114 = { let __owned = p.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o116 = byNil.clone();
        let mut __slot_o117 = Arc::new(GoCell::new(Some({ let __nil_target = (*q.lock().unwrap().as_ref().unwrap()).get.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result })));
        { let __f_holder = (*__slot_s114.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v113.clone()) };
        { let __map_key = { let __v = (*__slot_o117.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v115.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o116.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {} {}", format!("{}", { let __nil_target = (*__cell_px_12.lock().unwrap().as_ref().unwrap()).v.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __map = { let __map_holder = byNil.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&false)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", ({ let __len = (*byNil.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    let mut r: Arc<GoCell<Option<__ptrSlot_int>>> = Arc::new(GoCell::new(Some(Default::default())));
    {
        let mut __slot_v118: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
        let mut __slot_v120: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = { let __field = (*__cell_px_12.lock().unwrap().as_ref().unwrap()).v.clone(); __field };
            let __tmp_1 = 8;
            __slot_v118 = __tmp_0.clone();
            *__slot_v120.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s119 = { let __owned = q.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o121 = byNil.clone();
        let mut __slot_o122 = Arc::new(GoCell::new(Some({ let __nil_target = (*r.lock().unwrap().as_ref().unwrap()).get.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result })));
        { let __f_holder = (*__slot_s119.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v118.clone()) };
        { let __map_key = { let __v = (*__slot_o122.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __map_value = Arc::new(GoCell::new(Some((*__slot_v120.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o121.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {}", format!("{}", { let __nil_target = (*__cell_py_13.lock().unwrap().as_ref().unwrap()).v.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __map = { let __map_holder = byNil.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&true)).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }));
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    addressed_literal_after_slot();
    pointer_moved_by_value();
    literal_operands_after_values();
    boxed_literal_elements_before_values();
    slot_nil_compare_key();
    sliced_operand_before_values();
    asserted_operand_before_values();
    operand_call_before_values();
    array_element_after_slot(Arc::new(GoCell::new(Some(0))));
    array_element_after_slot(Arc::new(GoCell::new(Some(2))));
    slice_element_after_slot(Arc::new(GoCell::new(Some(0))));
    slice_element_after_slot(Arc::new(GoCell::new(Some(2))));
    field_after_slot(Arc::new(GoCell::new(Some(outer { r#in: Arc::new(GoCell::new(Some(Default::default()))) }))));
    field_after_slot(Arc::new(GoCell::new(None)));
    let mut blankX = Arc::new(GoCell::new(Some(4i64)));
    let mut blankP = blankX.clone();
    let mut __cell_blankP_14 = Arc::new(GoCell::new(Some(AnonymousStruct1 { v: blankP.clone() })));
    let __cell_blankP_14_closure_clone = __cell_blankP_14.clone(); let mut blankPP = Arc::new(GoCell::new(Some(__ptrSlot_int {
        get: Arc::new(GoCell::new(Some({ let __cell_blankP_14_closure_clone_closure_clone = __cell_blankP_14_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<i64>>> {
        return (*__cell_blankP_14_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_blankP_14_closure_clone_closure_clone = __cell_blankP_14_closure_clone.clone(); Arc::new(move |__slot_v123: Arc<GoCell<Option<i64>>>| {
        { let new_val = __slot_v123.clone(); (*__cell_blankP_14_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<i64>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    let _ = &blankPP;
    println!("{}", format!("{}", { let __v = (*{ let __f_holder = (*blankPP.lock().unwrap().as_ref().unwrap()).get.clone(); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<i64>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }.lock().unwrap().as_ref().unwrap()).clone(); __v }));

    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("a".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
    let mut __cell_m_15 = Arc::new(GoCell::new(Some(AnonymousStruct4 { v: m.clone() })));
    let mut queued = GoChannel::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::new_buffered(1 as usize);
    { let __send_chan = &queued; let __send_value = { let __map_handle = (*__cell_m_15.lock().unwrap().as_ref().unwrap()).v.clone(); __map_handle }; __send_chan.send(__send_value); }
    let mut closed = GoChannel::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::new();
    closed.close();
    let __cell_m_15_closure_clone = __cell_m_15.clone(); let mut p = Arc::new(GoCell::new(Some(__ptrSlot_map_string_int {
        get: Arc::new(GoCell::new(Some({ let __cell_m_15_closure_clone_closure_clone = __cell_m_15_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
        return (*__cell_m_15_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_m_15_closure_clone_closure_clone = __cell_m_15_closure_clone.clone(); Arc::new(move |__slot_v124: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>| {
        { let new_val = __slot_v124.clone(); (*__cell_m_15_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    let mut ok: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
    {
        let mut __slot_v125: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        let mut __slot_v127: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        match closed.recv() { Some(__received) => { __slot_v125 = __received; *__slot_v127.lock().unwrap() = Some(true); }, None => { __slot_v125 = Default::default(); *__slot_v127.lock().unwrap() = Some(false); } };
        let mut __slot_s126 = { let __owned = p.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s126.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v125.clone()) };
        { let new_val = __slot_v127.lock().unwrap().as_ref().unwrap().clone(); *ok.lock().unwrap() = Some(new_val); };
    }
    { let __go_print_arg_1 = Arc::new(GoCell::new(Some(({ let __len = (*queued.recv().unwrap_or_default().lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64))); let __go_print_value = println!("{} {} {}", format!("{}", { let __nil_target = (*__cell_m_15.lock().unwrap().as_ref().unwrap()).v.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __v = (*ok.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*__go_print_arg_1.lock().unwrap().as_ref().unwrap()).clone(); __v })); __go_print_value };

    let mut full = GoChannel::<Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::new_buffered(1 as usize);
    { let __send_chan = &full; let __send_value = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("x".to_string(), Arc::new(GoCell::new(Some(1i64)))), ("y".to_string(), Arc::new(GoCell::new(Some(2i64))))])))); __send_chan.send(__send_value); }
    {
        let mut __slot_v128: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        let mut __slot_v130: Arc<GoCell<Option<bool>>> = Arc::new(GoCell::new(Some(false)));
        match full.recv() { Some(__received) => { __slot_v128 = __received; *__slot_v130.lock().unwrap() = Some(true); }, None => { __slot_v128 = Default::default(); *__slot_v130.lock().unwrap() = Some(false); } };
        let mut __slot_s129 = { let __owned = p.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s129.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v128.clone()) };
        { let new_val = __slot_v130.lock().unwrap().as_ref().unwrap().clone(); *ok.lock().unwrap() = Some(new_val); };
    }
    println!("{} {}", format!("{}", ({ let __len = ({ let __len_target = { let __field = (*__cell_m_15.lock().unwrap().as_ref().unwrap()).v.clone(); __field }; let __len_guard = __len_target.lock().unwrap(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }); __len })), format!("{}", { let __v = (*ok.lock().unwrap().as_ref().unwrap()).clone(); __v }));

    let mut head: Arc<GoCell<Option<Node>>> = Arc::new(GoCell::new(None));
    let mut __cell_head_16 = Arc::new(GoCell::new(Some(AnonymousStruct5 { v: head.clone() })));
    let __cell_head_16_closure_clone = __cell_head_16.clone(); let mut tail = Arc::new(GoCell::new(Some(__ptrSlot_Node {
        get: Arc::new(GoCell::new(Some({ let __cell_head_16_closure_clone_closure_clone = __cell_head_16_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<Node>>> {
        return (*__cell_head_16_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Node>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_head_16_closure_clone_closure_clone = __cell_head_16_closure_clone.clone(); Arc::new(move |__slot_v131: Arc<GoCell<Option<Node>>>| {
        { let new_val = __slot_v131.clone(); (*__cell_head_16_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    let mut i = Arc::new(GoCell::new(Some(1i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 3; __tmp_x <= __tmp_y } {
        let mut n = Arc::new(GoCell::new(Some(Node { v: Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })));
        {
            let mut __slot_v134: Arc<GoCell<Option<Node>>> = Arc::new(GoCell::new(None));
            let mut __slot_v136: Arc<GoCell<Option<__ptrSlot_Node>>> = Arc::new(GoCell::new(Some(Default::default())));
            {
                let __tmp_0 = n.clone();
                let __tmp_1 = { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |__slot_o132: Arc<GoCell<Option<Node>>>| -> Arc<GoCell<Option<__ptrSlot_Node>>> {
        let __slot_o132_closure_clone = __slot_o132.clone(); return Arc::new(GoCell::new(Some(__ptrSlot_Node {
            get: Arc::new(GoCell::new(Some({ let __slot_o132_closure_clone_closure_clone = __slot_o132_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<Node>>> {
        (*__slot_o132_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).next.clone()
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Node>>> + Send + Sync> }))),
            set: Arc::new(GoCell::new(Some({ let __slot_o132_closure_clone_closure_clone = __slot_o132_closure_clone.clone(); Arc::new(move |__slot_v133: Arc<GoCell<Option<Node>>>| {
        { let new_val = __slot_v133.clone(); (*__slot_o132_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).next = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> () + Send + Sync> }))),
            ..Default::default()
        })));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> Arc<GoCell<Option<__ptrSlot_Node>>> + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> Arc<GoCell<Option<__ptrSlot_Node>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(n.clone()) };
                __slot_v134 = __tmp_0.clone();
                *__slot_v136.lock().unwrap() = __tmp_1.lock().unwrap().take();
            };
            let mut __slot_s135 = { let __owned = tail.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
            { let __f_holder = (*__slot_s135.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v134.clone()) };
            { let new_val = __slot_v136.lock().unwrap().as_ref().unwrap().__go_value_clone(); *tail.lock().unwrap() = Some(new_val); };
        }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    let mut n = (*__cell_head_16.lock().unwrap().as_ref().unwrap()).v.clone();
    while { let __nil_result = (*n.lock().unwrap()).is_some(); __nil_result } {
        print!("{}{}", format!("{}", (*{ let __field = (*n.lock().unwrap().as_ref().unwrap()).v.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", " ".to_string()));
        { let new_val = (*n.lock().unwrap().as_ref().unwrap()).next.clone(); n = new_val; };
    }
    println!();

    let mut found: Arc<GoCell<Option<Node>>> = Arc::new(GoCell::new(None));
    let mut __cell_found_17 = Arc::new(GoCell::new(Some(AnonymousStruct5 { v: found.clone() })));
    let __cell_found_17_closure_clone = __cell_found_17.clone(); let mut slot = Arc::new(GoCell::new(Some(__ptrSlot_Node {
        get: Arc::new(GoCell::new(Some({ let __cell_found_17_closure_clone_closure_clone = __cell_found_17_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<Node>>> {
        return (*__cell_found_17_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<Node>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_found_17_closure_clone_closure_clone = __cell_found_17_closure_clone.clone(); Arc::new(move |__slot_v137: Arc<GoCell<Option<Node>>>| {
        { let new_val = __slot_v137.clone(); (*__cell_found_17_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
    {
        let mut __slot_v138: Arc<GoCell<Option<Node>>> = Arc::new(GoCell::new(None));
        let mut __slot_v140: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
        { let (__tmp_0, __tmp_1) = lookup(Arc::new(GoCell::new(Some("abc".to_string())))); __slot_v138 = __tmp_0.clone(); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *__slot_v140.lock().unwrap() = __moved_tmp_1; };
        let mut __slot_s139 = { let __owned = slot.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s139.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v138.clone()) };
        { let __rhs_holder = __slot_v140.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
    }
    println!("{} {}", format!("{}", (*(*{ let __base = (*__cell_found_17.lock().unwrap().as_ref().unwrap()).v.clone(); __base }.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    {
        let mut __slot_v141: Arc<GoCell<Option<Node>>> = Arc::new(GoCell::new(None));
        let mut __slot_v143: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
        { let (__tmp_0, __tmp_1) = lookup(Arc::new(GoCell::new(Some("".to_string())))); __slot_v141 = __tmp_0.clone(); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *__slot_v143.lock().unwrap() = __moved_tmp_1; };
        let mut __slot_s142 = { let __owned = slot.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s142.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<Node>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v141.clone()) };
        { let __rhs_holder = __slot_v143.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
    }
    println!("{} {}", format!("{}", { let __nil_target = (*__cell_found_17.lock().unwrap().as_ref().unwrap()).v.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));

    let __cell_m_15_closure_clone = __cell_m_15.clone(); let mut pm = Arc::new(GoCell::new(Some(__ptrSlot_map_string_int {
        get: Arc::new(GoCell::new(Some({ let __cell_m_15_closure_clone_closure_clone = __cell_m_15_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
        return (*__cell_m_15_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_m_15_closure_clone_closure_clone = __cell_m_15_closure_clone.clone(); Arc::new(move |__slot_v144: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>| {
        { let new_val = __slot_v144.clone(); (*__cell_m_15_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    {
        let mut __slot_v145: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        let mut __slot_v147: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        {
            let __tmp_0 = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("first".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
            let __tmp_1 = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("second".to_string(), Arc::new(GoCell::new(Some(2i64))))]))));
            __slot_v145 = __tmp_0;
            __slot_v147 = __tmp_1;
        };
        let mut __slot_s146 = { let __owned = pm.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s146.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v145.clone()) };
        { let new_val = __slot_v147.clone(); (*__cell_m_15.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }
    println!("{}", format!("{}", format_map(&(*__cell_m_15.lock().unwrap().as_ref().unwrap()).v)));
    let mut tag: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));
    {
        let mut __slot_v148: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        let mut __slot_v150: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some(String::new())));
        {
            let __tmp_0 = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("third".to_string(), Arc::new(GoCell::new(Some(3i64))))]))));
            let __tmp_1 = "t".to_string();
            __slot_v148 = __tmp_0;
            *__slot_v150.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s149 = { let __owned = pm.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s149.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v148.clone()) };
        { let new_val = __slot_v150.lock().unwrap().as_ref().unwrap().clone(); *tag.lock().unwrap() = Some(new_val); };
    }
    println!("{} {}", format!("{}", format_map(&(*__cell_m_15.lock().unwrap().as_ref().unwrap()).v)), format!("{}", { let __v = (*tag.lock().unwrap().as_ref().unwrap()).clone(); __v }));

    let mut mm = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("old".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
    let mut __cell_mm_18 = Arc::new(GoCell::new(Some(AnonymousStruct4 { v: mm.clone() })));
    let __cell_mm_18_closure_clone = __cell_mm_18.clone(); let mut pmm = Arc::new(GoCell::new(Some(__ptrSlot_map_string_int {
        get: Arc::new(GoCell::new(Some({ let __cell_mm_18_closure_clone_closure_clone = __cell_mm_18_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
        return (*__cell_mm_18_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_mm_18_closure_clone_closure_clone = __cell_mm_18_closure_clone.clone(); Arc::new(move |__slot_v151: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>| {
        { let new_val = __slot_v151.clone(); (*__cell_mm_18_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    {
        let mut __slot_v152: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        let mut __slot_v154: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("new".to_string(), Arc::new(GoCell::new(Some(2i64))))]))));
            let __tmp_1 = 3;
            __slot_v152 = __tmp_0;
            *__slot_v154.lock().unwrap() = Some(__tmp_1);
        };
        let mut __slot_s153 = { let __owned = pmm.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o155 = (*__cell_mm_18.lock().unwrap().as_ref().unwrap()).v.clone();
        let mut __slot_o156: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some("x".to_string())));
        { let __f_holder = (*__slot_s153.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v152.clone()) };
        { let __map_key = ({ let __v = (*__slot_o156.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some((*__slot_v154.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o155.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{}", format!("{}", format_map(&(*__cell_mm_18.lock().unwrap().as_ref().unwrap()).v)));
    let mut bx: Arc<GoCell<Option<r#box>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut pb = { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |__slot_o157: Arc<GoCell<Option<r#box>>>| -> Arc<GoCell<Option<__ptrSlot_map_string_int>>> {
        let __slot_o157_closure_clone = __slot_o157.clone(); return Arc::new(GoCell::new(Some(__ptrSlot_map_string_int {
            get: Arc::new(GoCell::new(Some({ let __slot_o157_closure_clone_closure_clone = __slot_o157_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
        return (*__slot_o157_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).m.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> + Send + Sync> }))),
            set: Arc::new(GoCell::new(Some({ let __slot_o157_closure_clone_closure_clone = __slot_o157_closure_clone.clone(); Arc::new(move |__slot_v158: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>| {
        { let new_val = __slot_v158.clone(); (*__slot_o157_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).m = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> }))),
            ..Default::default()
        })));
    }) as Arc<dyn Fn(Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<__ptrSlot_map_string_int>>> + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<r#box>>>) -> Arc<GoCell<Option<__ptrSlot_map_string_int>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(bx.clone()) };
    { let new_val = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([])))); (*bx.lock().unwrap().as_mut().unwrap()).m = new_val; };
    let mut arr = Arc::new(GoCell::new(Some([0, 0])));
    {
        let mut __slot_v159: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        let mut __slot_v161: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        let mut __slot_v163: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        {
            let __tmp_0 = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("z".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
            let __tmp_1 = 9;
            let __tmp_2 = 4;
            __slot_v159 = __tmp_0;
            *__slot_v161.lock().unwrap() = Some(__tmp_1);
            *__slot_v163.lock().unwrap() = Some(__tmp_2);
        };
        let mut __slot_s160 = { let __owned = pb.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        let mut __slot_o162: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(1)));
        let mut __slot_o164 = (*bx.lock().unwrap().as_ref().unwrap()).m.clone();
        let mut __slot_o165: Arc<GoCell<Option<String>>> = Arc::new(GoCell::new(Some("y".to_string())));
        { let __f_holder = (*__slot_s160.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v159.clone()) };
        { let __idx = ({ let __v = (*__slot_o162.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v161.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*arr.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let __map_key = ({ let __v = (*__slot_o165.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __map_value = Arc::new(GoCell::new(Some((*__slot_v163.lock().unwrap().as_ref().unwrap()).clone()))); (*__slot_o164.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }
    println!("{} {}", format!("{}", format_map(&(*bx.lock().unwrap().as_ref().unwrap()).m)), format!("{}", format_slice(&arr)));

    let mut order = Arc::new(GoCell::new(Some(vec![0i64, 0i64])));
    {
        let mut __slot_c169 = f();
        let mut __slot_c172 = g();
        let mut __slot_v166: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
        let mut __slot_v170: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        {
            let __tmp_0 = 7;
            let __tmp_1 = Arc::new(GoCell::new(None));
            *__slot_v166.lock().unwrap() = Some(__tmp_0);
            __slot_v170 = __tmp_1;
        };
        let mut __slot_o167 = Arc::new(GoCell::new(order.lock().unwrap().clone()));
        let mut __slot_o168 = Arc::new(GoCell::new(Some(__slot_c169)));
        let mut __slot_s171 = { let __owned = __slot_c172.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __idx = ({ let __v = (*__slot_o168.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __rhs = { let __v = (*__slot_v166.lock().unwrap().as_ref().unwrap()).clone(); __v }; (*__slot_o167.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
        { let __f_holder = (*__slot_s171.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v170.clone()) };
    }
    println!("{} {} {}", format!("{}", format_slice(&order)), format!("{}", { let __nil_result = (*global.lock().unwrap()).is_none(); __nil_result }), format!("{}", format_slice(&calls.clone())));

    let mut counts = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("k".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
    let mut __cell_counts_19 = Arc::new(GoCell::new(Some(AnonymousStruct4 { v: counts.clone() })));
    let __cell_counts_19_closure_clone = __cell_counts_19.clone(); let mut pc = Arc::new(GoCell::new(Some(__ptrSlot_map_string_int {
        get: Arc::new(GoCell::new(Some({ let __cell_counts_19_closure_clone_closure_clone = __cell_counts_19_closure_clone.clone(); Arc::new(move || -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> {
        return (*__cell_counts_19_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone();
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> + Send + Sync> }))),
        set: Arc::new(GoCell::new(Some({ let __cell_counts_19_closure_clone_closure_clone = __cell_counts_19_closure_clone.clone(); Arc::new(move |__slot_v173: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>| {
        { let new_val = __slot_v173.clone(); (*__cell_counts_19_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
    }) as Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> }))),
        ..Default::default()
    })));
    {
        let mut __slot_v174: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
        { let (__tmp_0, __tmp_1) = { let __map = { let __map_holder = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>>::from([("o".to_string(), Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("z".to_string(), Arc::new(GoCell::new(Some(9i64))))])))))])))).clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; match __map.as_ref().and_then(|__map| __map.get(&"o".to_string())) { /* MAP_COMMA_OK */ Some(v) => (v.clone(), true), None => (Default::default(), false) } }; __slot_v174 = __tmp_0; };
        let mut __slot_s175 = { let __owned = pc.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) };
        { let __f_holder = (*__slot_s175.lock().unwrap().as_ref().unwrap()).set.clone(); let __f: Arc<dyn Fn(Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>) -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(__slot_v174.clone()) };
    }
    println!("{}", format!("{}", format_map(&(*__cell_counts_19.lock().unwrap().as_ref().unwrap()).v)));
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
    pub v: Arc<GoCell<Option<i64>>>,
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


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct2 {
    pub items: Arc<GoCell<Option<Vec<i64>>>>,
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.items));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct AnonymousStruct3 {
    pub k: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>,
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.k.clone();
        Self {
            k: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", match self.k.lock().unwrap().as_ref() { Some(__v) => format_any_nested(__v.as_ref()), None => "<nil>".to_string() });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct4 {
    pub v: Arc<GoCell<Option<BTreeMap<String, Arc<GoCell<Option<i64>>>>>>>,
}
impl AnonymousStruct4 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.v.clone();
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct4 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_map(&self.v));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct5 {
    pub v: Arc<GoCell<Option<Node>>>,
}
impl AnonymousStruct5 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.v.clone();
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct5 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.v.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
