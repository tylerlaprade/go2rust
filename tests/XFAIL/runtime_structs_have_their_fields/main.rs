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
    } else if let Some(v) = value.downcast_ref::<AnonymousStruct1>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() {
        match (*v.lock().unwrap()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<other>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<pair__int8__atomic_Bool>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<pair__int8__atomic_Int32>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<pair__int8__atomic_Int64>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<pair__int8__atomic_Pointer_int>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<pair__int8__sync_Mutex>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<pair__int8__unique_Handle_string>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
}

/// A key of a map[any]V: a copy of the value the interface holds, or None
/// for the nil interface. Keys compare and order by dynamic type and value.
/// The second field is 0, but for a NaN, which is equal to no key, not even
/// another NaN: each NaN key gets a number of its own.
struct GoAnyKey(pub Option<Box<dyn Any + Send + Sync>>, pub u64);

#[allow(dead_code)]
impl GoAnyKey {
    /// The key of the interface value cell holds.
    fn new(__map_is_empty: bool, __cell: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Self {
        let __value = match Arc::try_unwrap(__cell) {
            Ok(__owned) => __owned.into_inner().unwrap(),
            Err(__shared) => __shared.lock().unwrap().as_ref().map(|__value| go_any_clone(__value.as_ref())),
        };
        if let Some(__value) = __value.as_ref() {
            go_any_key_check(__map_is_empty, __value.as_ref());
        }
        let __nan = __value.as_ref().map_or(false, |__value| {
            __value.downcast_ref::<f64>().map_or(false, |__f| __f.is_nan()) || __value.downcast_ref::<f32>().map_or(false, |__f| __f.is_nan())
        });
        if !__nan {
            return GoAnyKey(__value, 0);
        }
        static __GO_ANY_KEY_NAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        GoAnyKey(__value, __GO_ANY_KEY_NAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }

    /// Panics as Go does for a key whose type it cannot hash.
    fn unhashable(__map_is_empty: bool, __type: &str) -> Self {
        go_any_key_unhashable(__map_is_empty, __type)
    }

    /// The interface value the key holds, in a cell of its own, as a
    /// range over the map gives it.
    fn value(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        Arc::new(GoCell::new(self.0.as_ref().map(|__value| go_any_clone(__value.as_ref()))))
    }
}

impl Clone for GoAnyKey {
    fn clone(&self) -> Self {
        GoAnyKey(self.0.as_ref().map(|__value| go_any_clone(__value.as_ref())), self.1)
    }
}

impl PartialEq for GoAnyKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for GoAnyKey {}

impl PartialOrd for GoAnyKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for GoAnyKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (&self.0, &other.0) {
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (Some(_), None) => std::cmp::Ordering::Greater,
            (Some(left), Some(right)) => go_any_key_cmp(left.as_ref(), right.as_ref()).then(self.1.cmp(&other.1)),
        }
    }
}

impl std::fmt::Display for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            None => write!(f, "<nil>"),
            Some(__value) => write!(f, "{}", format_any(__value.as_ref())),
        }
    }
}

impl std::fmt::Debug for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

fn go_any_key_unhashable(map_is_empty: bool, name: &str) -> ! {
    if map_is_empty {
        panic!("hash of unhashable type: {}", name)
    }
    panic!("runtime error: hash of unhashable type {}", name)
}

/// Panics as Go does for a key whose dynamic type it cannot hash.
fn go_any_key_check(map_is_empty: bool, value: &(dyn Any + Send + Sync)) {
    if value.is::<runtime_Frames>() { go_any_key_unhashable(map_is_empty, "runtime.Frames"); }
    if value.is::<sync_Map>() { go_any_key_unhashable(map_is_empty, "sync.Map"); }
    if value.is::<sync_Pool>() { go_any_key_unhashable(map_is_empty, "sync.Pool"); }
    let _ = (map_is_empty, value);
}

fn go_any_key_cmp(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> std::cmp::Ordering {
    if left.type_id() != right.type_id() {
        return left.type_id().cmp(&right.type_id());
    }
    if let Some(v) = left.downcast_ref::<i32>() { return v.cmp(right.downcast_ref::<i32>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i64>() { return v.cmp(right.downcast_ref::<i64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i8>() { return v.cmp(right.downcast_ref::<i8>().unwrap()); }
    if let Some(v) = left.downcast_ref::<i16>() { return v.cmp(right.downcast_ref::<i16>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u32>() { return v.cmp(right.downcast_ref::<u32>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u64>() { return v.cmp(right.downcast_ref::<u64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u8>() { return v.cmp(right.downcast_ref::<u8>().unwrap()); }
    if let Some(v) = left.downcast_ref::<u16>() { return v.cmp(right.downcast_ref::<u16>().unwrap()); }
    if let Some(v) = left.downcast_ref::<usize>() { return v.cmp(right.downcast_ref::<usize>().unwrap()); }
    if let Some(v) = left.downcast_ref::<isize>() { return v.cmp(right.downcast_ref::<isize>().unwrap()); }
    if let Some(v) = left.downcast_ref::<String>() { return v.cmp(right.downcast_ref::<String>().unwrap()); }
    if let Some(v) = left.downcast_ref::<&'static str>() { return v.cmp(right.downcast_ref::<&'static str>().unwrap()); }
    if let Some(v) = left.downcast_ref::<bool>() { return v.cmp(right.downcast_ref::<bool>().unwrap()); }
    if let Some(v) = left.downcast_ref::<char>() { return v.cmp(right.downcast_ref::<char>().unwrap()); }
    if let Some(v) = left.downcast_ref::<f64>() { return v.go_key_cmp(right.downcast_ref::<f64>().unwrap()); }
    if let Some(v) = left.downcast_ref::<f32>() { return v.go_key_cmp(right.downcast_ref::<f32>().unwrap()); }
    if let Some(v) = left.downcast_ref::<AnonymousStruct1>() { let r = right.downcast_ref::<AnonymousStruct1>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoAtomicPointer<i64>>() { let r = right.downcast_ref::<GoAtomicPointer<i64>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoCond>() { let r = right.downcast_ref::<GoCond>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoMutex>() { let r = right.downcast_ref::<GoMutex>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoOnce>() { let r = right.downcast_ref::<GoOnce>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoRWMutex>() { let r = right.downcast_ref::<GoRWMutex>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<WaitGroup>() { let r = right.downcast_ref::<WaitGroup>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Bool>() { let r = right.downcast_ref::<atomic_Bool>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Int32>() { let r = right.downcast_ref::<atomic_Int32>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Int64>() { let r = right.downcast_ref::<atomic_Int64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Uintptr>() { let r = right.downcast_ref::<atomic_Uintptr>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Value>() { let r = right.downcast_ref::<atomic_Value>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<other>() { let r = right.downcast_ref::<other>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<pair__int8__atomic_Bool>() { let r = right.downcast_ref::<pair__int8__atomic_Bool>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<pair__int8__atomic_Int32>() { let r = right.downcast_ref::<pair__int8__atomic_Int32>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<pair__int8__atomic_Int64>() { let r = right.downcast_ref::<pair__int8__atomic_Int64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<pair__int8__atomic_Pointer_int>() { let r = right.downcast_ref::<pair__int8__atomic_Pointer_int>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<pair__int8__sync_Mutex>() { let r = right.downcast_ref::<pair__int8__sync_Mutex>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<pair__int8__unique_Handle_string>() { let r = right.downcast_ref::<pair__int8__unique_Handle_string>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_BlockProfileRecord>() { let r = right.downcast_ref::<runtime_BlockProfileRecord>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_Cleanup>() { let r = right.downcast_ref::<runtime_Cleanup>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_Frame>() { let r = right.downcast_ref::<runtime_Frame>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_Func>() { let r = right.downcast_ref::<runtime_Func>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_MemProfileRecord>() { let r = right.downcast_ref::<runtime_MemProfileRecord>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_PanicNilError>() { let r = right.downcast_ref::<runtime_PanicNilError>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_Pinner>() { let r = right.downcast_ref::<runtime_Pinner>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_StackRecord>() { let r = right.downcast_ref::<runtime_StackRecord>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_TypeAssertionError>() { let r = right.downcast_ref::<runtime_TypeAssertionError>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<unique_Handle<i64>>() { let r = right.downcast_ref::<unique_Handle<i64>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    panic!("runtime error: hash of unhashable type")
}

/// The order of keys that are floats, or arrays of them. -0 and +0 are one
/// key, and a NaN orders before the numbers, as fmt sorts a map's keys to
/// print it; an array orders element by element. This is a total order, so
/// a key holding a NaN is found where the map put it.
trait GoAnyKeyFloats {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering;
    #[allow(dead_code)]
    fn go_key_has_nan(&self) -> bool;
}

impl GoAnyKeyFloats for f64 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
}

impl GoAnyKeyFloats for f32 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
}

/// Orders two values of a type by its Ord, or by its PartialOrd when it has
/// none, as a struct with a float field has, or panics for a type with
/// neither. Two values that PartialOrd can't order, as one holding a NaN,
/// order by their text.
/// Method lookup takes the impl on the fewest references first.
struct GoAnyCmpProbe<'a, T>(&'a T, &'a T);

trait GoAnyCmpByOrd {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T: Ord> GoAnyCmpByOrd for &&GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering { self.0.cmp(self.1) }
}

#[allow(dead_code)]
trait GoAnyCmpByPartialOrd {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T: PartialOrd + std::fmt::Debug> GoAnyCmpByPartialOrd for &GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering {
        // A value holding a NaN orders by its text, so it stays apart from
        // one of numbers.
        self.0.partial_cmp(self.1).unwrap_or_else(|| format!("{:?}", self.0).cmp(&format!("{:?}", self.1)))
    }
}

#[allow(dead_code)]
trait GoAnyCmpUnordered {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T> GoAnyCmpUnordered for GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering { panic!("runtime error: hash of unhashable type") }
}

/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

/// The Go func value a func-typed expression holds, or None for a nil func.
/// A copy of a func value is a clone of the same closure.
trait GoFuncValue {
    type Func: ?Sized;
    fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>>;
}

macro_rules! impl_go_func_value {
    ($(($($arg:ident),*)),* $(,)?) => { $(
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { Some(self.clone()) }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for Option<std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync>> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { self.clone() }
        }
        impl<R: 'static, $($arg: 'static),*> GoFuncValue for std::sync::Arc<GoCell<Option<std::sync::Arc<dyn Fn($($arg),*) -> R + Send + Sync>>>> {
            type Func = dyn Fn($($arg),*) -> R + Send + Sync;
            fn go_func_value(&self) -> Option<std::sync::Arc<Self::Func>> { self.lock().unwrap().clone() }
        }
    )* };
}
impl_go_func_value!((), (A0), (A0, A1), (A0, A1, A2), (A0, A1, A2, A3), (A0, A1, A2, A3, A4), (A0, A1, A2, A3, A4, A5), (A0, A1, A2, A3, A4, A5, A6), (A0, A1, A2, A3, A4, A5, A6, A7), (A0, A1, A2, A3, A4, A5, A6, A7, A8), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10), (A0, A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11));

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
    if let Some(v) = value.downcast_ref::<AnonymousStruct1>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoAtomicPointer<i64>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoCond>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoMutex>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoOnce>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoRWMutex>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<WaitGroup>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Bool>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Int32>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Int64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Uintptr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Value>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<other>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pair__int8__atomic_Bool>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pair__int8__atomic_Int32>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pair__int8__atomic_Int64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pair__int8__atomic_Pointer_int>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pair__int8__sync_Mutex>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<pair__int8__unique_Handle_string>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_BlockProfileRecord>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Cleanup>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Frame>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Frames>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Func>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_MemProfileRecord>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_PanicNilError>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Pinner>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_StackRecord>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_TypeAssertionError>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<sync_Map>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<sync_Pool>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<unique_Handle<i64>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

thread_local! {
    static GO_FORMAT_PLUS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[allow(dead_code)]
struct GoFormatPlusRestore(bool);

impl Drop for GoFormatPlusRestore {
    fn drop(&mut self) {
        GO_FORMAT_PLUS.with(|__flag| __flag.set(self.0));
    }
}

/// Runs __print with %+v's flag set to __plus, as Go prints what it holds.
#[allow(dead_code)]
fn go_format_plus<R>(__plus: bool, __print: impl FnOnce() -> R) -> R {
    let _restore = GoFormatPlusRestore(GO_FORMAT_PLUS.with(|__flag| __flag.replace(__plus)));
    __print()
}

#[allow(dead_code)]
fn go_format_plus_active() -> bool {
    GO_FORMAT_PLUS.with(|__flag| __flag.get())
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
    if val.is::<AnonymousStruct1>() { return "main.other" }
    if val.is::<GoCond>() { return "sync.Cond" }
    if val.is::<GoMutex>() { return "sync.Mutex" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<GoOnce>() { return "sync.Once" }
    if val.is::<GoRWMutex>() { return "sync.RWMutex" }
    if val.is::<WaitGroup>() { return "sync.WaitGroup" }
    if val.is::<atomic_Bool>() { return "atomic.Bool" }
    if val.is::<atomic_Int32>() { return "atomic.Int32" }
    if val.is::<atomic_Int64>() { return "atomic.Int64" }
    if val.is::<atomic_Uintptr>() { return "atomic.Uintptr" }
    if val.is::<atomic_Value>() { return "atomic.Value" }
    if val.is::<other>() { return "main.other" }
    if val.is::<pair__int8__atomic_Bool>() { return "main.pair[int8,atomic.Bool]" }
    if val.is::<pair__int8__atomic_Int32>() { return "main.pair[int8,atomic.Int32]" }
    if val.is::<pair__int8__atomic_Int64>() { return "main.pair[int8,atomic.Int64]" }
    if val.is::<pair__int8__atomic_Pointer_int>() { return "main.pair[int8,atomic.Pointer[int]]" }
    if val.is::<pair__int8__sync_Mutex>() { return "main.pair[int8,sync.Mutex]" }
    if val.is::<pair__int8__unique_Handle_string>() { return "main.pair[int8,unique.Handle[string]]" }
    if val.is::<runtime_BlockProfileRecord>() { return "runtime.BlockProfileRecord" }
    if val.is::<runtime_Cleanup>() { return "runtime.Cleanup" }
    if val.is::<runtime_Frame>() { return "runtime.Frame" }
    if val.is::<runtime_Frames>() { return "runtime.Frames" }
    if val.is::<runtime_Func>() { return "runtime.Func" }
    if val.is::<runtime_MemProfileRecord>() { return "runtime.MemProfileRecord" }
    if val.is::<runtime_PanicNilError>() { return "runtime.PanicNilError" }
    if val.is::<runtime_Pinner>() { return "runtime.Pinner" }
    if val.is::<runtime_StackRecord>() { return "runtime.StackRecord" }
    if val.is::<runtime_TypeAssertionError>() { return "runtime.TypeAssertionError" }
    if val.is::<sync_Map>() { return "sync.Map" }
    if val.is::<sync_Pool>() { return "sync.Pool" }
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


#[derive(Debug, Clone)]
pub struct reflect_Method {
    pub name: Arc<GoCell<Option<String>>>,
    pub r#type: Arc<GoCell<Option<reflect_Type>>>,
}

impl Default for reflect_Method {
    fn default() -> Self {
        Self {
            name: Arc::new(GoCell::new(Some(String::new()))),
            r#type: Default::default(),
        }
    }
}

impl std::fmt::Display for reflect_Method {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_Method>")
    }
}


impl reflect_Method {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Clone)]
pub struct reflect_Type {
    pub __go_id: usize,
    pub __go_value: Arc<dyn std::any::Any + Send + Sync>,
}

impl reflect_Type {
    pub fn __go_from<T: 'static + Send + Sync>(value: T) -> Self {
        Self { __go_id: __go_next_external_interface_id(), __go_value: Arc::new(value) }
    }
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.__go_value.as_ref().downcast_ref::<T>()
    }
}

impl Default for reflect_Type {
    fn default() -> Self {
        Self { __go_id: 0, __go_value: Arc::new(()) }
    }
}

impl std::fmt::Debug for reflect_Type {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_Type>")
    }
}

impl std::fmt::Display for reflect_Type {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_Type>")
    }
}

impl PartialEq for reflect_Type {
    fn eq(&self, other: &Self) -> bool {
        self.__go_id == other.__go_id
    }
}

impl Eq for reflect_Type {}

impl PartialOrd for reflect_Type {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for reflect_Type {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.__go_id.cmp(&other.__go_id)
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
    pub fn addr(&self) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.addr bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn call<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        panic!("reflect_Value.call bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn elem(&self) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.elem bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn field<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.field bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn int(&self) -> i64 {
        panic!("reflect_Value.int bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn is_nil(&self) -> bool {
        panic!("reflect_Value.is_nil bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn method_by_name<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.method_by_name bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn num_method(&self) -> i64 {
        panic!("reflect_Value.num_method bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn r#type(&self) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("reflect_Value.r#type bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn uint(&self) -> u64 {
        panic!("reflect_Value.uint bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn unsafe_pointer(&self) -> Arc<GoCell<Option<usize>>> {
        panic!("reflect_Value.unsafe_pointer bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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
}


#[derive(Debug, Clone)]
pub struct runtime_Frame {
    pub function: Arc<GoCell<Option<String>>>,
}

impl Default for runtime_Frame {
    fn default() -> Self {
        Self {
            function: Arc::new(GoCell::new(Some(String::new()))),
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


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct runtime_StackRecord;

impl std::fmt::Display for runtime_StackRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<runtime_StackRecord>")
    }
}


impl runtime_StackRecord {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct sync_Pool;

impl std::fmt::Display for sync_Pool {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<sync_Pool>")
    }
}


impl sync_Pool {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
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


pub mod reflect {
    use super::*;
    pub fn deep_equal<T0, T1>(_arg0: T0, _arg1: T1) -> bool {
        panic!("deep_equal bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn new_at<T0, T1>(_arg0: T0, _arg1: T1) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("new_at bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn pointer_to<T0>(_arg0: T0) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("pointer_to bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn type_for<T>() -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("type_for bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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

    pub fn gosched() {
        std::thread::yield_now();
    }
}


pub mod unique {
    use super::*;
    pub fn make<T>(_arg0: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<unique_Handle<T>>>> {
        panic!("make bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Clone)]
pub struct server {
    pub mu: GoMutex,
    pub rw: GoRWMutex,
    pub wg: WaitGroup,
    pub once: GoOnce,
    pub hits: Arc<GoCell<Option<atomic_Int64>>>,
    pub ready: Arc<GoCell<Option<atomic_Bool>>>,
    pub last: Arc<GoCell<Option<atomic_Value>>>,
    pub next: Arc<GoCell<Option<GoAtomicPointer<server>>>>,
}

impl server {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.mu.clone();
        let __go_clone_1_0 = self.rw.clone();
        let __go_clone_2_0 = self.wg.clone();
        let __go_clone_3_0 = self.once.clone();
        let __go_clone_4_0 = { let __guard = self.hits.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_5_0 = { let __guard = self.ready.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_6_0 = { let __guard = self.last.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_7_0 = { let __guard = self.next.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            mu: __go_clone_0_0,
            rw: __go_clone_1_0,
            wg: __go_clone_2_0,
            once: __go_clone_3_0,
            hits: __go_clone_4_0,
            ready: __go_clone_5_0,
            last: __go_clone_6_0,
            next: __go_clone_7_0,
        }
    }
}


impl Default for server {
    fn default() -> Self {
        let __go_default_0_0 = GoMutex::new();
        let __go_default_1_0 = GoRWMutex::new();
        let __go_default_2_0 = WaitGroup::new();
        let __go_default_3_0 = GoOnce::new();
        let __go_default_4_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_5_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_6_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_7_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            mu: __go_default_0_0,
            rw: __go_default_1_0,
            wg: __go_default_2_0,
            once: __go_default_3_0,
            hits: __go_default_4_0,
            ready: __go_default_5_0,
            last: __go_default_6_0,
            next: __go_default_7_0,
        }
    }
}

impl std::fmt::Display for server {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.hits.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.hits.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.ready.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.ready.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_2 = if __go_plus { format!("{:#}", (*self.last.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.last.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_3 = if __go_plus { format!("{:#}", (*self.next.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.next.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{hits:{} ready:{} last:{} next:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3);
        }
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}
impl PartialEq for server {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.mu.lock().unwrap().as_ref().cloned() }; let __right = { other.mu.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.rw.lock().unwrap().as_ref().cloned() }; let __right = { other.rw.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.wg.lock().unwrap().as_ref().cloned() }; let __right = { other.wg.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.once.lock().unwrap().as_ref().cloned() }; let __right = { other.once.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.hits.lock().unwrap().as_ref().cloned() }; let __right = { other.hits.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.ready.lock().unwrap().as_ref().cloned() }; let __right = { other.ready.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.last.lock().unwrap().as_ref().cloned() }; let __right = { other.last.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.next.lock().unwrap().as_ref().cloned() }; let __right = { other.next.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for server {}

impl PartialOrd for server {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for server {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.mu.lock().unwrap().as_ref().cloned() };
            let __right = { other.mu.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.rw.lock().unwrap().as_ref().cloned() };
            let __right = { other.rw.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.wg.lock().unwrap().as_ref().cloned() };
            let __right = { other.wg.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.once.lock().unwrap().as_ref().cloned() };
            let __right = { other.once.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.hits.lock().unwrap().as_ref().cloned() };
            let __right = { other.hits.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.ready.lock().unwrap().as_ref().cloned() };
            let __right = { other.ready.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.last.lock().unwrap().as_ref().cloned() };
            let __right = { other.last.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.next.lock().unwrap().as_ref().cloned() };
            let __right = { other.next.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


pub trait namer: std::fmt::Display + Any {
    fn __go_clone_box_namer(&self) -> Box<dyn namer + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_namer(&self, other: &(dyn namer + Send + Sync)) -> bool;
    fn name(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn namer + Send + Sync> {
    fn clone(&self) -> Self {
        namer::__go_clone_box_namer(self.as_ref())
    }
}

#[derive(Clone)]
pub struct namerAsAnonymousInterface2(pub Box<dyn namer + Send + Sync>);

impl std::fmt::Display for namerAsAnonymousInterface2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface2 for namerAsAnonymousInterface2 {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn namer + Send + Sync>>()) {
            return (*self.0).__go_eq_namer(__other.as_ref());
        }
        if AnonymousInterface2::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface2 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface2(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        (*self.0).name()
    }
}

#[derive(Debug, Clone, Default)]
pub struct other {
}

impl other {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for other {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
impl PartialEq for other {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}

impl Eq for other {}

impl PartialOrd for other {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for other {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct pair__int8__sync_Mutex {
    pub a: Arc<GoCell<Option<i8>>>,
    pub b: GoMutex,
}

impl pair__int8__sync_Mutex {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = self.b.clone();
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for pair__int8__sync_Mutex {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = GoMutex::new();
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__int8__sync_Mutex {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{a:{}}}", __go_fmt_0);
        }
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for pair__int8__sync_Mutex {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pair__int8__sync_Mutex {}

impl PartialOrd for pair__int8__sync_Mutex {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pair__int8__sync_Mutex {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct pair__int8__atomic_Int64 {
    pub a: Arc<GoCell<Option<i8>>>,
    pub b: Arc<GoCell<Option<atomic_Int64>>>,
}

impl pair__int8__atomic_Int64 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for pair__int8__atomic_Int64 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__int8__atomic_Int64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.b.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.b.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{a:{} b:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__int8__atomic_Int64 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pair__int8__atomic_Int64 {}

impl PartialOrd for pair__int8__atomic_Int64 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pair__int8__atomic_Int64 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct pair__int8__atomic_Int32 {
    pub a: Arc<GoCell<Option<i8>>>,
    pub b: Arc<GoCell<Option<atomic_Int32>>>,
}

impl pair__int8__atomic_Int32 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for pair__int8__atomic_Int32 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__int8__atomic_Int32 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.b.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.b.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{a:{} b:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__int8__atomic_Int32 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pair__int8__atomic_Int32 {}

impl PartialOrd for pair__int8__atomic_Int32 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pair__int8__atomic_Int32 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct pair__int8__atomic_Bool {
    pub a: Arc<GoCell<Option<i8>>>,
    pub b: Arc<GoCell<Option<atomic_Bool>>>,
}

impl pair__int8__atomic_Bool {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for pair__int8__atomic_Bool {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__int8__atomic_Bool {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.b.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.b.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{a:{} b:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__int8__atomic_Bool {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pair__int8__atomic_Bool {}

impl PartialOrd for pair__int8__atomic_Bool {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pair__int8__atomic_Bool {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct pair__int8__unique_Handle_string {
    pub a: Arc<GoCell<Option<i8>>>,
    pub b: Arc<GoCell<Option<unique_Handle<String>>>>,
}

impl pair__int8__unique_Handle_string {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for pair__int8__unique_Handle_string {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__int8__unique_Handle_string {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.b.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.b.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{a:{} b:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__int8__unique_Handle_string {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pair__int8__unique_Handle_string {}

impl PartialOrd for pair__int8__unique_Handle_string {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pair__int8__unique_Handle_string {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct pair__int8__atomic_Pointer_int {
    pub a: Arc<GoCell<Option<i8>>>,
    pub b: Arc<GoCell<Option<GoAtomicPointer<i64>>>>,
}

impl pair__int8__atomic_Pointer_int {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_1_0,
        }
    }
}


impl Default for pair__int8__atomic_Pointer_int {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            a: __go_default_0_0,
            b: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for pair__int8__atomic_Pointer_int {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.a.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.a.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.b.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.b.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{a:{} b:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for pair__int8__atomic_Pointer_int {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.a.lock().unwrap().as_ref().cloned() }; let __right = { other.a.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.b.lock().unwrap().as_ref().cloned() }; let __right = { other.b.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for pair__int8__atomic_Pointer_int {}

impl PartialOrd for pair__int8__atomic_Pointer_int {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for pair__int8__atomic_Pointer_int {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.a.lock().unwrap().as_ref().cloned() };
            let __right = { other.a.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.b.lock().unwrap().as_ref().cloned() };
            let __right = { other.b.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn is(&self, __arg0: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> bool;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

pub trait AnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn name(&self) -> Arc<GoCell<Option<String>>>;
}

impl Clone for Box<dyn AnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface2::__go_clone_box_anonymous_interface2(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AnonymousInterface2Asnamer(pub Box<dyn AnonymousInterface2 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface2Asnamer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl namer for AnonymousInterface2Asnamer {
    fn __go_clone_box_namer(&self) -> Box<dyn namer + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn namer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_namer(&self, other: &(dyn namer + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface2 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface2(__other.as_ref());
        }
        if namer::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to namer from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_namer(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        (*self.0).name()
    }
}

pub(crate) static kept_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Vec<GoMutex>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *kept_1.lock().unwrap() = Some(Vec::nil());
}


impl AnonymousInterface2 for runtime_Func {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        <runtime_Func>::name(self)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<runtime_Func>() {
            false
        } else {
            false
        }
    }
}

impl namer for runtime_Func {
    fn name(&self) -> Arc<GoCell<Option<String>>> {
        <runtime_Func>::name(self)
    }
    fn __go_clone_box_namer(&self) -> Box<dyn namer + Send + Sync> {
        Box::new(self.clone()) as Box<dyn namer + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_namer(&self, other: &(dyn namer + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<runtime_Func>() {
            false
        } else {
            false
        }
    }
}

pub fn caught(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut err: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(None));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut err_defer_captured = err.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut err_defer_captured = err_defer_captured.clone();
        if let Some(__shared) = go_any_store(&err_defer_captured, go_recover().clone()) { err_defer_captured = __shared; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        {
        *err.lock().unwrap() = None;;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return err.clone();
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
            err.clone()
        }
    }
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    println!("{} {}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), go_format_plus(false, || format!("{}", { let __text = match (caught(Arc::new(GoCell::new({ let __func_value = (*f.lock().unwrap()).clone(); __func_value })))).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })));
}

pub fn callers() -> Arc<GoCell<Option<Vec<usize>>>> {
    let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (3) as usize])));
    return Arc::new(GoCell::new(Some({
        let __seq_holder = pcs.clone();
        let __seq_guard = __seq_holder.lock().unwrap();
        let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
        let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
        std::mem::drop(__seq_guard);
        let __low = 0;
        let __high = (runtime::callers(2, pcs.clone())) as usize;
        let __max = __source_cap;
        __seq.reslice3_zeroed(__low, __high, __max)
    })));
}

pub fn show(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
    let mut t = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
    print!("{} size {} align {}:", format!("{}", { let __type_name = match x.lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name }), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).size()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).align()));
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_field(); __range_len }) as i64) {
        let mut f = (*t.lock().unwrap().as_ref().unwrap()).field(Arc::new(GoCell::new(Some(i))));
        print!(" {} {} {} {};", format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", go_format_plus(false, || match (*f.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() })), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).offset.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).pkg_path.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()));
    }
    println!();
}

pub fn shapes() {
    show(Arc::new(GoCell::new(Some(Box::new(pair__int8__sync_Mutex { a: Arc::new(GoCell::new(Some(0))), b: GoMutex::new() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(pair__int8__atomic_Int64 { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(pair__int8__atomic_Int32 { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(pair__int8__atomic_Bool { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(pair__int8__unique_Handle_string { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(pair__int8__atomic_Pointer_int { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(Default::default()))) }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(GoMutex { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(GoRWMutex { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(WaitGroup { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(GoOnce { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(sync_Pool { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(sync_Map { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(GoCond::new()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(atomic_Int32 { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(atomic_Int64 { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(atomic_Uintptr { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(atomic_Bool { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(atomic_Value { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(GoAtomicPointer::<i64> { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = unique::make(1); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_Frame { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_Frames { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_Func { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_MemProfileRecord { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_BlockProfileRecord { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_StackRecord { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_PanicNilError { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_TypeAssertionError { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_Pinner { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some(Box::new(runtime_Cleanup { ..Default::default() }) as Box<dyn Any + Send + Sync>))));
    println!("{} {} {} {} {} {} {} {} {} {} {}", go_format_plus(false, || format!("{}", GoMutex { ..Default::default() })), go_format_plus(false, || format!("{}", GoRWMutex { ..Default::default() })), go_format_plus(false, || format!("{}", WaitGroup { ..Default::default() })), go_format_plus(false, || format!("{}", GoOnce { ..Default::default() })), go_format_plus(false, || format!("{}", atomic_Int32 { ..Default::default() })), go_format_plus(false, || format!("{}", atomic_Bool { ..Default::default() })), go_format_plus(false, || format!("{}", atomic_Value { ..Default::default() })), go_format_plus(false, || format!("{}", GoAtomicPointer::<i64> { ..Default::default() })), go_format_plus(false, || format!("{}", runtime_Pinner { ..Default::default() })), go_format_plus(false, || format!("{}", runtime_Cleanup { ..Default::default() })), go_format_plus(false, || format!("{}", runtime_PanicNilError { ..Default::default() })));
    let mut n: Arc<GoCell<Option<atomic_Int64>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __recv = n.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.store(5 as i64); __result };
    print!("{} {}\n", format!("{}", go_format_plus(false, || format!("{}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }))), format!("{:#}", go_format_plus(true, || format!("{:#}", { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }))));
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    shapes();
    let mut s: Arc<GoCell<Option<server>>> = Arc::new(GoCell::new(Some(Default::default())));
    print!("{:#}\n", go_format_plus(true, || { let __text = match { let __pointee = (*s.clone().lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{:#}", __value), None => "<nil>".to_string() }; __text }));
    let __mutex_guard_source_2069 = (*s.lock().unwrap().as_ref().unwrap()).mu.clone(); let __mutex_guard_2069 = __mutex_guard_source_2069.guard();
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __sync_value }.r_lock();
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __sync_value }.r_lock();
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.add(3);
    { let __once = (*s.lock().unwrap().as_ref().unwrap()).once.clone(); __once.r#do(|| {
        println!("{} {}", format!("{}", "in once".to_string()), go_format_plus(false, || format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).once.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())));
    }); };
    (*(*s.lock().unwrap().as_ref().unwrap()).hits.lock().unwrap().as_mut().unwrap()).store(5 as i64);
    (*(*s.lock().unwrap().as_ref().unwrap()).ready.lock().unwrap().as_mut().unwrap()).store(true);
    (*(*s.lock().unwrap().as_ref().unwrap()).last.lock().unwrap().as_mut().unwrap()).store(Arc::new(GoCell::new(Some(Box::new("x".to_string()) as Box<dyn Any + Send + Sync>))));
    print!("{}\n{}\n", format!("{:#}", go_format_plus(true, || { let __text = match { let __pointee = (*s.clone().lock().unwrap()).clone(); __pointee } { Some(__value) => format!("&{:#}", __value), None => "<nil>".to_string() }; __text })), format!("{}", go_format_plus(false, || format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).mu.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()))));
    print!("{:?}\n", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).mu.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone());
    println!("{} {} {}", format!("{}", {
        let __recv = {
            let __recv = {
                let __recv = {
                    let __recv = {
                        let __recv = { let __reflect_target = s.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.server".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("mu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("rw".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("wg".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("once".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("hits".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("ready".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("last".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("next".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Mutex".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("mu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.RWMutex".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("w".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("writerSem".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("readerSem".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("readerCount".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("readerWait".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.WaitGroup".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("noCopy".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("state".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("sema".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Once".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("done".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("m".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Int64".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Bool".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Value".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Pointer[main.server]".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
                        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
                        __result
                    };
                    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                        0,
                    );
                    __result
                };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                    1,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                0,
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).int();
        __result
    }), format!("{}", (*Arc::new(GoCell::new(Some(std::mem::size_of::<server>()))).lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.server".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("mu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("rw".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("wg".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("once".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("hits".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("ready".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("last".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("next".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).size();
        __result
    }));
    let mut t: Arc<GoCell<Option<server>>> = Arc::new(GoCell::new(Some(Default::default())));
    println!("{} {} {} {}", format!("{}", reflect::deep_equal(s.clone(), t.clone())), format!("{}", reflect::deep_equal(Arc::new(GoCell::new(Some(server { mu: GoMutex::new(), rw: GoRWMutex::new(), wg: WaitGroup::new(), once: GoOnce::new(), hits: Arc::new(GoCell::new(Some(Default::default()))), ready: Arc::new(GoCell::new(Some(Default::default()))), last: Arc::new(GoCell::new(Some(Default::default()))), next: Arc::new(GoCell::new(Some(Default::default()))) }))), t.clone())), format!("{}", { let __tmp_x = { let __selector_holder = (*s.lock().unwrap().as_ref().unwrap()).mu.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = { let __selector_holder = (*t.lock().unwrap().as_ref().unwrap()).mu.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = { let __selector_holder = (*t.lock().unwrap().as_ref().unwrap()).mu.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = GoMutex { ..Default::default() }; __tmp_x == __tmp_y }));
    std::mem::drop(__mutex_guard_2069);
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __sync_value }.r_unlock();
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __sync_value }.r_unlock();
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __sync_value }.lock();
    println!("{}", go_format_plus(false, || format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())));
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __sync_value }.unlock();
    { let __sync_value = (*s.lock().unwrap().as_ref().unwrap()).wg.clone(); __sync_value }.add(-(3));
    println!("{} {} {}", go_format_plus(false, || format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).rw.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())), go_format_plus(false, || format!("{}", (*{ let __field = (*s.lock().unwrap().as_ref().unwrap()).wg.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())), format!("{}", { let __tmp_x = { let __selector_holder = (*s.lock().unwrap().as_ref().unwrap()).mu.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = { let __selector_holder = (*t.lock().unwrap().as_ref().unwrap()).mu.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __tmp_x == __tmp_y }));

    let mut wg = WaitGroup::new();
    wg.add(1);
    let mut done = WaitGroup::new();
    for _ in 0..((4) as i64) {
        let wg_closure_clone = wg.clone(); done.go(
            Arc::new(GoCell::new(Some(Arc::new(move || {
        wg_closure_clone.wait();
    }) as Arc<dyn Fn() -> () + Send + Sync>))),
        );
    }
    while {
        let __tmp_x = {
            let __recv = {
                let __recv = {
                    let __recv = {
                        let __recv = { let __reflect_target = wg.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.WaitGroup".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("noCopy".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("state".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("sema".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Uint64".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("uint32".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(10)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
                        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
                        __result
                    };
                    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                        1,
                    );
                    __result
                };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                    2,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).uint();
            __result
        };
        let __tmp_y = (((1 as u64) << (32 as u64)) + (4 as u64)) as u64;
        __tmp_x != __tmp_y
    } {
        runtime::gosched();
    }
    println!("{}", go_format_plus(false, || format!("{}", wg)));
    r#try(
        Arc::new(GoCell::new(Some("misuse".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        w.add(-(1));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    wg.done();
    done.wait();
    println!("{} {}", go_format_plus(false, || format!("{}", wg)), go_format_plus(false, || format!("{}", done)));
    r#try(
        Arc::new(GoCell::new(Some("overflow".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut w = WaitGroup::new();
        w.add(2147483648i64);
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );

    let mut c = GoCond::with_locker((*s.lock().unwrap().as_ref().unwrap()).mu.clone());
    c.signal();
    let mut d = Arc::new(GoCell::new(Some({ let __v = (*c.lock().unwrap().as_ref().unwrap()).clone(); __v })));
    println!("{}", format!("{}", { let __tmp_x = { let __selector_holder = c.l.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; let __tmp_y = { let __selector_holder = (*d.lock().unwrap().as_ref().unwrap()).l.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __tmp_x == __tmp_y }));
    r#try(Arc::new(GoCell::new(Some("signal".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = { let __recv = d.clone(); Arc::new(move || { let __recv_ptr: *mut GoCond = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoCond }; unsafe { &mut *__recv_ptr }.signal() }) as Arc<dyn Fn() -> () + Send + Sync> }; __arg_value }))));
    r#try(Arc::new(GoCell::new(Some("broadcast".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = { let __recv = d.clone(); Arc::new(move || { let __recv_ptr: *mut GoCond = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoCond }; unsafe { &mut *__recv_ptr }.broadcast() }) as Arc<dyn Fn() -> () + Send + Sync> }; __arg_value }))));
    r#try(Arc::new(GoCell::new(Some("wait".to_string()))), Arc::new(GoCell::new(Some({ let __arg_value = { let __recv = d.clone(); Arc::new(move || { let __recv_ptr: *mut GoCond = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoCond }; unsafe { &mut *__recv_ptr }.wait() }) as Arc<dyn Fn() -> () + Send + Sync> }; __arg_value }))));
    r#try(Arc::new(GoCell::new(Some("original".to_string()))), Arc::new(GoCell::new(Some({ let __recv = c.clone(); Arc::new(move || { __recv.broadcast() }) as Arc<dyn Fn() -> () + Send + Sync> }))));

    let mut keys = Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<i64>>>>::from([(GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(GoMutex { ..Default::default() }) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(1i64)))), (GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(atomic_Int32 { ..Default::default() }) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(2i64)))), (GoAnyKey::new(false, Arc::new(GoCell::new(Some(Box::new(runtime_StackRecord { ..Default::default() }) as Box<dyn Any + Send + Sync>)))), Arc::new(GoCell::new(Some(3i64))))]))));
    println!("{} {} {} {}", format!("{}", { let __map = { let __map_holder = keys.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(GoMutex { ..Default::default() }) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = keys.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(atomic_Int32 { ..Default::default() }) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", { let __map = { let __map_holder = keys.clone(); let __map_guard = __map_holder.lock().unwrap(); let __cloned = __map_guard.as_ref().cloned(); std::mem::drop(__map_guard); __cloned }; __map.as_ref().and_then(|__map| __map.get(&GoAnyKey::new(__map.is_empty(), Arc::new(GoCell::new(Some(Box::new(runtime_StackRecord { ..Default::default() }) as Box<dyn Any + Send + Sync>)))))).map(|__v| __v.lock().unwrap().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", ({ let __len = (*keys.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    let keys_closure_clone = keys.clone(); r#try(
        Arc::new(GoCell::new(Some("key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __map_holder = keys_closure_clone.clone(); let __key = { let _ = Arc::new(GoCell::new(Some(Box::new(sync_Pool { ..Default::default() }) as Box<dyn Any + Send + Sync>))); GoAnyKey::unhashable(false, "sync.Pool") }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    let keys_closure_clone = keys.clone(); r#try(
        Arc::new(GoCell::new(Some("map key".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __map_holder = keys_closure_clone.clone(); let __key = { let _ = Arc::new(GoCell::new(Some(Box::new(sync_Map { ..Default::default() }) as Box<dyn Any + Send + Sync>))); GoAnyKey::unhashable(false, "sync.Map") }; let mut __map_guard = __map_holder.lock().unwrap(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Arc::new(GoCell::new(Some(0)))); let mut __value = __entry.lock().unwrap(); * __value = Some((*__value.as_ref().unwrap()).clone() + 1); }
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    for x in &vec![
        Box::new(GoMutex { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(GoRWMutex { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(WaitGroup { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(GoOnce { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(sync_Pool { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(sync_Map { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(GoCond::new()) as Box<dyn Any + Send + Sync>,
        Box::new(atomic_Value { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(unique_Handle::<i64> { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(runtime_Frames { ..Default::default() }) as Box<dyn Any + Send + Sync>,
        Box::new(runtime_Pinner { ..Default::default() }) as Box<dyn Any + Send + Sync>,
    ] {
        print!("{} {} {}\n", format!("{}", __go_type_name(x.as_ref())), format!("{}", {
    let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).comparable();
    __result
}), format!("{:#}", go_format_plus(true, || format_any(x.as_ref()))));
    }
    let mut pools = { let __append_target = Arc::new(GoCell::new(None)).clone(); let __append_values = vec![
        sync_Pool { ..Default::default() },
        sync_Pool { ..Default::default() },
        sync_Pool { ..Default::default() },
    ]; let mut __appended: Vec<sync_Pool> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) };
    let mut conds = { let __append_target = Arc::new(GoCell::new(None)).clone(); let __append_values = vec![
        GoCond::new(),
        GoCond::new(),
        GoCond::new(),
    ]; let mut __appended: Vec<GoCond> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) };
    let mut muts = { let __append_target = Arc::new(GoCell::new(None)).clone(); let __append_values = vec![
        GoMutex { ..Default::default() },
        GoMutex { ..Default::default() },
        GoMutex { ..Default::default() },
    ]; let mut __appended: Vec<GoMutex> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) };
    { let new_val = { let __collection_holder = muts.clone(); let __collection_guard = __collection_holder.lock().unwrap(); (*__collection_guard).clone() }; *kept_1.lock().unwrap() = new_val; };
    println!("{} {} {}", format!("{}", (*pools.lock().unwrap()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)), format!("{}", (*conds.lock().unwrap()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)), format!("{}", (*muts.lock().unwrap()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));

    let mut v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(3i64) as Box<dyn Any + Send + Sync>)));
    let v_closure_clone = v.clone(); let mut e1 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = v_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<String>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "string")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "string")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let v_closure_clone = v.clone(); let mut e2 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = v_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<String>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "string")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "string")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let v_closure_clone = v.clone(); let mut e3 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = v_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<runtime_Func>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn namer + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut e4 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<runtime_Func>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn namer + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut e5 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("x".to_string()))))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            panic!("type assertion failed")
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut e6 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<other>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "main.other")).__go_value_clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "main.other")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut e7 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        type other = AnonymousStruct1;
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Box::new(other { ..Default::default() }) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<runtime_Func>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    let mut e8 = caught(Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut o: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(other { ..Default::default() }) as Box<dyn Any + Send + Sync>)));
        {
    type other = AnonymousStruct1;
    let _ = ({
        let val = o.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<other>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "main.other")).__go_value_clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "main.other")
        }
    });
}
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    { let __range_values = vec![{ let __any_holder = e1.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __any_holder = e3.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __any_holder = e4.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __any_holder = e5.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __any_holder = e6.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __any_holder = e7.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }, { let __any_holder = e8.clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }]; for e in __range_values.into_iter() {
        println!("{}", go_format_plus(false, || format!("{}", format_any(e.as_ref()))));
    } }
    let (mut a1, mut a2, mut a3) = ({ let __tuple_value = ({
        let val = e1.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*runtime.TypeAssertionError")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*runtime.TypeAssertionError")
        }
    }).clone(); __tuple_value }, { let __tuple_value = ({
        let val = e2.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*runtime.TypeAssertionError")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*runtime.TypeAssertionError")
        }
    }).clone(); __tuple_value }, { let __tuple_value = ({
        let val = e3.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*runtime.TypeAssertionError")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*runtime.TypeAssertionError")
        }
    }).clone(); __tuple_value });
    { let __go_print_arg_1 = reflect::deep_equal(a1.clone(), a2.clone()); let __go_print_arg_2 = reflect::deep_equal(a1.clone(), a3.clone()); let __go_print_arg_3 = {
    let __recv = {
        let __recv = { let __reflect_target = a3.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("runtime.TypeAssertionError".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_interface".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("concrete".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("asserted".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("missingMethod".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Size_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrBytes".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Hash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("TFlag".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Align_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("FieldAlign_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Kind_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Equal".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("GCData".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Str".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrToThis".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Size_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrBytes".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Hash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("TFlag".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Align_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("FieldAlign_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Kind_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Equal".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("GCData".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Str".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrToThis".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Size_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrBytes".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Hash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("TFlag".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Align_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("FieldAlign_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Kind_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Equal".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("GCData".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Str".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrToThis".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("string".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(24)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
        __result
    };
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
        3,
    );
    __result
}; let __go_print_arg_4 = {
    let __recv = {
        let __recv = {
            let __recv = { let __reflect_target = a3.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("runtime.TypeAssertionError".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_interface".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("concrete".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("asserted".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("missingMethod".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Size_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrBytes".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Hash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("TFlag".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Align_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("FieldAlign_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Kind_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Equal".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("GCData".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Str".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrToThis".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Size_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrBytes".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Hash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("TFlag".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Align_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("FieldAlign_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Kind_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Equal".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("GCData".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Str".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrToThis".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("*abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("abi.Type".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Size_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrBytes".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Hash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("TFlag".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Align_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("FieldAlign_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Kind_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Equal".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("GCData".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Str".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("PtrToThis".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("string".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(24)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
            0,
        );
        __result
    };
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).is_nil();
    __result
}; let __go_print_value = println!("{} {} {} {} {} {}", format!("{}", { let __tmp_x = { let __v = (*a1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a2.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = { let __v = (*a1.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = { let __v = (*a3.lock().unwrap().as_ref().unwrap()).clone(); __v }; __tmp_x == __tmp_y }), format!("{}", __go_print_arg_1), format!("{}", __go_print_arg_2), go_format_plus(false, || format!("{}", { let __v = (*__go_print_arg_3.lock().unwrap().as_ref().unwrap()).clone(); __v })), format!("{}", __go_print_arg_4)); __go_print_value };
    r#try(
        Arc::new(GoCell::new(Some("zero".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{}", format!("{}", (*{
            let __recv = (Arc::new(GoCell::new(Some(runtime_TypeAssertionError { ..Default::default() }))));
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).error();
            __result
        }.lock().unwrap().as_ref().unwrap())));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );

    let mut pcs = callers();
    let mut pcs = { let __slice_header = GoSliceHeader::go_slice_header(&pcs); Arc::new(GoCell::new(__slice_header)) };
    println!("{}", format!("{}", {
        let __left = runtime::func_for_p_c({ let __seq = { let __seq_holder = pcs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() });
        let __right = runtime::func_for_p_c({ let __seq = { let __seq_holder = pcs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() });
        let __both_nil = (*__left.lock().unwrap()).is_none() && (*__right.lock().unwrap()).is_none();
        let __eq = __both_nil || Arc::ptr_eq(&__left, &__right);
        __eq
    }));
    let (mut f1, mut more) = {
        let __recv = runtime::callers_frames(Arc::new(GoCell::new(Some({
            let __seq_holder = pcs.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (1) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))));
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).next();
        __result
    };
    let (mut f2, _) = {
        let __recv = runtime::callers_frames(pcs.clone());
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).next();
        __result
    };
    println!("{} {} {}", format!("{}", { let __tmp_x = ({ let __v = (*f1.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*f2.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }), format!("{}", (*{ let __field = (*f1.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", more));
    let mut fs = runtime::callers_frames({ let __append_target = Arc::new(GoCell::new(Some({
        let mut __seq = { let __seq_holder = pcs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
        let __low = 0;
        let __high = (1) as usize;
        let __max = (1) as usize;
        __seq.reslice3_zeroed(__low, __high, __max)
    }))).clone(); let __append_values = vec![1 as usize, 2 as usize]; let mut __appended: Vec<usize> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); Arc::new(GoCell::new(Some(__appended))) });
    { let (__tmp_0, __tmp_1) = { let __recv = fs.clone(); let __recv_ptr: *mut runtime_Frames = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Frames }; let __result = unsafe { &mut *__recv_ptr }.next(); __result }; more = __tmp_1; };
    println!("{}", format!("{}", more));
    { let (__tmp_0, __tmp_1) = { let __recv = fs.clone(); let __recv_ptr: *mut runtime_Frames = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Frames }; let __result = unsafe { &mut *__recv_ptr }.next(); __result }; more = __tmp_1; };
    println!("{}", format!("{}", more));
    println!("{} {}", format!("{}", (*(*{
        let __recv = reflect::type_for::<runtime_BlockProfileRecord>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
            Arc::new(GoCell::new(Some(2))),
        );
        __result
    }.lock().unwrap().as_ref().unwrap()).anonymous.lock().unwrap().as_ref().unwrap())), format!("{}", (*(*{
        let __recv = reflect::type_for::<runtime_Pinner>();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
            Arc::new(GoCell::new(Some(0))),
        );
        __result
    }.lock().unwrap().as_ref().unwrap()).anonymous.lock().unwrap().as_ref().unwrap())));

    let mut locker = reflect::type_for::<sync_Locker>();
    { let __range_values = Vec::<reflect_Type>::from([{ let __v = reflect::type_for::<WaitGroup>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = reflect::type_for::<GoMutex>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = reflect::type_for::<atomic_Int64>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); for t in __range_values.iter() {
        for i in 0..((t.num_field()) as i64) {
        let mut f = t.field(Arc::new(GoCell::new(Some(i))));
        println!("{} {} {} {} {} {}", go_format_plus(false, || format!("{}", t)), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), go_format_plus(false, || format!("{}", match (*f.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() })), format!("{}", (*(*(*f.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).pkg_path().lock().unwrap().as_ref().unwrap())), format!("{}", {
            let __recv = reflect::pointer_to({ let __go_arg = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).r#type.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg });
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
                locker.clone(),
            );
            __result
        }), format!("{}", {
            let __recv = reflect::pointer_to({ let __go_arg = { let __selector_holder = (*f.lock().unwrap().as_ref().unwrap()).r#type.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __go_arg });
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).num_method();
            __result
        }));
    }
    } }
    let mut pin: Arc<GoCell<Option<runtime_Pinner>>> = Arc::new(GoCell::new(Some(Default::default())));let mut none: Arc<GoCell<Option<runtime_Pinner>>> = Arc::new(GoCell::new(Some(Default::default())));
    let mut n = Arc::new(GoCell::new(Some(i64::default())));
    { let __recv = pin.clone(); let __recv_ptr: *mut runtime_Pinner = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Pinner }; let __result = unsafe { &mut *__recv_ptr }.pin(n.clone()); __result };
    let mut cp = { let __owned = pin.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
    println!("{} {}", format!("{}", { let __tmp_x = ({ let __v = (*pin.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*none.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }), format!("{}", { let __tmp_x = ({ let __v = (*cp.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*pin.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }));
    { let __recv = pin.clone(); let __recv_ptr: *mut runtime_Pinner = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut runtime_Pinner }; let __result = unsafe { &mut *__recv_ptr }.unpin(); __result };
    println!("{}", format!("{}", { let __tmp_x = ({ let __v = (*pin.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = ({ let __v = (*none.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }));

    let mut entries: Arc<GoCell<Option<sync_Map>>> = Arc::new(GoCell::new(Some(Default::default())));
    { let __sync_value = (*entries.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.store("a".to_string(), (1 as i64));
    let mut inner = {
        let __recv = {
            let __recv = { let __reflect_target = entries.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Map".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("m".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.HashTrieMap[interface {},interface {}]".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("inited".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("initMu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("root".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("keyHash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("valEqual".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("seed".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
            1,
        );
        __result
    };
    let mut trie = reflect::new_at((*inner.lock().unwrap().as_ref().unwrap()).r#type(), {
        let __recv = (*inner.lock().unwrap().as_ref().unwrap()).addr();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).unsafe_pointer();
        __result
    });
    for i in 0..(({ let __range_len = (*trie.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        println!("{} {}", format!("{}", (*(*{
            let __recv = (*trie.lock().unwrap().as_ref().unwrap()).r#type();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                Arc::new(GoCell::new(Some(i))),
            );
            __result
        }.lock().unwrap().as_ref().unwrap()).name.lock().unwrap().as_ref().unwrap()).clone()), go_format_plus(false, || format!("{}", match (*{
            let __recv = (*trie.lock().unwrap().as_ref().unwrap()).r#type();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                Arc::new(GoCell::new(Some(i))),
            );
            __result
        }.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() })));
    }
    let mut key = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
    println!("{} {}", go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = {
        let __recv = (*trie.lock().unwrap().as_ref().unwrap()).method_by_name("Load".to_string());
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![({ let __v = (*key.lock().unwrap().as_ref().unwrap()).clone(); __v })]))),
        );
        __result
    }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })), go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = {
        let __recv = (*trie.lock().unwrap().as_ref().unwrap()).method_by_name("Load".to_string());
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() })));
    {
        let __recv = (*trie.lock().unwrap().as_ref().unwrap()).method_by_name("Store".to_string());
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![({ let __v = (*key.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    { let __sync_value = (*entries.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.range(
        Arc::new(GoCell::new(Some(Arc::new(move |k: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>| -> bool {
        println!("{} {}", go_format_plus(false, || format!("{}", { let __text = match k.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })), go_format_plus(false, || format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })));
        true
    }) as Arc<dyn Fn(Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> bool + Send + Sync>))),
    );
    {
        let __recv = (*trie.lock().unwrap().as_ref().unwrap()).method_by_name("Range".to_string());
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    {
        let __recv = {
            let __seq = { let __seq_holder = {
                let __recv = (*trie.lock().unwrap().as_ref().unwrap()).method_by_name("All".to_string());
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                    (),
                );
                __result
            }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
            __seq[(0) as usize].clone()
        };
        let __result = __recv.call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    {
        let __recv = (*trie.lock().unwrap().as_ref().unwrap()).method_by_name("Delete".to_string());
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![({ let __v = (*key.lock().unwrap().as_ref().unwrap()).clone(); __v })]))),
        );
        __result
    };
    let (mut __go_mv_1_0, mut __go_mv_1_1) = { let __sync_value = (*entries.lock().unwrap().as_ref().unwrap()).clone(); __sync_value }.load("a".to_string());
    println!("{} {}", go_format_plus(false, || format!("{}", { let __text = match __go_mv_1_0.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })), format!("{}", __go_mv_1_1));
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        true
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
        std::cmp::Ordering::Equal
    }
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}


impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
