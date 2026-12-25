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

// Go expands a pointer to a struct only when the pointer is the value being
// printed. Inside a struct or a slice it prints the address. That is also
// what keeps a value that points back to itself from printing forever.
fn go_format_any_pointer(nested: bool, address: *const (), is_nil: impl FnOnce() -> bool, expand: impl FnOnce() -> String) -> String {
    if !nested {
        return expand();
    }
    if is_nil() { "<nil>".to_string() } else { format!("{:p}", address) }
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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<counted>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<locked>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<tree>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<waiting>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<counted>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<locked>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<tree>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else if let Some(v) = value.downcast_ref::<waiting>() {
        if go_format_plus_active() { format!("{:#}", v) } else { format!("{}", v) }
    } else {
        panic!("go2rust: cannot print this value held in an interface: its type has no formatting case yet")
    }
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
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>>() { return right.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<i64>>>>>() { return right.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<i64>>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<point>>>>>() { return right.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<point>>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Bool>>>>() { return right.downcast_ref::<Arc<GoCell<Option<atomic_Bool>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Int32>>>>() { return right.downcast_ref::<Arc<GoCell<Option<atomic_Int32>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Int64>>>>() { return right.downcast_ref::<Arc<GoCell<Option<atomic_Int64>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Uint32>>>>() { return right.downcast_ref::<Arc<GoCell<Option<atomic_Uint32>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Uint64>>>>() { return right.downcast_ref::<Arc<GoCell<Option<atomic_Uint64>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Value>>>>() { return right.downcast_ref::<Arc<GoCell<Option<atomic_Value>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<counted>>>>() { return right.downcast_ref::<Arc<GoCell<Option<counted>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<locked>>>>() { return right.downcast_ref::<Arc<GoCell<Option<locked>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Cleanup>>>>() { return right.downcast_ref::<Arc<GoCell<Option<runtime_Cleanup>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Frame>>>>() { return right.downcast_ref::<Arc<GoCell<Option<runtime_Frame>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Frames>>>>() { return right.downcast_ref::<Arc<GoCell<Option<runtime_Frames>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_MemStats>>>>() { return right.downcast_ref::<Arc<GoCell<Option<runtime_MemStats>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>() { return right.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Pinner>>>>() { return right.downcast_ref::<Arc<GoCell<Option<runtime_Pinner>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() { return right.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<sync_Map>>>>() { return right.downcast_ref::<Arc<GoCell<Option<sync_Map>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<sync_Pool>>>>() { return right.downcast_ref::<Arc<GoCell<Option<sync_Pool>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<tree>>>>() { return right.downcast_ref::<Arc<GoCell<Option<tree>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<unique_Handle<String>>>>>() { return right.downcast_ref::<Arc<GoCell<Option<unique_Handle<String>>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<unique_Handle<point>>>>>() { return right.downcast_ref::<Arc<GoCell<Option<unique_Handle<point>>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<waiting>>>>() { return right.downcast_ref::<Arc<GoCell<Option<waiting>>>>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<GoAtomicPointer<GoOnce>>() { return right.downcast_ref::<GoAtomicPointer<GoOnce>>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<GoAtomicPointer<i64>>() { return right.downcast_ref::<GoAtomicPointer<i64>>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<GoAtomicPointer<point>>() { return right.downcast_ref::<GoAtomicPointer<point>>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<GoCond>() { return right.downcast_ref::<GoCond>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<GoMutex>() { return right.downcast_ref::<GoMutex>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<GoOnce>() { return right.downcast_ref::<GoOnce>().map_or(false, |r| Arc::ptr_eq(v, r) || (v.try_lock().map_or(false, |__guard| __guard.is_none()) && r.try_lock().map_or(false, |__guard| __guard.is_none()))); }
    if let Some(v) = left.downcast_ref::<GoRWMutex>() { return right.downcast_ref::<GoRWMutex>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<WaitGroup>() { return right.downcast_ref::<WaitGroup>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<atomic_Bool>() { return right.downcast_ref::<atomic_Bool>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<atomic_Int32>() { return right.downcast_ref::<atomic_Int32>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<atomic_Int64>() { return right.downcast_ref::<atomic_Int64>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<atomic_Uint32>() { return right.downcast_ref::<atomic_Uint32>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<atomic_Uint64>() { return right.downcast_ref::<atomic_Uint64>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<atomic_Value>() { return right.downcast_ref::<atomic_Value>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<counted>() { return right.downcast_ref::<counted>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<locked>() { return right.downcast_ref::<locked>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<runtime_Cleanup>() { return right.downcast_ref::<runtime_Cleanup>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<runtime_Frame>() { return right.downcast_ref::<runtime_Frame>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<runtime_MemStats>() { return right.downcast_ref::<runtime_MemStats>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<runtime_PanicNilError>() { return right.downcast_ref::<runtime_PanicNilError>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<runtime_Pinner>() { return right.downcast_ref::<runtime_Pinner>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<runtime_TypeAssertionError>() { return right.downcast_ref::<runtime_TypeAssertionError>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<tree>() { return right.downcast_ref::<tree>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<unique_Handle<String>>() { return right.downcast_ref::<unique_Handle<String>>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<unique_Handle<i64>>() { return right.downcast_ref::<unique_Handle<i64>>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<unique_Handle<point>>() { return right.downcast_ref::<unique_Handle<point>>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    if let Some(v) = left.downcast_ref::<waiting>() { return right.downcast_ref::<waiting>().map_or(false, |r| (&GoAnyEqProbe(v, r)).go_any_eq_probe()); }
    panic!("interface comparison with uncomparable dynamic type")
}

struct GoAnyEqProbe<'a, T>(&'a T, &'a T);

trait GoAnyEqByPartialEq {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T: PartialEq> GoAnyEqByPartialEq for GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { self.0 == self.1 }
}

#[allow(dead_code)]
trait GoAnyEqUncomparable {
    fn go_any_eq_probe(&self) -> bool;
}

impl<'a, T> GoAnyEqUncomparable for &GoAnyEqProbe<'a, T> {
    fn go_any_eq_probe(&self) -> bool { panic!("interface comparison with uncomparable dynamic type") }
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
    if value.is::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { go_any_key_unhashable(map_is_empty, "func()"); }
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
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<i64>>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<i64>>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<GoAtomicPointer<i64>>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<point>>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<point>>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<GoAtomicPointer<point>>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Bool>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<atomic_Bool>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<atomic_Bool>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Int32>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<atomic_Int32>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<atomic_Int32>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Int64>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<atomic_Int64>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<atomic_Int64>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Uint32>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<atomic_Uint32>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<atomic_Uint32>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Uint64>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<atomic_Uint64>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<atomic_Uint64>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<atomic_Value>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<atomic_Value>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<atomic_Value>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<counted>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<counted>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<counted>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<locked>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<locked>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<locked>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Cleanup>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<runtime_Cleanup>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<runtime_Cleanup>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Frame>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<runtime_Frame>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<runtime_Frame>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Frames>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<runtime_Frames>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<runtime_Frames>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_MemStats>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<runtime_MemStats>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<runtime_MemStats>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<runtime_PanicNilError>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_Pinner>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<runtime_Pinner>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<runtime_Pinner>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<runtime_TypeAssertionError>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<sync_Map>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<sync_Map>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<sync_Map>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<sync_Pool>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<sync_Pool>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<sync_Pool>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<tree>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<tree>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<tree>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<unique_Handle<String>>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<unique_Handle<String>>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<unique_Handle<String>>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<unique_Handle<point>>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<unique_Handle<point>>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<unique_Handle<point>>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<Arc<GoCell<Option<waiting>>>>() { let r = right.downcast_ref::<Arc<GoCell<Option<waiting>>>>().unwrap(); return { let __key = |__p: &Arc<GoCell<Option<waiting>>>| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<GoAtomicPointer<GoOnce>>() { let r = right.downcast_ref::<GoAtomicPointer<GoOnce>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoAtomicPointer<i64>>() { let r = right.downcast_ref::<GoAtomicPointer<i64>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoAtomicPointer<point>>() { let r = right.downcast_ref::<GoAtomicPointer<point>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoCond>() { let r = right.downcast_ref::<GoCond>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoMutex>() { let r = right.downcast_ref::<GoMutex>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<GoOnce>() { let r = right.downcast_ref::<GoOnce>().unwrap(); return { let __key = |__p: &GoOnce| if __p.try_lock().map_or(false, |__guard| __guard.is_none()) { 0 } else { (Arc::as_ptr(__p) as *const () as usize) }; __key(v).cmp(&__key(r)) }; }
    if let Some(v) = left.downcast_ref::<GoRWMutex>() { let r = right.downcast_ref::<GoRWMutex>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<WaitGroup>() { let r = right.downcast_ref::<WaitGroup>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Bool>() { let r = right.downcast_ref::<atomic_Bool>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Int32>() { let r = right.downcast_ref::<atomic_Int32>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Int64>() { let r = right.downcast_ref::<atomic_Int64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Uint32>() { let r = right.downcast_ref::<atomic_Uint32>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Uint64>() { let r = right.downcast_ref::<atomic_Uint64>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<atomic_Value>() { let r = right.downcast_ref::<atomic_Value>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<counted>() { let r = right.downcast_ref::<counted>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<locked>() { let r = right.downcast_ref::<locked>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_Cleanup>() { let r = right.downcast_ref::<runtime_Cleanup>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_Frame>() { let r = right.downcast_ref::<runtime_Frame>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_MemStats>() { let r = right.downcast_ref::<runtime_MemStats>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_PanicNilError>() { let r = right.downcast_ref::<runtime_PanicNilError>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_Pinner>() { let r = right.downcast_ref::<runtime_Pinner>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<runtime_TypeAssertionError>() { let r = right.downcast_ref::<runtime_TypeAssertionError>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<tree>() { let r = right.downcast_ref::<tree>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<unique_Handle<String>>() { let r = right.downcast_ref::<unique_Handle<String>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<unique_Handle<i64>>() { let r = right.downcast_ref::<unique_Handle<i64>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<unique_Handle<point>>() { let r = right.downcast_ref::<unique_Handle<point>>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
    if let Some(v) = left.downcast_ref::<waiting>() { let r = right.downcast_ref::<waiting>().unwrap(); return (&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe(); }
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<point>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<atomic_Bool>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<atomic_Int32>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<atomic_Int64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<atomic_Uint32>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<atomic_Uint64>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<atomic_Value>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<counted>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<locked>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<runtime_Cleanup>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<runtime_Frame>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<runtime_Frames>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<runtime_MemStats>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<runtime_Pinner>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<sync_Map>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<sync_Pool>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<tree>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<unique_Handle<String>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<unique_Handle<point>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<waiting>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoAtomicPointer<GoOnce>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoAtomicPointer<i64>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoAtomicPointer<point>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoCond>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoMutex>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoOnce>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoRWMutex>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<WaitGroup>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Bool>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Int32>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Int64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Uint32>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Uint64>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<atomic_Value>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<counted>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<locked>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Cleanup>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Frame>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Frames>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_MemStats>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_PanicNilError>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_Pinner>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<runtime_TypeAssertionError>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<sync_Map>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<sync_Pool>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<tree>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<unique_Handle<String>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<unique_Handle<i64>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<unique_Handle<point>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<waiting>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

#[derive(Clone, Copy)]
struct GoAnyTypeMetadata {
    pub kind: &'static str,
    pub comparable: bool,
    pub elem_kind: Option<&'static str>,
    pub elem_comparable: bool,
}

fn go_any_type_metadata_registry() -> &'static std::sync::Mutex<std::collections::HashMap<std::any::TypeId, GoAnyTypeMetadata>> {
    static REGISTRY: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<std::any::TypeId, GoAnyTypeMetadata>>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn go_any_value_metadata_registry() -> &'static std::sync::Mutex<std::collections::HashMap<usize, GoAnyTypeMetadata>> {
    static REGISTRY: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<usize, GoAnyTypeMetadata>>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn go_any_value_metadata_key(value: &(dyn Any + Send + Sync)) -> usize {
    value as *const (dyn Any + Send + Sync) as *const () as usize
}

fn go_register_any_type<T: Any + Send + Sync + 'static>(kind: &'static str, comparable: bool) {
    go_any_type_metadata_registry().lock().unwrap().insert(std::any::TypeId::of::<T>(), GoAnyTypeMetadata { kind, comparable, elem_kind: None, elem_comparable: false });
}

fn go_register_any_type_with_elem<T: Any + Send + Sync + 'static>(kind: &'static str, comparable: bool, elem_kind: &'static str, elem_comparable: bool) {
    go_any_type_metadata_registry().lock().unwrap().insert(std::any::TypeId::of::<T>(), GoAnyTypeMetadata { kind, comparable, elem_kind: Some(elem_kind), elem_comparable });
}

// Boxes value as itself and records what kind of Go type it is. Every reader
// of an interface value looks for the value's own type in the box, so the
// box must hold nothing else: a wrapper around the value would be a type no
// reader knows.
fn go_box_any_with_metadata<T: Any + Send + Sync + 'static>(value: T, kind: &'static str, comparable: bool) -> Box<dyn Any + Send + Sync> {
    go_register_any_type::<T>(kind, comparable);
    Box::new(value) as Box<dyn Any + Send + Sync>
}

fn go_register_any_value_metadata(value: &(dyn Any + Send + Sync), kind: &'static str, comparable: bool) {
    go_any_value_metadata_registry().lock().unwrap().insert(go_any_value_metadata_key(value), GoAnyTypeMetadata { kind, comparable, elem_kind: None, elem_comparable: false });
}

fn go_any_type_metadata(value: &(dyn Any + Send + Sync)) -> Option<GoAnyTypeMetadata> {
    go_any_value_metadata_registry().lock().unwrap().get(&go_any_value_metadata_key(value)).copied()
        .or_else(|| go_any_type_metadata_registry().lock().unwrap().get(&value.type_id()).copied())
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

fn go_embedded_owner_registry() -> &'static std::sync::Mutex<std::collections::HashMap<usize, Box<dyn Any + Send + Sync>>> {
    static REGISTRY: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<usize, Box<dyn Any + Send + Sync>>>> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn go_register_embedded_owner<T: Send + Sync + 'static>(embedded_key: usize, owner: Arc<GoCell<Option<T>>>) {
    go_embedded_owner_registry().lock().unwrap().insert(embedded_key, Box::new(owner));
}

fn go_lookup_embedded_owner<T: Send + Sync + 'static>(embedded_key: usize, target: &str) -> Arc<GoCell<Option<T>>> {
    let registry = go_embedded_owner_registry().lock().unwrap();
    let owner = registry.get(&embedded_key).unwrap_or_else(|| panic!("embedded owner registry missing {}", target));
    owner
        .downcast_ref::<Arc<GoCell<Option<T>>>>()
        .unwrap_or_else(|| panic!("embedded owner registry type mismatch for {}", target))
        .clone()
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

// A nil *sync.WaitGroup: one state that no other WaitGroup has.
impl WaitGroup {
    fn nil() -> Self {
        static NIL: std::sync::OnceLock<std::sync::Arc<(std::sync::Mutex<i64>, std::sync::Condvar)>> = std::sync::OnceLock::new();
        let mut __nil = WaitGroup::new();
        __nil.count = NIL.get_or_init(|| std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new()))).clone();
        __nil
    }

    fn go_is_nil(&self) -> bool {
        std::sync::Arc::ptr_eq(&self.count, &Self::nil().count)
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        std::sync::Arc::ptr_eq(&left.count, &right.count)
    }

    fn go_ptr_key(&self) -> usize {
        if self.go_is_nil() { 0 } else { std::sync::Arc::as_ptr(&self.count) as *const () as usize }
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

// A nil *sync.RWMutex: one state that no other GoRWMutex has.
impl GoRWMutex {
    fn nil() -> Self {
        static NIL: std::sync::OnceLock<std::sync::Arc<(std::sync::Mutex<GoRWMutexState>, std::sync::Condvar)>> = std::sync::OnceLock::new();
        let mut __nil = GoRWMutex::new();
        __nil.inner = NIL.get_or_init(|| std::sync::Arc::new((std::sync::Mutex::new(GoRWMutexState::default()), std::sync::Condvar::new()))).clone();
        __nil
    }

    fn go_is_nil(&self) -> bool {
        std::sync::Arc::ptr_eq(&self.inner, &Self::nil().inner)
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        std::sync::Arc::ptr_eq(&left.inner, &right.inner)
    }

    fn go_ptr_key(&self) -> usize {
        if self.go_is_nil() { 0 } else { std::sync::Arc::as_ptr(&self.inner) as *const () as usize }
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

// A nil *sync.Once: one state that no other GoOnce has.
impl GoOnce {
    fn nil() -> Self {
        static NIL: std::sync::OnceLock<std::sync::Arc<std::sync::atomic::AtomicBool>> = std::sync::OnceLock::new();
        let mut __nil = GoOnce::new();
        __nil.done = NIL.get_or_init(|| std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))).clone();
        __nil
    }

    fn go_is_nil(&self) -> bool {
        std::sync::Arc::ptr_eq(&self.done, &Self::nil().done)
    }

    fn go_ptr_eq(left: &Self, right: &Self) -> bool {
        std::sync::Arc::ptr_eq(&left.done, &right.done)
    }

    fn go_ptr_key(&self) -> usize {
        if self.go_is_nil() { 0 } else { std::sync::Arc::as_ptr(&self.done) as *const () as usize }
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
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>() { return "func()" }
    if val.is::<Arc<GoCell<Option<atomic_Bool>>>>() { return "*atomic.Bool" }
    if val.is::<Arc<GoCell<Option<atomic_Int32>>>>() { return "*atomic.Int32" }
    if val.is::<Arc<GoCell<Option<atomic_Int64>>>>() { return "*atomic.Int64" }
    if val.is::<Arc<GoCell<Option<atomic_Uint32>>>>() { return "*atomic.Uint32" }
    if val.is::<Arc<GoCell<Option<atomic_Uint64>>>>() { return "*atomic.Uint64" }
    if val.is::<Arc<GoCell<Option<atomic_Value>>>>() { return "*atomic.Value" }
    if val.is::<Arc<GoCell<Option<counted>>>>() { return "*main.counted" }
    if val.is::<Arc<GoCell<Option<locked>>>>() { return "*main.locked" }
    if val.is::<Arc<GoCell<Option<runtime_Cleanup>>>>() { return "*runtime.Cleanup" }
    if val.is::<Arc<GoCell<Option<runtime_Frame>>>>() { return "*runtime.Frame" }
    if val.is::<Arc<GoCell<Option<runtime_Frames>>>>() { return "*runtime.Frames" }
    if val.is::<Arc<GoCell<Option<runtime_MemStats>>>>() { return "*runtime.MemStats" }
    if val.is::<Arc<GoCell<Option<runtime_PanicNilError>>>>() { return "*runtime.PanicNilError" }
    if val.is::<Arc<GoCell<Option<runtime_Pinner>>>>() { return "*runtime.Pinner" }
    if val.is::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>() { return "*runtime.TypeAssertionError" }
    if val.is::<Arc<GoCell<Option<sync_Map>>>>() { return "*sync.Map" }
    if val.is::<Arc<GoCell<Option<sync_Pool>>>>() { return "*sync.Pool" }
    if val.is::<Arc<GoCell<Option<tree>>>>() { return "*main.tree" }
    if val.is::<Arc<GoCell<Option<waiting>>>>() { return "*main.waiting" }
    if val.is::<GoCond>() { return "*sync.Cond" }
    if val.is::<GoMutex>() { return "*sync.Mutex" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<GoOnce>() { return "*sync.Once" }
    if val.is::<GoRWMutex>() { return "*sync.RWMutex" }
    if val.is::<WaitGroup>() { return "*sync.WaitGroup" }
    if val.is::<atomic_Bool>() { return "atomic.Bool" }
    if val.is::<atomic_Int32>() { return "atomic.Int32" }
    if val.is::<atomic_Int64>() { return "atomic.Int64" }
    if val.is::<atomic_Uint32>() { return "atomic.Uint32" }
    if val.is::<atomic_Uint64>() { return "atomic.Uint64" }
    if val.is::<atomic_Value>() { return "atomic.Value" }
    if val.is::<counted>() { return "main.counted" }
    if val.is::<locked>() { return "main.locked" }
    if val.is::<runtime_Cleanup>() { return "runtime.Cleanup" }
    if val.is::<runtime_Frame>() { return "runtime.Frame" }
    if val.is::<runtime_Frames>() { return "runtime.Frames" }
    if val.is::<runtime_MemStats>() { return "runtime.MemStats" }
    if val.is::<runtime_PanicNilError>() { return "runtime.PanicNilError" }
    if val.is::<runtime_Pinner>() { return "runtime.Pinner" }
    if val.is::<runtime_TypeAssertionError>() { return "runtime.TypeAssertionError" }
    if val.is::<sync_Map>() { return "sync.Map" }
    if val.is::<sync_Pool>() { return "sync.Pool" }
    if val.is::<tree>() { return "main.tree" }
    if val.is::<waiting>() { return "main.waiting" }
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

// Whether value has a String or an Error method. fmt prints such a value as
// the one text the method returns.
fn go_format_is_text(__value: &(dyn Any + Send + Sync)) -> bool {
    false
        || __value.is::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()
}

// The basic value a newtype such as "type Level int" holds, boxed.
fn go_format_named_basic_value(__value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    None
}

// value as %+v prints it, when it is a struct.
fn go_format_fields_value(__value: &(dyn Any + Send + Sync)) -> Option<String> {
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<counted>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<locked>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<tree>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<waiting>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(__v) = __value.downcast_ref::<counted>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<locked>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<tree>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<waiting>() {
        return Some(format!("{:#}", __v));
    }
    None
}

// The elements of value, boxed, when it is an array of basic values.
fn go_format_elements(__value: &(dyn Any + Send + Sync)) -> Option<Vec<Box<dyn Any + Send + Sync>>> {
    None
}

// A nil interface value passed to a format known only at run time. The
// arguments are boxes, which cannot be nil themselves.
#[allow(dead_code)]
struct GoFormatNil;

#[allow(unused_imports)]
mod __go_runtime_format {
    use super::{format_any, __go_type_name, go_format_is_text, go_format_named_basic_value, go_format_fields_value, go_format_elements, GoFormatNil, GoNilAny};
    use std::any::Any;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::{Arc, Mutex};
    #[allow(unused_imports)]
    use super::{GoSlice, Vec, GoCell};

// A verb with its flags, as fmt reads it from a format.
#[derive(Default, Clone, Copy)]
struct GoFormatSpec {
    plus: bool,
    minus: bool,
    sharp: bool,
    space: bool,
    zero: bool,
    width: Option<usize>,
    precision: Option<usize>,
}

// Pads text to the width of spec. A number passes the length of its sign so
// that zero padding goes between the sign and the digits.
fn go_format_pad(spec: &GoFormatSpec, text: String, sign_len: usize, zero_allowed: bool) -> String {
    let width = match spec.width {
        Some(width) => width,
        None => return text,
    };
    let len = text.chars().count();
    if len >= width {
        return text;
    }
    let fill = width - len;
    if spec.minus {
        return text + &" ".repeat(fill);
    }
    if spec.zero && zero_allowed {
        let (sign, digits) = text.split_at(sign_len);
        return format!("{}{}{}", sign, "0".repeat(fill), digits);
    }
    " ".repeat(fill) + &text
}

fn go_format_sign(spec: &GoFormatSpec, negative: bool) -> &'static str {
    if negative {
        "-"
    } else if spec.plus {
        "+"
    } else if spec.space {
        " "
    } else {
        ""
    }
}

// Whether strconv.IsPrint prints c as it is: a letter, mark, number,
// punctuation, symbol or the ASCII space. Rust's standard library has no
// table of Unicode categories, so this knows the control characters, the
// other spaces, the format characters in common use (the soft hyphen, the
// zero-width and direction marks, the byte order mark) and the private-use
// areas. It does not know which code points are unassigned.
fn go_format_is_print(c: char) -> bool {
    if c == ' ' {
        return true;
    }
    if c.is_control() || c.is_whitespace() {
        return false;
    }
    !matches!(c as u32, 0xad | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x8e2 | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfeff | 0xfff9..=0xfffb | 0xe000..=0xf8ff | 0xe0001 | 0xe0020..=0xe007f | 0xf0000..=0xffffd | 0x100000..=0x10fffd)
}

// Writes text the way strconv.Quote writes the inside of a quoted string,
// with quote as the delimiter. ascii is the + flag: every character outside
// ASCII is written as an escape.
fn go_format_escape(out: &mut String, text: &str, quote: char, ascii: bool) {
    for c in text.chars() {
        match c {
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{b}' => out.push_str("\\v"),
            '\\' => out.push_str("\\\\"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c == '\u{7f}' => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if !go_format_is_print(c) || (ascii && !c.is_ascii()) => {
                if (c as u32) < 0x10000 {
                    out.push_str(&format!("\\u{:04x}", c as u32));
                } else {
                    out.push_str(&format!("\\U{:08x}", c as u32));
                }
            }
            c => out.push(c),
        }
    }
}

fn go_format_quote(text: &str, quote: char, ascii: bool) -> String {
    let mut out = String::new();
    out.push(quote);
    go_format_escape(&mut out, text, quote, ascii);
    out.push(quote);
    out
}

fn go_format_integer(spec: &GoFormatSpec, verb: char, value: i128) -> Option<String> {
    let negative = value < 0;
    let magnitude = value.unsigned_abs();
    let mut digits = match verb {
        'd' | 'v' => magnitude.to_string(),
        'b' => format!("{:b}", magnitude),
        'o' | 'O' => format!("{:o}", magnitude),
        'x' => format!("{:x}", magnitude),
        'X' => format!("{:X}", magnitude),
        'c' => {
            let c = u32::try_from(value).ok().and_then(char::from_u32).unwrap_or('\u{fffd}');
            return Some(go_format_pad(spec, c.to_string(), 0, true));
        }
        'q' => {
            let c = u32::try_from(value).ok().and_then(char::from_u32).unwrap_or('\u{fffd}');
            return Some(go_format_pad(spec, go_format_quote(&c.to_string(), '\'', spec.plus), 0, true));
        }
        'U' => {
            // A precision above four asks for more digits.
            let digits = spec.precision.filter(|precision| *precision > 4).unwrap_or(4);
            let mut text = format!("U+{:0digits$X}", value as u64, digits = digits);
            if spec.sharp {
                if let Some(c) = u32::try_from(value).ok().and_then(char::from_u32).filter(|c| go_format_is_print(*c)) {
                    text.push_str(&format!(" '{}'", c));
                }
            }
            return Some(go_format_pad(spec, text, 0, false));
        }
        _ => return None,
    };
    let sign = go_format_sign(spec, negative);
    // A precision and zero padding both ask for a least number of digits.
    // The sign is counted in the width of zero padding; 0x, 0b and 0o are
    // not, they come on top.
    let least_digits = match spec.precision {
        // Zero with a precision of zero prints nothing but the padding.
        Some(0) if magnitude == 0 => return Some(go_format_pad(&GoFormatSpec { zero: false, ..*spec }, String::new(), 0, false)),
        Some(precision) => precision,
        None if spec.zero && !spec.minus => spec.width.unwrap_or(0).saturating_sub(sign.len()),
        None => 0,
    };
    if digits.len() < least_digits {
        digits = "0".repeat(least_digits - digits.len()) + &digits;
    }
    // The 0 that # puts before an octal number is only added to one that
    // does not start with a 0 already. %#O has it as well, after its 0o.
    let octal_zero = if spec.sharp && matches!(verb, 'o' | 'O') && !digits.starts_with('0') { "0" } else { "" };
    let prefix = match verb {
        'b' if spec.sharp => "0b",
        'O' => "0o",
        'x' if spec.sharp => "0x",
        'X' if spec.sharp => "0X",
        _ => "",
    };
    Some(go_format_pad(spec, format!("{}{}{}{}", sign, prefix, octal_zero, digits), 0, false))
}

// The digits of a float and the power of ten of the first one, from Rust's
// {:e} form, which rounds as strconv does.
fn go_format_float_digits(exponent_form: &str) -> (String, i32) {
    let (mantissa, exponent) = exponent_form.split_once('e').unwrap();
    let digits: String = mantissa.chars().filter(|c| c.is_ascii_digit()).collect();
    (digits, exponent.parse().unwrap())
}

fn go_format_float_exponent(digits: &str, exponent: i32, upper: bool) -> String {
    let mut out = String::new();
    out.push_str(&digits[..1]);
    if digits.len() > 1 {
        out.push('.');
        out.push_str(&digits[1..]);
    }
    out.push(if upper { 'E' } else { 'e' });
    out.push(if exponent < 0 { '-' } else { '+' });
    out.push_str(&format!("{:02}", exponent.abs()));
    out
}

// Formats the magnitude of a float as strconv.FormatFloat does for 'e', 'f'
// and 'g'. shortest is the float printed with as few digits as identify it.
fn go_format_float_magnitude(verb: char, precision: Option<usize>, shortest: &str, with_precision: impl Fn(usize) -> String, fixed: impl Fn(usize) -> String) -> String {
    let upper = verb.is_ascii_uppercase();
    match verb.to_ascii_lowercase() {
        'e' => {
            let (digits, exponent) = go_format_float_digits(&with_precision(precision.unwrap_or(6)));
            go_format_float_exponent(&digits, exponent, upper)
        }
        'f' => fixed(precision.unwrap_or(6)),
        _ => {
            let (digits, exponent, exponent_limit) = match precision {
                None => {
                    let (digits, exponent) = go_format_float_digits(shortest);
                    (digits, exponent, 6)
                }
                Some(precision) => {
                    let precision = precision.max(1);
                    let (digits, exponent) = go_format_float_digits(&with_precision(precision - 1));
                    let digits = digits.trim_end_matches('0');
                    let digits = if digits.is_empty() { "0".to_string() } else { digits.to_string() };
                    let mut limit = precision as i32;
                    if limit > digits.len() as i32 && digits.len() as i32 >= exponent + 1 {
                        limit = digits.len() as i32;
                    }
                    (digits, exponent, limit)
                }
            };
            if exponent < -4 || exponent >= exponent_limit {
                return go_format_float_exponent(&digits, exponent, upper);
            }
            if exponent < 0 {
                return format!("0.{}{}", "0".repeat((-exponent - 1) as usize), digits);
            }
            let whole = (exponent + 1) as usize;
            if digits.len() <= whole {
                return format!("{}{}", digits, "0".repeat(whole - digits.len()));
            }
            format!("{}.{}", &digits[..whole], &digits[whole..])
        }
    }
}

fn go_format_float(spec: &GoFormatSpec, verb: char, value: f64, single: bool) -> Option<String> {
    // fmt also writes a float in binary (%b) and in hex (%x). Neither is
    // done here.
    if matches!(verb, 'b' | 'x' | 'X') {
        panic!("go2rust: %{} of a float is not supported in a format that is only known at run time", verb);
    }
    if !matches!(verb, 'v' | 'e' | 'E' | 'f' | 'F' | 'g' | 'G') {
        return None;
    }
    if spec.sharp {
        panic!("go2rust: the # flag on %{} of a float is not supported in a format that is only known at run time", verb);
    }
    if value.is_nan() {
        let sign = if spec.plus { "+" } else if spec.space { " " } else { "" };
        return Some(go_format_pad(spec, format!("{}NaN", sign), 0, false));
    }
    let negative = value.is_sign_negative();
    if value.is_infinite() {
        // +Inf keeps its sign, unless the space flag asks for a space there.
        let sign = if negative { "-" } else if spec.space && !spec.plus { " " } else { "+" };
        return Some(go_format_pad(spec, format!("{}Inf", sign), 0, false));
    }
    let magnitude = value.abs();
    // A float32 keeps the digits of the float32, not of the float64 it was
    // widened to.
    let narrow = magnitude as f32;
    let shortest = if single { format!("{:e}", narrow) } else { format!("{:e}", magnitude) };
    let with_precision = |precision: usize| if single { format!("{:.*e}", precision, narrow) } else { format!("{:.*e}", precision, magnitude) };
    let fixed = |precision: usize| if single { format!("{:.*}", precision, narrow) } else { format!("{:.*}", precision, magnitude) };
    let verb = if verb == 'v' { 'g' } else { verb };
    let digits = go_format_float_magnitude(verb, spec.precision, &shortest, with_precision, fixed);
    let sign = go_format_sign(spec, negative);
    Some(go_format_pad(spec, format!("{}{}", sign, digits), sign.len(), true))
}

// %x and %X of a string or a []byte: two digits for each byte. A precision
// counts bytes here, not characters.
fn go_format_hex(spec: &GoFormatSpec, verb: char, bytes: &[u8]) -> String {
    let bytes = match spec.precision {
        Some(precision) if precision < bytes.len() => &bytes[..precision],
        _ => bytes,
    };
    let prefix = if !spec.sharp { "" } else if verb == 'x' { "0x" } else { "0X" };
    let digits: Vec<String> = bytes.iter().map(|b| if verb == 'x' { format!("{:02x}", b) } else { format!("{:02X}", b) }).collect();
    let text = if spec.space {
        digits.iter().map(|d| format!("{}{}", prefix, d)).collect::<Vec<_>>().join(" ")
    } else if digits.is_empty() {
        String::new()
    } else {
        format!("{}{}", prefix, digits.concat())
    };
    go_format_pad(spec, text, 0, true)
}

fn go_format_string(spec: &GoFormatSpec, verb: char, text: &str) -> Option<String> {
    if matches!(verb, 'x' | 'X') {
        return Some(go_format_hex(spec, verb, text.as_bytes()));
    }
    let truncated: String = match spec.precision {
        Some(precision) => text.chars().take(precision).collect(),
        None => text.to_string(),
    };
    let formatted = match verb {
        's' | 'v' => truncated,
        'q' => {
            // strconv.CanBackquote: no backquote, no ASCII control character
            // but tab, and no byte order mark.
            let raw = truncated.chars().all(|c| if c.is_ascii() { (c >= ' ' || c == '\t') && c != '\u{60}' && c != '\u{7f}' } else { c != '\u{feff}' });
            if spec.sharp && raw {
                format!("\u{60}{}\u{60}", truncated)
            } else {
                go_format_quote(&truncated, '"', spec.plus)
            }
        }
        _ => return None,
    };
    Some(go_format_pad(spec, formatted, 0, true))
}

// A []byte prints as text for the verbs that print a string.
fn go_format_bytes(spec: &GoFormatSpec, verb: char, bytes: &[u8]) -> Option<String> {
    if matches!(verb, 'x' | 'X') {
        return Some(go_format_hex(spec, verb, bytes));
    }
    if !matches!(verb, 's' | 'q') {
        return None;
    }
    // A precision counts characters, and a byte that is not UTF-8 counts as
    // one. It is applied first: what is cut off has no say in how the rest
    // is written.
    let mut kept = bytes.len();
    if let Some(precision) = spec.precision {
        let (mut count, mut end) = (0, 0);
        'chunks: for chunk in bytes.utf8_chunks() {
            for c in chunk.valid().chars() {
                if count == precision {
                    break 'chunks;
                }
                count += 1;
                end += c.len_utf8();
            }
            for _ in chunk.invalid() {
                if count == precision {
                    break 'chunks;
                }
                count += 1;
                end += 1;
            }
        }
        kept = end;
    }
    let bytes = &bytes[..kept];
    let spec = &GoFormatSpec { precision: None, ..*spec };
    match std::str::from_utf8(bytes) {
        Ok(text) => go_format_string(spec, verb, text),
        // %q writes a byte that is not UTF-8 as an escape.
        Err(_) if verb == 'q' => {
            let mut quoted = String::from("\"");
            for chunk in bytes.utf8_chunks() {
                go_format_escape(&mut quoted, chunk.valid(), '"', spec.plus);
                for byte in chunk.invalid() {
                    quoted.push_str(&format!("\\x{:02x}", byte));
                }
            }
            quoted.push('"');
            Some(go_format_pad(spec, quoted, 0, true))
        }
        // %s would have to write the byte as it is, and the result is a Rust
        // String, which cannot hold it.
        Err(_) => panic!("go2rust: %s of a []byte that is not UTF-8 is not supported in a format that is only known at run time"),
    }
}

// Formats one argument for one verb. None means the verb does not apply to
// the argument's type, which fmt reports in the output.
fn go_format_argument(spec: &GoFormatSpec, verb: char, value: &(dyn Any + Send + Sync)) -> Option<String> {
    if verb == 'T' {
        return Some(go_format_pad(spec, __go_type_name(value).to_string(), 0, true));
    }
    if verb == 'p' {
        panic!("go2rust: %p is not supported in a format that is only known at run time");
    }
    // %+v and %#v ask for field names and Go syntax. A number or a bool has
    // neither, so it prints as %v prints it, with two exceptions for %#v: an
    // unsigned integer is written in hex and a string in quotes.
    let (plus_v, sharp_v) = (verb == 'v' && spec.plus, verb == 'v' && spec.sharp);
    let basic = GoFormatSpec { plus: spec.plus && !plus_v, sharp: spec.sharp && !sharp_v, ..*spec };
    macro_rules! signed {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() {
                return go_format_integer(&basic, verb, *v as i128);
            })*
        };
    }
    signed!(i8, i16, i32, i64, isize);
    // A rune taken from a range over a string can be a Rust char; it is a
    // Go rune, an int32.
    if let Some(v) = value.downcast_ref::<char>() {
        return go_format_integer(&basic, verb, *v as i128);
    }
    macro_rules! unsigned {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<$t>() {
                if sharp_v {
                    return go_format_integer(&GoFormatSpec { sharp: true, ..basic }, 'x', *v as i128);
                }
                return go_format_integer(&basic, verb, *v as i128);
            })*
        };
    }
    unsigned!(u8, u16, u32, u64, usize);
    if let Some(v) = value.downcast_ref::<f64>() {
        return go_format_float(&basic, verb, *v, false);
    }
    if let Some(v) = value.downcast_ref::<f32>() {
        return go_format_float(&basic, verb, *v as f64, true);
    }
    if let Some(v) = value.downcast_ref::<bool>() {
        return if matches!(verb, 't' | 'v') { Some(go_format_pad(&basic, v.to_string(), 0, true)) } else { None };
    }
    let string_verb = if sharp_v { 'q' } else { verb };
    if let Some(v) = value.downcast_ref::<String>() {
        return go_format_string(&basic, string_verb, v);
    }
    if let Some(v) = value.downcast_ref::<&str>() {
        return go_format_string(&basic, string_verb, v);
    }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() {
        let guard = v.lock().unwrap();
        let bytes: &[u8] = guard.as_deref().unwrap_or(&[]);
        if let Some(text) = go_format_bytes(spec, verb, bytes) {
            return Some(text);
        }
        // Any other verb is applied to each byte, between brackets. A verb
        // that does not fit a number is reported for each byte. %#v writes
        // the slice as Go source, which is not done here.
        if !sharp_v {
            let items: Vec<String> = bytes.iter().map(|byte| go_format_integer(&basic, verb, *byte as i128).unwrap_or_else(|| format!("%!{}(uint8={})", verb, go_format_integer(&basic, 'd', *byte as i128).unwrap_or_default()))).collect();
            return Some(format!("[{}]", items.join(" ")));
        }
    }
    // A slice of strings, numbers or bools: the verb, with its width and
    // flags, is applied to each element, between brackets, as fmt does
    // (%q of []string is ["a" "b"]). An element the verb does not fit is
    // reported in its place. A plain %v is left to Println's form below.
    let plain_v = verb == 'v' && spec.width.is_none() && spec.precision.is_none() && !spec.plus && !spec.sharp && !spec.space;
    macro_rules! basic_slice {
        ($($t:ty),*) => {
            $(if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Vec<$t>>>>>() {
                if !plain_v && !sharp_v {
                    let guard = v.lock().unwrap();
                    let items: Vec<String> = guard.as_ref().map(|values| values.iter().map(|item| {
                        let item: &(dyn Any + Send + Sync) = item;
                        go_format_argument(spec, verb, item).unwrap_or_else(|| format!("%!{}({})", verb, go_format_typed_value(spec, item)))
                    }).collect()).unwrap_or_default();
                    return Some(format!("[{}]", items.join(" ")));
                }
            })*
        };
    }
    basic_slice!(String, i64, i32, i16, i8, u64, u32, u16, f64, f32, bool);
    // An array of them the same way. An array of bytes is the text or the
    // hex of those bytes for %s, %q, %x and %X, as a []byte is.
    if !plain_v && !sharp_v {
        if let Some(items) = go_format_elements(value) {
            let bytes: Option<Vec<u8>> = items.iter().map(|item| item.downcast_ref::<u8>().copied()).collect();
            if let Some(bytes) = bytes.filter(|bytes| !bytes.is_empty()) {
                if let Some(text) = go_format_bytes(spec, verb, &bytes) {
                    return Some(text);
                }
            }
            let items: Vec<String> = items.iter().map(|item| {
                let item: &(dyn Any + Send + Sync) = item.as_ref();
                go_format_argument(spec, verb, item).unwrap_or_else(|| format!("%!{}({})", verb, go_format_typed_value(spec, item)))
            }).collect();
            return Some(format!("[{}]", items.join(" ")));
        }
    }
    // A value with a String or an Error method is the text that method
    // returns, for the verbs that print a string.
    if go_format_is_text(value) && !sharp_v && matches!(verb, 'v' | 's' | 'q' | 'x' | 'X') {
        return go_format_string(&basic, verb, &format_any(value));
    }
    if let Some(inner) = go_format_named_basic_value(value) {
        return go_format_argument(spec, verb, inner.as_ref());
    }
    // Any other value prints as Println prints it, for a plain %v. fmt
    // applies a width, a precision, a flag or another verb to each field or
    // element, which is not done here. nil is one text.
    if plus_v && spec.width.is_none() && spec.precision.is_none() && !spec.space {
        if let Some(text) = go_format_fields_value(value) {
            return Some(text);
        }
    }
    if verb == 'v' && !plus_v && !sharp_v {
        let text = format_any(value);
        if text == "<nil>" {
            return Some(go_format_pad(spec, text, 0, true));
        }
        if spec.width.is_none() && spec.precision.is_none() && !spec.space {
            return Some(text);
        }
    }
    panic!("go2rust: %{}{}{} of a {} is not supported in a format that is only known at run time", if spec.plus { "+" } else { "" }, if spec.sharp { "#" } else { "" }, verb, __go_type_name(value));
}

// The number after % or after the dot: digits, or * for the next argument.
// Ok(None) is no number. Err is a * whose argument is not a usable integer.
fn go_format_number(chars: &mut std::iter::Peekable<std::str::Chars>, args: &[Box<dyn Any + Send + Sync>], next: &mut usize) -> Result<Option<i64>, ()> {
    if chars.peek() == Some(&'*') {
        chars.next();
        let arg: &(dyn Any + Send + Sync) = match args.get(*next) {
            Some(arg) => arg.as_ref(),
            None => return Err(()),
        };
        *next += 1;
        // fmt takes any integer type here, a defined one too, as the
        // integer inside its newtype.
        let __named_basic = go_format_named_basic_value(arg);
        let arg: &(dyn Any + Send + Sync) = match __named_basic.as_ref() {
            Some(__inner) => __inner.as_ref(),
            None => arg,
        };
        let mut value: Option<i128> = None;
        macro_rules! integer {
            ($($t:ty),*) => {
                $(if let Some(v) = arg.downcast_ref::<$t>() {
                    value = Some(*v as i128);
                })*
            };
        }
        integer!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
        return match value {
            Some(value) if value.abs() <= 1_000_000 => Ok(Some(value as i64)),
            _ => Err(()),
        };
    }
    let mut value: Option<i64> = None;
    while let Some(digit) = chars.peek().and_then(|c| c.to_digit(10)) {
        value = Some(value.unwrap_or(0).saturating_mul(10).saturating_add(digit as i64));
        chars.next();
    }
    Ok(value.filter(|value| *value <= 1_000_000))
}

// Whether value is of a type that go_format_argument formats itself.
fn go_format_is_basic(value: &(dyn Any + Send + Sync)) -> bool {
    macro_rules! is_one_of {
        ($($t:ty),*) => { false $(|| value.is::<$t>())* };
    }
    is_one_of!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, bool, String, &str, Arc<GoCell<Option<Vec<u8>>>>)
}

// A nil interface value: the nil literal, or a nil interface value boxed as
// the program boxes one.
fn go_format_is_nil(value: &(dyn Any + Send + Sync)) -> bool {
    value.is::<GoFormatNil>() || value.is::<GoNilAny>()
}

// An argument as fmt names it when it does not fit the format: type=value.
// The value is written as %v writes it, with the width, the precision and
// the flags of the verb that did not fit.
fn go_format_typed_value(spec: &GoFormatSpec, value: &(dyn Any + Send + Sync)) -> String {
    if go_format_is_nil(value) {
        return "<nil>".to_string();
    }
    let text = go_format_argument(spec, go_format_plain_verb(value), value).unwrap_or_default();
    format!("{}={}", __go_type_name(value), text)
}

// The verb that writes value as %v does and leaves the flags as they are.
// %v itself would read + and # as %+v and %#v.
fn go_format_plain_verb(value: &(dyn Any + Send + Sync)) -> char {
    macro_rules! is_one_of {
        ($($t:ty),*) => { false $(|| value.is::<$t>())* };
    }
    if is_one_of!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize) {
        'd'
    } else if is_one_of!(f32, f64) {
        'g'
    } else if value.is::<bool>() {
        't'
    } else if is_one_of!(String, &str) {
        's'
    } else {
        'v'
    }
}

// fmt.Sprintf for a format that is only known when the program runs. A
// format written as a literal is expanded when the program is translated and
// does not come here. wraps is true for fmt.Errorf, where %w prints as %v.
pub(super) fn go_sprintf(format: &str, args: &[Box<dyn Any + Send + Sync>], wraps: bool) -> String {
    let mut out = String::new();
    let mut next = 0;
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = GoFormatSpec::default();
        loop {
            match chars.peek() {
                Some('+') => spec.plus = true,
                Some('-') => spec.minus = true,
                Some('#') => spec.sharp = true,
                Some(' ') => spec.space = true,
                Some('0') => spec.zero = true,
                _ => break,
            }
            chars.next();
        }
        if chars.peek() == Some(&'[') {
            panic!("go2rust: an argument index such as %[1]d is not supported in a format that is only known at run time");
        }
        match go_format_number(&mut chars, args, &mut next) {
            // A negative width from an argument means left alignment.
            Ok(Some(width)) if width < 0 => {
                spec.minus = true;
                spec.width = Some((-width) as usize);
            }
            Ok(width) => spec.width = width.map(|width| width as usize),
            Err(()) => out.push_str("%!(BADWIDTH)"),
        }
        if chars.peek() == Some(&'.') {
            chars.next();
            match go_format_number(&mut chars, args, &mut next) {
                Ok(Some(precision)) if precision < 0 => out.push_str("%!(BADPREC)"),
                Ok(precision) => spec.precision = Some(precision.unwrap_or(0) as usize),
                Err(()) => out.push_str("%!(BADPREC)"),
            }
        }
        if chars.peek() == Some(&'[') {
            panic!("go2rust: an argument index such as %[1]d is not supported in a format that is only known at run time");
        }
        let verb = match chars.next() {
            Some(verb) => verb,
            None => {
                out.push_str("%!(NOVERB)");
                break;
            }
        };
        if verb == '%' {
            out.push('%');
            continue;
        }
        let arg = match args.get(next) {
            Some(arg) => arg,
            None => {
                out.push_str(&format!("%!{}(MISSING)", verb));
                continue;
            }
        };
        next += 1;
        // In fmt.Errorf %w prints an error as %v does. A number, a string, a
        // bool or a []byte is not an error, and fmt reports the verb: once
        // for a scalar, and for each byte of a []byte.
        // A nil interface value prints <nil> for %v and %T, and fmt reports
        // any other verb.
        if go_format_is_nil(arg.as_ref()) {
            if matches!(verb, 'v' | 'T') {
                out.push_str(&go_format_pad(&spec, "<nil>".to_string(), 0, true));
            } else {
                out.push_str(&format!("%!{}(<nil>)", verb));
            }
            continue;
        }
        let verb = if verb == 'w' && wraps && !go_format_is_basic(arg.as_ref()) { 'v' } else { verb };
        match go_format_argument(&spec, verb, arg.as_ref()) {
            Some(text) => out.push_str(&text),
            None => out.push_str(&format!("%!{}({})", verb, go_format_typed_value(&spec, arg.as_ref()))),
        }
    }
    if next < args.len() {
        let extra: Vec<String> = args[next..].iter().map(|arg| go_format_typed_value(&GoFormatSpec::default(), arg.as_ref())).collect();
        out.push_str(&format!("%!(EXTRA {})", extra.join(", ")));
    }
    out
}
}
use __go_runtime_format::go_sprintf;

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
    pub func: Arc<GoCell<Option<reflect_Value>>>,
    pub name: Arc<GoCell<Option<String>>>,
    pub r#type: Arc<GoCell<Option<reflect_Type>>>,
}

impl Default for reflect_Method {
    fn default() -> Self {
        Self {
            func: Default::default(),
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
    pub fn call<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        panic!("reflect_Value.call bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn int(&self) -> i64 {
        panic!("reflect_Value.int bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn is_valid(&self) -> bool {
        panic!("reflect_Value.is_valid bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn method<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.method bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn method_by_name<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.method_by_name bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn num_field(&self) -> i64 {
        panic!("reflect_Value.num_field bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn num_method(&self) -> i64 {
        panic!("reflect_Value.num_method bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn r#type(&self) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("reflect_Value.r#type bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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
}


#[derive(Debug, Clone)]
pub struct runtime_Frame {
    pub function: Arc<GoCell<Option<String>>>,
    pub p_c: Arc<GoCell<Option<usize>>>,
}

impl Default for runtime_Frame {
    fn default() -> Self {
        Self {
            function: Arc::new(GoCell::new(Some(String::new()))),
            p_c: Arc::new(GoCell::new(Some(0))),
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


#[derive(Debug, Clone)]
pub struct runtime_MemStats {
    pub alloc: Arc<GoCell<Option<u64>>>,
    pub buck_hash_sys: Arc<GoCell<Option<u64>>>,
    pub by_size: Arc<GoCell<Option<[/* unknown struct */; 61]>>>,
    pub debug_g_c: Arc<GoCell<Option<bool>>>,
    pub enable_g_c: Arc<GoCell<Option<bool>>>,
    pub frees: Arc<GoCell<Option<u64>>>,
    pub g_c_c_p_u_fraction: Arc<GoCell<Option<f64>>>,
    pub g_c_sys: Arc<GoCell<Option<u64>>>,
    pub heap_alloc: Arc<GoCell<Option<u64>>>,
    pub heap_idle: Arc<GoCell<Option<u64>>>,
    pub heap_inuse: Arc<GoCell<Option<u64>>>,
    pub heap_objects: Arc<GoCell<Option<u64>>>,
    pub heap_released: Arc<GoCell<Option<u64>>>,
    pub heap_sys: Arc<GoCell<Option<u64>>>,
    pub last_g_c: Arc<GoCell<Option<u64>>>,
    pub lookups: Arc<GoCell<Option<u64>>>,
    pub m_cache_inuse: Arc<GoCell<Option<u64>>>,
    pub m_cache_sys: Arc<GoCell<Option<u64>>>,
    pub m_span_inuse: Arc<GoCell<Option<u64>>>,
    pub m_span_sys: Arc<GoCell<Option<u64>>>,
    pub mallocs: Arc<GoCell<Option<u64>>>,
    pub next_g_c: Arc<GoCell<Option<u64>>>,
    pub num_forced_g_c: Arc<GoCell<Option<u32>>>,
    pub num_g_c: Arc<GoCell<Option<u32>>>,
    pub other_sys: Arc<GoCell<Option<u64>>>,
    pub pause_end: Arc<GoCell<Option<[u64; 256]>>>,
    pub pause_ns: Arc<GoCell<Option<[u64; 256]>>>,
    pub pause_total_ns: Arc<GoCell<Option<u64>>>,
    pub stack_inuse: Arc<GoCell<Option<u64>>>,
    pub stack_sys: Arc<GoCell<Option<u64>>>,
    pub sys: Arc<GoCell<Option<u64>>>,
    pub total_alloc: Arc<GoCell<Option<u64>>>,
}

impl Default for runtime_MemStats {
    fn default() -> Self {
        Self {
            alloc: Arc::new(GoCell::new(Some(0))),
            buck_hash_sys: Arc::new(GoCell::new(Some(0))),
            by_size: Default::default(),
            debug_g_c: Arc::new(GoCell::new(Some(false))),
            enable_g_c: Arc::new(GoCell::new(Some(false))),
            frees: Arc::new(GoCell::new(Some(0))),
            g_c_c_p_u_fraction: Arc::new(GoCell::new(Some(0.0))),
            g_c_sys: Arc::new(GoCell::new(Some(0))),
            heap_alloc: Arc::new(GoCell::new(Some(0))),
            heap_idle: Arc::new(GoCell::new(Some(0))),
            heap_inuse: Arc::new(GoCell::new(Some(0))),
            heap_objects: Arc::new(GoCell::new(Some(0))),
            heap_released: Arc::new(GoCell::new(Some(0))),
            heap_sys: Arc::new(GoCell::new(Some(0))),
            last_g_c: Arc::new(GoCell::new(Some(0))),
            lookups: Arc::new(GoCell::new(Some(0))),
            m_cache_inuse: Arc::new(GoCell::new(Some(0))),
            m_cache_sys: Arc::new(GoCell::new(Some(0))),
            m_span_inuse: Arc::new(GoCell::new(Some(0))),
            m_span_sys: Arc::new(GoCell::new(Some(0))),
            mallocs: Arc::new(GoCell::new(Some(0))),
            next_g_c: Arc::new(GoCell::new(Some(0))),
            num_forced_g_c: Arc::new(GoCell::new(Some(0))),
            num_g_c: Arc::new(GoCell::new(Some(0))),
            other_sys: Arc::new(GoCell::new(Some(0))),
            pause_end: Default::default(),
            pause_ns: Default::default(),
            pause_total_ns: Arc::new(GoCell::new(Some(0))),
            stack_inuse: Arc::new(GoCell::new(Some(0))),
            stack_sys: Arc::new(GoCell::new(Some(0))),
            sys: Arc::new(GoCell::new(Some(0))),
            total_alloc: Arc::new(GoCell::new(Some(0))),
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


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct unique_Handle<point>;

impl std::fmt::Display for unique_Handle<point> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<unique_Handle<point>>")
    }
}


impl unique_Handle<point> {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn value(&self) -> Arc<GoCell<Option<point>>> {
        panic!("unique_Handle<point>.value bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub mod reflect {
    use super::*;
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
}


pub mod unique {
    use super::*;
    pub fn make<T>(_arg0: Arc<GoCell<Option<T>>>) -> Arc<GoCell<Option<unique_Handle<T>>>> {
        panic!("make bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub trait loader: std::fmt::Display + Any {
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool;
    fn load(&self) -> i64;
}

impl Clone for Box<dyn loader + Send + Sync> {
    fn clone(&self) -> Self {
        loader::__go_clone_box_loader(self.as_ref())
    }
}

#[derive(Clone)]
pub struct locked {
    pub mutex: GoMutex,
    pub n: Arc<GoCell<Option<i64>>>,
}

impl locked {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.mutex.clone();
        let __go_clone_1_0 = { let __guard = self.n.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            mutex: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for locked {
    fn default() -> Self {
        let __go_default_0_0 = GoMutex::new();
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            mutex: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for locked {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.n.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.n.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{n:{}}}", __go_fmt_0);
        }
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for locked {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.mutex.lock().unwrap().as_ref().cloned() }; let __right = { other.mutex.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.n.lock().unwrap().as_ref().cloned() }; let __right = { other.n.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for locked {}

impl PartialOrd for locked {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for locked {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.mutex.lock().unwrap().as_ref().cloned() };
            let __right = { other.mutex.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.n.lock().unwrap().as_ref().cloned() };
            let __right = { other.n.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct waiting {
    pub wait_group: WaitGroup,
}

impl waiting {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.wait_group.clone();
        Self {
            wait_group: __go_clone_0_0,
        }
    }
}


impl Default for waiting {
    fn default() -> Self {
        let __go_default_0_0 = WaitGroup::nil();
        Self {
            wait_group: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for waiting {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}
impl PartialEq for waiting {
    fn eq(&self, other: &Self) -> bool {
        (
            WaitGroup::go_ptr_eq(&self.wait_group, &other.wait_group)
        )
    }
}

impl Eq for waiting {}

impl PartialOrd for waiting {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for waiting {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            match self.wait_group.go_ptr_key().cmp(&other.wait_group.go_ptr_key()) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct counted {
    pub int64: Arc<GoCell<Option<atomic_Int64>>>,
}

impl counted {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.int64.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            int64: __go_clone_0_0,
        }
    }
}


impl Default for counted {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            int64: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for counted {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.int64.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.int64.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{Int64:{}}}", __go_fmt_0);
        }
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for counted {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.int64.lock().unwrap().as_ref().cloned() }; let __right = { other.int64.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for counted {}

impl PartialOrd for counted {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for counted {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.int64.lock().unwrap().as_ref().cloned() };
            let __right = { other.int64.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Debug, Clone)]
pub struct point {
    pub x: Arc<GoCell<Option<i64>>>,
    pub y: Arc<GoCell<Option<i64>>>,
}

impl point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for point {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.x.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.x.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.y.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.y.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{x:{} y:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for point {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.x.lock().unwrap().as_ref().cloned() }; let __right = { other.x.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.y.lock().unwrap().as_ref().cloned() }; let __right = { other.y.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for point {}

impl PartialOrd for point {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for point {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.x.lock().unwrap().as_ref().cloned() };
            let __right = { other.x.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.y.lock().unwrap().as_ref().cloned() };
            let __right = { other.y.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        std::cmp::Ordering::Equal
    }
}


#[derive(Clone)]
pub struct tree {
    pub pointer: Arc<GoCell<Option<GoAtomicPointer<tree>>>>,
    pub handle: Arc<GoCell<Option<unique_Handle<point>>>>,
}

impl tree {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.pointer.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.handle.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            pointer: __go_clone_0_0,
            handle: __go_clone_1_0,
        }
    }
}


impl Default for tree {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(Default::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(Default::default())));
        Self {
            pointer: __go_default_0_0,
            handle: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for tree {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.pointer.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.pointer.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.handle.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.handle.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{Pointer:{} Handle:{}}}", __go_fmt_0, __go_fmt_1);
        }
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}
impl PartialEq for tree {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.pointer.lock().unwrap().as_ref().cloned() }; let __right = { other.pointer.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.handle.lock().unwrap().as_ref().cloned() }; let __right = { other.handle.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}

impl Eq for tree {}

impl PartialOrd for tree {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for tree {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        {
            let __left = { self.pointer.lock().unwrap().as_ref().cloned() };
            let __right = { other.pointer.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.handle.lock().unwrap().as_ref().cloned() };
            let __right = { other.handle.lock().unwrap().as_ref().cloned() };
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
    fn r#do(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>);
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
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn r#do(&self);
}

impl Clone for Box<dyn AnonymousInterface2 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface2::__go_clone_box_anonymous_interface2(self.as_ref())
    }
}

pub trait AnonymousInterface3: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool;
    fn go(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>);
}

impl Clone for Box<dyn AnonymousInterface3 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface3::__go_clone_box_anonymous_interface3(self.as_ref())
    }
}

pub trait AnonymousInterface4: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface4(&self) -> Box<dyn AnonymousInterface4 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface4(&self, other: &(dyn AnonymousInterface4 + Send + Sync)) -> bool;
    fn next(&self) -> (Arc<GoCell<Option<runtime_Frame>>>, bool);
}

impl Clone for Box<dyn AnonymousInterface4 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface4::__go_clone_box_anonymous_interface4(self.as_ref())
    }
}

pub trait AnonymousInterface5: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface5(&self) -> Box<dyn AnonymousInterface5 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool;
    fn value(&self) -> Arc<GoCell<Option<point>>>;
}

impl Clone for Box<dyn AnonymousInterface5 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface5::__go_clone_box_anonymous_interface5(self.as_ref())
    }
}

pub trait AnonymousInterface6: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface6(&self) -> Box<dyn AnonymousInterface6 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface6(&self, other: &(dyn AnonymousInterface6 + Send + Sync)) -> bool;
    fn load(&self) -> Arc<GoCell<Option<point>>>;
}

impl Clone for Box<dyn AnonymousInterface6 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface6::__go_clone_box_anonymous_interface6(self.as_ref())
    }
}

pub trait AnonymousInterface7: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface7(&self) -> Box<dyn AnonymousInterface7 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface7(&self, other: &(dyn AnonymousInterface7 + Send + Sync)) -> bool;
    fn done(&self);
}

impl Clone for Box<dyn AnonymousInterface7 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface7::__go_clone_box_anonymous_interface7(self.as_ref())
    }
}

impl counted {
    pub fn add<T0: 'static>(&self, _arg0: T0) -> i64 {
        let embedded = self.int64.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.add(_arg0)
    }

    pub fn and<T0: 'static>(&self, _arg0: T0) -> i64 {
        let embedded = self.int64.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.and(_arg0)
    }

    pub fn compare_and_swap<T0: 'static, T1: 'static>(&self, _arg0: T0, _arg1: T1) -> bool {
        let embedded = self.int64.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.compare_and_swap(_arg0, _arg1)
    }

    pub fn load(&self) -> i64 {
        let embedded = self.int64.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.load()
    }

    pub fn or<T0: 'static>(&self, _arg0: T0) -> i64 {
        let embedded = self.int64.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.or(_arg0)
    }

    pub fn store<T0: 'static>(&self, _arg0: T0) {
        let embedded = self.int64.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.store(_arg0)
    }

    pub fn swap<T0: 'static>(&self, _arg0: T0) -> i64 {
        let embedded = self.int64.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.swap(_arg0)
    }
}

impl loader for counted {
    fn load(&self) -> i64 {
        counted::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<counted>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct countedPtr(pub Arc<GoCell<Option<counted>>>);

impl std::fmt::Display for countedPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl loader for countedPtr {
    fn load(&self) -> i64 {
        let __recv_ptr: *const counted = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const counted };
        let __recv = unsafe { &*__recv_ptr };
        counted::load(__recv)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<countedPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl locked {
}

impl tree {
    pub fn value(&self) -> Arc<GoCell<Option<point>>> {
        let embedded = self.handle.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.value()
    }
}

impl AnonymousInterface5 for tree {
    fn value(&self) -> Arc<GoCell<Option<point>>> {
        tree::value(self)
    }
    fn __go_clone_box_anonymous_interface5(&self) -> Box<dyn AnonymousInterface5 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<tree>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct treePtr(pub Arc<GoCell<Option<tree>>>);

impl std::fmt::Display for treePtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface5 for treePtr {
    fn value(&self) -> Arc<GoCell<Option<point>>> {
        let __recv_ptr: *const tree = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const tree };
        let __recv = unsafe { &*__recv_ptr };
        tree::value(__recv)
    }
    fn __go_clone_box_anonymous_interface5(&self) -> Box<dyn AnonymousInterface5 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<treePtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl waiting {
}

impl AnonymousInterface3 for waiting {
    fn go(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
        waiting::go(self, __arg0)
    }
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<waiting>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct waitingPtr(pub Arc<GoCell<Option<waiting>>>);

impl std::fmt::Display for waitingPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface3 for waitingPtr {
    fn go(&self, __arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
        let __recv_ptr: *const waiting = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const waiting };
        let __recv = unsafe { &*__recv_ptr };
        waiting::go(__recv, __arg0)
    }
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<waitingPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface7 for waiting {
    fn done(&self) {
        waiting::done(self)
    }
    fn __go_clone_box_anonymous_interface7(&self) -> Box<dyn AnonymousInterface7 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface7 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface7(&self, other: &(dyn AnonymousInterface7 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<waiting>() {
            self == __other
        } else {
            false
        }
    }
}

impl AnonymousInterface7 for waitingPtr {
    fn done(&self) {
        let __recv_ptr: *const waiting = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const waiting };
        let __recv = unsafe { &*__recv_ptr };
        waiting::done(__recv)
    }
    fn __go_clone_box_anonymous_interface7(&self) -> Box<dyn AnonymousInterface7 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface7 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface7(&self, other: &(dyn AnonymousInterface7 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<waitingPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface1 for GoOnce {
    fn r#do(&self, arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
        <GoOnce>::r#do(self, arg0)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<GoOnce>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface3 for WaitGroup {
    fn go(&self, arg0: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
        <WaitGroup>::go(self, arg0)
    }
    fn __go_clone_box_anonymous_interface3(&self) -> Box<dyn AnonymousInterface3 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface3(&self, other: &(dyn AnonymousInterface3 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<WaitGroup>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface4 for runtime_Frames {
    fn next(&self) -> (Arc<GoCell<Option<runtime_Frame>>>, bool) {
        <runtime_Frames>::next(self)
    }
    fn __go_clone_box_anonymous_interface4(&self) -> Box<dyn AnonymousInterface4 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface4 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface4(&self, other: &(dyn AnonymousInterface4 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<runtime_Frames>() {
            false
        } else {
            false
        }
    }
}

impl AnonymousInterface7 for WaitGroup {
    fn done(&self) {
        <WaitGroup>::done(self)
    }
    fn __go_clone_box_anonymous_interface7(&self) -> Box<dyn AnonymousInterface7 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface7 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface7(&self, other: &(dyn AnonymousInterface7 + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<WaitGroup>() {
            false
        } else {
            false
        }
    }
}

impl loader for atomic_Int64 {
    fn load(&self) -> i64 {
        <atomic_Int64>::load(self)
    }
    fn __go_clone_box_loader(&self) -> Box<dyn loader + Send + Sync> {
        Box::new(self.clone()) as Box<dyn loader + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_loader(&self, other: &(dyn loader + Send + Sync)) -> bool {
        if let Some(_other) = other.__go_as_any().downcast_ref::<atomic_Int64>() {
            false
        } else {
            false
        }
    }
}

pub fn show(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
    let mut t = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
    print!("{} {} {}\n", format!("{}", go_format_plus(false, || match t.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() })), format!("{}", (*(*t.lock().unwrap().as_ref().unwrap()).kind().lock().unwrap().as_ref().unwrap())), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).num_method()));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __tmp_x < __tmp_y } {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        println!("{} {} {} {}", format!("{}", "  ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), go_format_plus(false, || format!("{}", match (*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() })), go_format_plus(false, || format!("{}", format!("{}", (*({
    let __recv = {
        let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
            { let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() },
        );
        __result
    };
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
    __result
}).lock().unwrap().as_ref().unwrap())))));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
}

pub fn counts__atomic__uintptr() {
    { let __range_values = Vec::<reflect_Type>::from([{ let __v = reflect::type_for::<atomic_Uintptr>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = reflect::type_for::<atomic_Uintptr>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); for t in __range_values.iter() {
        print!("{} {} {}\n", format!("{}", go_format_plus(false, || t)), format!("{}", (*t.kind().lock().unwrap().as_ref().unwrap())), format!("{}", t.num_method()));
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = t.num_method(); __tmp_x < __tmp_y } {
        let mut m = t.method(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        println!("{} {} {} {}", format!("{}", "  ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_in()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_out()));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    } }
}

pub fn counts__runtime__block_profile_record() {
    { let __range_values = Vec::<reflect_Type>::from([{ let __v = reflect::type_for::<runtime_BlockProfileRecord>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = reflect::type_for::<runtime_BlockProfileRecord>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); for t in __range_values.iter() {
        print!("{} {} {}\n", format!("{}", go_format_plus(false, || t)), format!("{}", (*t.kind().lock().unwrap().as_ref().unwrap())), format!("{}", t.num_method()));
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = t.num_method(); __tmp_x < __tmp_y } {
        let mut m = t.method(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        println!("{} {} {} {}", format!("{}", "  ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_in()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_out()));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    } }
}

pub fn counts__runtime__func() {
    { let __range_values = Vec::<reflect_Type>::from([{ let __v = reflect::type_for::<runtime_Func>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = reflect::type_for::<runtime_Func>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); for t in __range_values.iter() {
        print!("{} {} {}\n", format!("{}", go_format_plus(false, || t)), format!("{}", (*t.kind().lock().unwrap().as_ref().unwrap())), format!("{}", t.num_method()));
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = t.num_method(); __tmp_x < __tmp_y } {
        let mut m = t.method(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        println!("{} {} {} {}", format!("{}", "  ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_in()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_out()));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    } }
}

pub fn counts__runtime__mem_profile_record() {
    { let __range_values = Vec::<reflect_Type>::from([{ let __v = reflect::type_for::<runtime_MemProfileRecord>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = reflect::type_for::<runtime_MemProfileRecord>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); for t in __range_values.iter() {
        print!("{} {} {}\n", format!("{}", go_format_plus(false, || t)), format!("{}", (*t.kind().lock().unwrap().as_ref().unwrap())), format!("{}", t.num_method()));
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = t.num_method(); __tmp_x < __tmp_y } {
        let mut m = t.method(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        println!("{} {} {} {}", format!("{}", "  ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_in()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_out()));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    } }
}

pub fn counts__runtime__stack_record() {
    { let __range_values = Vec::<reflect_Type>::from([{ let __v = reflect::type_for::<runtime_StackRecord>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = reflect::type_for::<runtime_StackRecord>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); for t in __range_values.iter() {
        print!("{} {} {}\n", format!("{}", go_format_plus(false, || t)), format!("{}", (*t.kind().lock().unwrap().as_ref().unwrap())), format!("{}", t.num_method()));
        let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = t.num_method(); __tmp_x < __tmp_y } {
        let mut m = t.method(Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));
        println!("{} {} {} {}", format!("{}", "  ".to_string()), format!("{}", (*{ let __field = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_in()), format!("{}", (*(*m.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).num_out()));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    } }
}

pub fn both__sync__mutex() {
    show(Arc::new(GoCell::new(Some(Box::new(GoMutex::new().clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*GoMutex::new().lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__sync__r_w_mutex() {
    show(Arc::new(GoCell::new(Some(Box::new(GoRWMutex::new().clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*GoRWMutex::new().lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__sync__wait_group() {
    show(Arc::new(GoCell::new(Some(Box::new(WaitGroup::new().clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*WaitGroup::new().lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__sync__once() {
    show(Arc::new(GoCell::new(Some(Box::new(GoOnce::new().clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*GoOnce::new().lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__sync__pool() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(sync_Pool::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(sync_Pool::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__sync__map() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(sync_Map::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(sync_Map::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__sync__cond() {
    show(Arc::new(GoCell::new(Some(Box::new(GoCond::new().clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*GoCond::new().lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__bool() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(atomic_Bool::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(atomic_Bool::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__int32() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(atomic_Int32::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(atomic_Int32::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__int64() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(atomic_Int64::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(atomic_Int64::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__uint32() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(atomic_Uint32::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(atomic_Uint32::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__uint64() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(atomic_Uint64::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(atomic_Uint64::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__value() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(atomic_Value::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(atomic_Value::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__pointer_int() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<i64>::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(GoAtomicPointer::<i64>::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__pointer_sync__once() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<GoOnce>::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(GoAtomicPointer::<GoOnce>::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__unique__handle_string() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(unique_Handle::<String>::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(unique_Handle::<String>::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__runtime__cleanup() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_Cleanup::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(runtime_Cleanup::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__runtime__frame() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_Frame::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(runtime_Frame::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__runtime__frames() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_Frames::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(runtime_Frames::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__runtime__mem_stats() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_MemStats::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(runtime_MemStats::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__runtime__panic_nil_error() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_PanicNilError::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(runtime_PanicNilError::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__runtime__pinner() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_Pinner::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(runtime_Pinner::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__runtime__type_assertion_error() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_TypeAssertionError::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(runtime_TypeAssertionError::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__locked() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(locked::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(locked::default()))).lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__waiting() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(waiting::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(waiting::default()))).lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__counted() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(counted::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(counted::default()))).lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__atomic__pointer_point() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<point>::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(GoAtomicPointer::<point>::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__unique__handle_point() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(unique_Handle::<point>::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(unique_Handle::<point>::default()))).lock().unwrap().as_ref().unwrap()).clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn both__tree() {
    show(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(tree::default()))).clone()) as Box<dyn Any + Send + Sync>))));
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = (*Arc::new(GoCell::new(Some(tree::default()))).lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }) as Box<dyn Any + Send + Sync>; __arg_value }))));
}

pub fn recovered(f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(None));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut v_defer_captured = v.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v_defer_captured = v_defer_captured.clone();
        if let Some(__shared) = go_any_store(&v_defer_captured, go_recover().clone()) { v_defer_captured = __shared; };
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __f: Arc<dyn Fn() -> () + Send + Sync> = f.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        {
        *v.lock().unwrap() = None;;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return v.clone();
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
            v.clone()
        }
    }
}

fn main() {
    go_install_panic_exit();
    both__sync__mutex();
    both__sync__r_w_mutex();
    both__sync__wait_group();
    both__sync__once();
    both__sync__pool();
    both__sync__map();
    both__sync__cond();
    show(Arc::new(GoCell::new(Some({ let __arg_value = Box::new({ let __v = {
        let __recv = GoRWMutex::new();
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).r_locker();
        __result
    }; let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __arg_value }))));
    both__atomic__bool();
    both__atomic__int32();
    both__atomic__int64();
    both__atomic__uint32();
    both__atomic__uint64();
    counts__atomic__uintptr();
    both__atomic__value();
    both__atomic__pointer_int();
    both__atomic__pointer_sync__once();
    both__unique__handle_string();
    counts__runtime__block_profile_record();
    both__runtime__cleanup();
    both__runtime__frame();
    both__runtime__frames();
    counts__runtime__func();
    counts__runtime__mem_profile_record();
    both__runtime__mem_stats();
    both__runtime__panic_nil_error();
    both__runtime__pinner();
    counts__runtime__stack_record();
    both__runtime__type_assertion_error();
    let mut s: Arc<GoCell<Option<Vec<i64>>>> = Arc::new(GoCell::new(None));
    let mut p: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(None));
    let mut m: Arc<GoCell<Option<BTreeMap<i64, Arc<GoCell<Option<i64>>>>>>> = Arc::new(GoCell::new(None));
    let mut c: GoChannel<i64> = <GoChannel<i64>>::default();
    let mut a: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new("text".to_string()) as Box<dyn Any + Send + Sync>)));
    let mut zero = Arc::new(GoCell::new(Some(0i64)));
    let s_closure_clone = s.clone(); let zero_closure_clone = zero.clone(); show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    let p_closure_clone = p.clone(); show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = { let __v = (*p_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    let zero_closure_clone = zero.clone(); show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = { let __tmp_x = 1; let __tmp_y = { let __v = (*zero_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }; i64::wrapping_div(__tmp_x, __tmp_y) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    let m_closure_clone = m.clone(); show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __map_key = 1; let __map_value = Arc::new(GoCell::new(Some(1))); (*m_closure_clone.lock().unwrap().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    let c_closure_clone = c.clone(); show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        c_closure_clone.close();
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    let a_closure_clone = a.clone(); show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = a_closure_clone.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || -> () {
        std::panic::panic_any(format!("{}", None));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    show(recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some(BTreeMap::<GoAnyKey, Arc<GoCell<Option<i64>>>>::from([({ let _ = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move || {
    }) as Arc<dyn Fn() -> () + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>))); GoAnyKey::unhashable(false, "func()") }, Arc::new(GoCell::new(Some(1i64))))]))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))).clone());
    show(Arc::new(GoCell::new(Some({ let __err_holder = Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("made".to_string()))))).clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } }))));
    bounds();
    both__locked();
    both__waiting();
    both__counted();
    both__atomic__pointer_point();
    both__unique__handle_point();
    both__tree();
    assertions();
    calls();
}

pub fn fields(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) {
    let mut r = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
    println!("{} {} {} {}", go_format_plus(false, || format!("{}", { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })), go_format_plus(false, || format!("{}", format!("{}", (*((*r.lock().unwrap().as_ref().unwrap()).r#type()).lock().unwrap().as_ref().unwrap())))), format!("{}", (*{
        let __recv = (*r.lock().unwrap().as_ref().unwrap()).r#type();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).pkg_path();
        __result
    }.lock().unwrap().as_ref().unwrap())), format!("{}", {
        let __recv = (*r.lock().unwrap().as_ref().unwrap()).r#type();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).comparable();
        __result
    }));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*r.lock().unwrap().as_ref().unwrap()).num_field(); __tmp_x < __tmp_y } {
        let mut f = {
            let __recv = (*r.lock().unwrap().as_ref().unwrap()).r#type();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).field(
                Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
            );
            __result
        };
        println!("{} {} {} {} {} {} {}", format!("{}", "  ".to_string()), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), go_format_plus(false, || format!("{}", match (*f.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() })), format!("{}", (*(*(*f.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).kind().lock().unwrap().as_ref().unwrap())), format!("{}", (*(*(*f.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).pkg_path().lock().unwrap().as_ref().unwrap())), format!("{}", (*{ let __field = (*f.lock().unwrap().as_ref().unwrap()).offset.clone(); __field }.lock().unwrap().as_ref().unwrap())), format!("{}", (*f.lock().unwrap().as_ref().unwrap()).is_exported()));
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
}

pub fn bounds() {
    let mut s = Arc::new(GoCell::new(Some({ let mut v: Vec<i64> = (0..(5) as usize).map(|_| 0i64).collect(); v.truncate((3) as usize); v })));
    let (mut low, mut high, mut over) = (Arc::new(GoCell::new(Some((-1i64)))), Arc::new(GoCell::new(Some(4i64))), Arc::new(GoCell::new(Some(9i64))));
    let high_closure_clone = high.clone(); let low_closure_clone = low.clone(); let over_closure_clone = over.clone(); let s_closure_clone = s.clone(); { let __range_values = vec![
    Arc::new(GoCell::new(Some({ let over_closure_clone_closure_clone = over_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = { let __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*over_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let low_closure_clone_closure_clone = low_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = { let __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*low_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let over_closure_clone_closure_clone = over_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({
            let __seq_holder = s_closure_clone_closure_clone.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __v = (*over_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let low_closure_clone_closure_clone = low_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({
            let __seq_holder = s_closure_clone_closure_clone.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = ({ let __v = (*low_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let high_closure_clone_closure_clone = high_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({
            let __seq_holder = s_closure_clone_closure_clone.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = ({ let __v = (*high_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let low_closure_clone_closure_clone = low_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({
            let __seq_holder = s_closure_clone_closure_clone.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = ({ let __v = (*low_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __high = __seq.len();
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let over_closure_clone_closure_clone = over_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({
            let mut __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
            let __low = 0;
            let __high = (1) as usize;
            let __max = ({ let __v = (*over_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let high_closure_clone_closure_clone = high_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({
            let mut __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
            let __low = 0;
            let __high = ({ let __v = (*high_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize;
            let __max = (3) as usize;
            __seq.reslice3_zeroed(__low, __high, __max)
        })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let high_closure_clone_closure_clone = high_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ({ let __v = (*high_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; let __high = (3) as usize; let __max = (5) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = { let __v = (*s_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let over_closure_clone_closure_clone = over_closure_clone.clone(); Arc::new(move || {
        let _ = { let __s = &("text".to_string()); __s.as_bytes()[({ let __v = (*over_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize] };
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
    Arc::new(GoCell::new(Some({ let over_closure_clone_closure_clone = over_closure_clone.clone(); Arc::new(move || {
        let _ = Arc::new(GoCell::new(Some({ let __s = &("text".to_string()); let __low = ({ let __v = (*over_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize; __s[__low..].to_string() })));
    }) as Arc<dyn Fn() -> () + Send + Sync> }))),
]; for f in __range_values.iter().cloned() {
        let mut v = recovered(f.clone());
        print!("{}\n   {}\n", format!("{}", go_format_plus(false, || { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })), format!("{:#}", go_format_plus(true, || format!("{:#}", (*Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))).lock().unwrap().as_ref().unwrap())))));
    } }
    let over_closure_clone = over.clone(); let s_closure_clone = s.clone(); let (mut first, mut second) = ({ let __tuple_value = recovered(Arc::new(GoCell::new(Some({ let over_closure_clone_closure_clone = over_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = { let __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*over_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))).clone(); __tuple_value }, { let __tuple_value = recovered(Arc::new(GoCell::new(Some({ let over_closure_clone_closure_clone = over_closure_clone.clone(); let s_closure_clone_closure_clone = s_closure_clone.clone(); Arc::new(move || {
        let _ = { let __seq = { let __seq_holder = s_closure_clone_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*over_closure_clone_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }) as Arc<dyn Fn() -> () + Send + Sync> })))).clone(); __tuple_value });
    let low_closure_clone = low.clone(); let s_closure_clone = s.clone(); println!("{} {}", format!("{}", go_any_eq(&first, &second)), format!("{}", go_any_eq(&first, &recovered(Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = { let __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*low_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))))));
    fields(go_any_handle_copy(&first));
}

pub fn attempt(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        println!("{} {} {}", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", "->".to_string()), go_format_plus(false, || format!("{}", { let __text = match (go_recover()).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })));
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

pub fn assertions() {
    let (_, mut ok) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(GoOnce::new().clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GoOnce>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
        }
    });
    println!("{} {}", format!("{}", "Once.Do".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(GoOnce { ..Default::default() }) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GoOnce>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
        }
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "Once value".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(GoOnce::new().clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface2 + Send + Sync>>)), false)
        }
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "Once.Do()".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let __asserted = GoRWMutex::new();
        (__asserted.clone(), true)
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "RWMutex Locker".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let __asserted = Arc::new(GoCell::new(Some(locked { mutex: GoMutex::new(), n: Arc::new(GoCell::new(Some(0))) })));
        (__asserted.clone(), true)
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "locked Locker".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(waiting { wait_group: WaitGroup::new() }) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<WaitGroup>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<waiting>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<waitingPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface3 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<waiting>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(waitingPtr(typed_val.clone())) as Box<dyn AnonymousInterface3 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface3 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface3 + Send + Sync>>)), false)
        }
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "waiting.Go".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(runtime_Frames::default()))).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<runtime_Frames>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface4 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface4 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface4 + Send + Sync>>)), false)
        }
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "Frames.Next".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(unique::make(point { x: Arc::new(GoCell::new(Some(1))), y: Arc::new(GoCell::new(Some(2))), ..Default::default() })) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<tree>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<treePtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<tree>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(treePtr(typed_val.clone())) as Box<dyn AnonymousInterface5 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface5 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface5 + Send + Sync>>)), false)
        }
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "Handle.Value".to_string()), format!("{}", ok));
    { let (__tmp_0, __tmp_1) = ({
        let val = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GoAtomicPointer::<point>::default()))).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface6 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface6 + Send + Sync>>)), false)
        }
    }); ok = __tmp_1; };
    println!("{} {}", format!("{}", "Pointer.Load".to_string()), format!("{}", ok));
    attempt(
        Arc::new(GoCell::new(Some("value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Box::new(WaitGroup { ..Default::default() }) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<WaitGroup>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface7 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<waiting>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface7 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<waitingPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface7 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<waiting>>>>() {
                Arc::new(GoCell::new(Some(Box::new(waitingPtr(typed_val.clone())) as Box<dyn AnonymousInterface7 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    attempt(
        Arc::new(GoCell::new(Some("missing".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Box::new(GoOnce::new().clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<sync_Locker>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "sync.Locker")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "sync.Locker")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    attempt(
        Arc::new(GoCell::new(Some("signature".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(atomic_Int32::default()))).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<atomic_Int64>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loader + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<countedPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loader + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<counted>>>>() {
                Arc::new(GoCell::new(Some(Box::new(countedPtr(typed_val.clone())) as Box<dyn loader + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    attempt(
        Arc::new(GoCell::new(Some("handle".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Box::new(unique::make(1)) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<atomic_Int64>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loader + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<countedPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loader + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<counted>>>>() {
                Arc::new(GoCell::new(Some(Box::new(countedPtr(typed_val.clone())) as Box<dyn loader + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn calls() {
    let mut n = Arc::new(GoCell::new(Some(atomic_Int64 { ..Default::default() })));
    { let __recv = n.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.store(7 as i64); __result };
    let mut l: Arc<GoCell<Option<Box<dyn loader + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new({ let __arg_holder = n.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn loader + Send + Sync>)));
    println!("{}", format!("{}", { let __recv = (*l.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.load(); __result }));

    let mut v = { let __reflect_target = n.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Int64".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.align64".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int64".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(6)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
    println!("{} {}", format!("{}", {
        let __recv = {
            let __seq = { let __seq_holder = {
                let __recv = (*v.lock().unwrap().as_ref().unwrap()).method_by_name("Add".to_string());
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                    Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
                );
                __result
            }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
            __seq[(0) as usize].clone()
        };
        let __result = __recv.int();
        __result
    }), format!("{}", { let __recv = n.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.load(); __result }));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = (*v.lock().unwrap().as_ref().unwrap()).num_method(); __tmp_x < __tmp_y } {
        if {
            let __tmp_x = { let __selector_holder = (*{
                let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                    Arc::new(GoCell::new(Some({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))),
                );
                __result
            }.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned };
            let __tmp_y = "Swap".to_string();
            __tmp_x == __tmp_y
        } {
        println!("{} {}", go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method({ let __arg_holder = i.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
            );
            __result
        }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })), format!("{}", { let __recv = n.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.load(); __result }));
    }
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    let mut add = {
        let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
            Arc::new(GoCell::new(Some(0))),
        );
        __result
    };
    println!("{} {} {}", format!("{}", (*{ let __field = (*add.lock().unwrap().as_ref().unwrap()).name.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = (*(*add.lock().unwrap().as_ref().unwrap()).func.lock().unwrap().as_ref().unwrap()).call(Arc::new(GoCell::new(Some(vec![({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }), { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])))).clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })), format!("{}", { let __recv = n.clone(); let __recv_ptr: *mut atomic_Int64 = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Int64 }; let __result = unsafe { &mut *__recv_ptr }.load(); __result }));

    let mut c = {
        let __owner = Arc::new(GoCell::new(Some(counted { ..Default::default() })));
        let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().int64.clone() };
        let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
        go_register_embedded_owner(__embedded_key, __owner.clone());
        __owner
    };
    {
        let __recv = {
            let __recv = { let __reflect_target = c.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.counted".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Int64".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Int64".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Store".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    println!("{} {}", format!("{}", { let __recv = c.clone(); let __recv_ptr: *mut counted = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut counted }; let __result = unsafe { &mut *__recv_ptr }.load(); __result }), format!("{}", {
        let __recv = ({
        let val = Arc::new(GoCell::new(Some(Box::new(c.clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<atomic_Int64>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loader + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<countedPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn loader + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<counted>>>>() {
                Arc::new(GoCell::new(Some(Box::new(countedPtr(typed_val.clone())) as Box<dyn loader + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
        let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
        let __result = __recv.load();
        __result
    }));

    let mut m = Arc::new(GoCell::new(Some(locked { mutex: GoMutex::new(), n: Arc::new(GoCell::new(Some(0))) })));
    {
        let __recv = {
            let __recv = { let __reflect_target = m.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.locked".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Mutex".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("n".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Mutex".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("mu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Lock".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            (),
        );
        __result
    };
    println!("{} {}", format!("{}", { let __recv = m.clone(); let __recv_ptr: *mut locked = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut locked }; let __result = unsafe { &mut *__recv_ptr }.try_lock(); __result }), go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = {
        let __recv = {
            let __recv = { let __reflect_target = m.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.locked".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Mutex".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("n".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Mutex".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("mu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "TryLock".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            (),
        );
        __result
    }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));
    {
        let __recv = {
            let __recv = { let __reflect_target = m.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.locked".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("Mutex".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("n".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Mutex".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("mu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Unlock".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            (),
        );
        __result
    };
    println!("{}", format!("{}", { let __recv = m.clone(); let __recv_ptr: *mut locked = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut locked }; let __result = unsafe { &mut *__recv_ptr }.try_lock(); __result }));

    let mut rw = GoRWMutex::new();
    let mut reader = rw.r_locker();
    {
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Lock".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            (),
        );
        __result
    };
    println!("{} {}", format!("{}", rw.try_lock()), format!("{}", rw.try_r_lock()));
    rw.r_unlock();
    (*reader.lock().unwrap().as_ref().unwrap()).unlock();
    println!("{}", format!("{}", rw.try_lock()));
    println!("{} {} {}", go_format_plus(false, || format!("{}", format!("{}", (*({
    let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Locker".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
    __result
}).lock().unwrap().as_ref().unwrap())))), format!("{}", (*{
    let __recv = {
        let __recv = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Locker".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
        __result
    };
    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).kind();
    __result
}.lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = (*rw.r_locker().lock().unwrap().as_ref().unwrap()).clone(); let __tmp_y = ({ let __v = (*reader.lock().unwrap().as_ref().unwrap()).clone(); __v }); __tmp_x == __tmp_y }));

    let mut w = Arc::new(GoCell::new(Some(waiting {
        wait_group: WaitGroup::new().clone(),
        ..Default::default()
    })));
    let mut ran = Arc::new(GoCell::new(Some(0i64)));
    let mut ran_closure_clone = ran.clone(); {
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Go".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    {
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Wait".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            (),
        );
        __result
    };
    let mut once = GoOnce::new();
    for _ in 0..((3) as i64) {
        let mut ran_closure_clone = ran.clone(); {
            let __recv = {
                let __recv = { let __reflect_target = once.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Once".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("done".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("m".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Bool".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Mutex".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("mu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                    "Do".to_string(),
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
            );
            __result
        };
    }
    println!("{}", format!("{}", { let __v = (*ran.lock().unwrap().as_ref().unwrap()).clone(); __v }));

    let mut kept: Arc<GoCell<Option<sync_Map>>> = Arc::new(GoCell::new(Some(Default::default())));
    {
        let __recv = {
            let __recv = { let __reflect_target = kept.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Map".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("m".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.HashTrieMap[interface {},interface {}]".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("inited".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("initMu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("root".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("keyHash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("valEqual".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("seed".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Store".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    let mut got = {
        let __recv = {
            let __recv = { let __reflect_target = kept.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.Map".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("m".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("sync.HashTrieMap[interface {},interface {}]".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("inited".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("initMu".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("root".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("keyHash".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("valEqual".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("seed".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Load".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    let mut got = { let __slice_header = GoSliceHeader::go_slice_header(&got); Arc::new(GoCell::new(__slice_header)) };
    println!("{} {}", go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = got.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })), go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = got.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() })));

    let mut h = unique::make(point { x: Arc::new(GoCell::new(Some(3))), y: Arc::new(GoCell::new(Some(4))), ..Default::default() });
    println!("{} {}", go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = {
        let __recv = {
            let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Value".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            (),
        );
        __result
    }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })), go_format_plus(false, || format!("{}", (*{
        let __recv = ({
        let val = Arc::new(GoCell::new(Some(Box::new(h.clone().clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<tree>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<treePtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<tree>>>>() {
                Arc::new(GoCell::new(Some(Box::new(treePtr(typed_val.clone())) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
        let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
        let __result = __recv.value();
        __result
    }.lock().unwrap().as_ref().unwrap()))));

    let mut p = Arc::new(GoCell::new(Some(GoAtomicPointer::<point> { ..Default::default() })));
    {
        let __recv = {
            let __recv = { let __reflect_target = p.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Pointer[main.point]".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("[0]*main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(17)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("*main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(22)))), elem: Arc::new(GoCell::new(Some(Box::new(GoReflectType { name: Arc::new(GoCell::new(Some("main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("x".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("y".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) })))), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("Pointer".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(26)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Store".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = { let __reflect_target = Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(5))), y: Arc::new(GoCell::new(Some(6))), ..Default::default() }))); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("x".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("y".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(2)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) }; let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    println!("{}", go_format_plus(false, || format!("{}", { let __ptr_handle = { let __recv = p.clone(); let __recv_ptr: *mut GoAtomicPointer<point> = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut GoAtomicPointer<point> }; let __result = unsafe { &mut *__recv_ptr }.load(); __result }; let __ptr_value = __ptr_handle.borrow(); __ptr_value.as_ref().unwrap().__go_value_clone() })));

    let mut r#box: Arc<GoCell<Option<atomic_Value>>> = Arc::new(GoCell::new(Some(Default::default())));
    {
        let __recv = {
            let __recv = { let __reflect_target = r#box.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Value".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Store".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]))),
        );
        __result
    };
    println!("{}", go_format_plus(false, || format!("{}", { let __text = match (go_any_handle_copy(&{ let __recv = r#box.clone(); let __recv_ptr: *mut atomic_Value = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut atomic_Value }; let __result = unsafe { &mut *__recv_ptr }.load(); __result })).lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })));

    let mut pcs = Arc::new(GoCell::new(Some(vec![0usize; (1) as usize])));
    let mut frames = ({
        let val = Arc::new(GoCell::new(Some(Box::new(runtime::callers_frames(Arc::new(GoCell::new(Some({
            let __seq_holder = pcs.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (runtime::callers(1, pcs.clone())) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        })))).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<runtime_Frames>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface4 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone();
    let (mut frame, mut more) = { let __recv = (*frames.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.next(); __result };
    println!("{} {}", format!("{}", (*{ let __field = (*frame.lock().unwrap().as_ref().unwrap()).function.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone()), format!("{}", more));
    println!("{}", go_format_plus(false, || format!("{}", { let __seq = { let __seq_holder = {
        let __recv = {
            let __recv = { let __reflect_target = runtime::func_for_p_c({ let __selector_holder = (*frame.lock().unwrap().as_ref().unwrap()).p_c.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("runtime.Func".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("opaque".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("struct {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Name".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
            (),
        );
        __result
    }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() })));

    println!("{}", format!("{}", {
        let __recv = {
            let __recv = { let __reflect_target = Arc::new(GoCell::new(Some(atomic_Int32::default()))); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.Int32".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("_".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("v".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("atomic.noCopy".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int32".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(5)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                "Missing".to_string(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).is_valid();
        __result
    }));

    { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();
        let __go_previous_panic_hook = go_silence_panic_hook();
        let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        print!("{}\n", (*__go2rust_gosyntax0_1(go_recover().clone()).lock().unwrap().as_ref().unwrap()));
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut short = Arc::new(GoCell::new(Some(vec![0i64; (2) as usize])));
        let _ = { let __v = (*short.lock().unwrap().as_ref().unwrap()).clone(); __v };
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
    }) as Arc<dyn Fn() -> () + Send + Sync>))); let __f: Arc<dyn Fn() -> () + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() };
}

pub fn __go2rust_gosyntax0_1(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
        return Arc::new(GoCell::new(Some("<nil>".to_string())));
    }
    {
    let _ts_subject = v.clone();
    let _ts_guard = _ts_subject.lock().unwrap();
    let _ts_is_nil = _ts_guard.as_ref().map_or(true, |__v| (**__v).is::<GoNilAny>());
    let _ts_val: Option<&dyn Any> = _ts_guard.as_ref().map(|__v| {
        let mut __any = __v.as_ref() as &dyn Any;
        while let Some(__boxed) = __any.downcast_ref::<Box<dyn Any + Send + Sync>>() {
            __any = __boxed.as_ref() as &dyn Any;
        }
        __any
    });
    if _ts_val.and_then(|__v| __v.downcast_ref::<GoMutex>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<GoMutex>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_2(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<GoRWMutex>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<GoRWMutex>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_3(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<WaitGroup>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<WaitGroup>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_4(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<GoOnce>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<GoOnce>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_5(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<sync_Pool>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<sync_Pool>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_6(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<sync_Map>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<sync_Map>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_7(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<GoCond>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<GoCond>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_8(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Bool>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Bool>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_9(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Int32>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Int32>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_10(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Int64>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Int64>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_11(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Uint32>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Uint32>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_12(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Uint64>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Uint64>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_13(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Value>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<atomic_Value>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_14(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<i64>>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<i64>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_15(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_16(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<unique_Handle<String>>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<unique_Handle<String>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_17(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Cleanup>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Cleanup>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_18(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Frame>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Frame>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_19(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Frames>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Frames>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_20(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_MemStats>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_MemStats>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_21(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<runtime_MemStats>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<runtime_MemStats>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_22(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_PanicNilError>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_30(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Pinner>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Pinner>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_31(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_TypeAssertionError>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_32(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<locked>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<locked>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_33(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<locked>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<locked>()).unwrap().__go_value_clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_34(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<waiting>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<waiting>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_36(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<waiting>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<waiting>()).unwrap().__go_value_clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_37(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<counted>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<counted>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_39(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<counted>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<counted>()).unwrap().__go_value_clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_40(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<point>>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<GoAtomicPointer<point>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_41(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<unique_Handle<point>>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<unique_Handle<point>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_42(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<tree>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<tree>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_43(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<tree>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<tree>()).unwrap().__go_value_clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_44(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<String>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<String>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_45(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_46(Arc::new(GoCell::new({ let __func_value = (*x.lock().unwrap()).clone(); __func_value })));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_47(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<i64>()).is_some() {
        let x = Arc::new(GoCell::new(Some(_ts_val.and_then(|__v| __v.downcast_ref::<i64>()).unwrap().clone())));
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_35(Arc::new(GoCell::new(Some({ let __arg_holder = x.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))));;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<point>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<point>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_48(x.clone());;
    } else if _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Func>>>>()).is_some() {
        let x = _ts_val.and_then(|__v| __v.downcast_ref::<Arc<GoCell<Option<runtime_Func>>>>()).unwrap().clone();
        std::mem::drop(_ts_guard);
        return __go2rust_gosyntax0_50(x.clone());;
    }
    }
    Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __text = match v.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })))))
}

pub fn __go2rust_gosyntax0_2(v: GoMutex) -> Arc<GoCell<Option<String>>> {
    if { let __mutex = v.clone(); __mutex.is_nil } {
        return Arc::new(GoCell::new(Some("(*sync.Mutex)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_3(v: GoRWMutex) -> Arc<GoCell<Option<String>>> {
    if { let __mutex = v.clone(); __mutex.go_is_nil() } {
        return Arc::new(GoCell::new(Some("(*sync.RWMutex)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_4(v: WaitGroup) -> Arc<GoCell<Option<String>>> {
    if { let __mutex = v.clone(); __mutex.go_is_nil() } {
        return Arc::new(GoCell::new(Some("(*sync.WaitGroup)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_5(v: GoOnce) -> Arc<GoCell<Option<String>>> {
    if { let __mutex = v.clone(); __mutex.go_is_nil() } {
        return Arc::new(GoCell::new(Some("(*sync.Once)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_6(v: Arc<GoCell<Option<sync_Pool>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*sync.Pool)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_7(v: Arc<GoCell<Option<sync_Map>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*sync.Map)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_8(v: GoCond) -> Arc<GoCell<Option<String>>> {
    if { let __mutex = v.clone(); __mutex.go_is_nil() } {
        return Arc::new(GoCell::new(Some("(*sync.Cond)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_9(v: Arc<GoCell<Option<atomic_Bool>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Bool)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_10(v: Arc<GoCell<Option<atomic_Int32>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Int32)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_11(v: Arc<GoCell<Option<atomic_Int64>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Int64)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_12(v: Arc<GoCell<Option<atomic_Uint32>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Uint32)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_13(v: Arc<GoCell<Option<atomic_Uint64>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Uint64)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_14(v: Arc<GoCell<Option<atomic_Value>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Value)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_15(v: Arc<GoCell<Option<GoAtomicPointer<i64>>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Pointer[int])(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_16(v: Arc<GoCell<Option<GoAtomicPointer<GoOnce>>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Pointer[sync.Once])(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_17(v: Arc<GoCell<Option<unique_Handle<String>>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*unique.Handle[string])(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_18(v: Arc<GoCell<Option<runtime_Cleanup>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.Cleanup)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_19(v: Arc<GoCell<Option<runtime_Frame>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.Frame)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_20(v: Arc<GoCell<Option<runtime_Frames>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.Frames)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_21(v: Arc<GoCell<Option<runtime_MemStats>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.MemStats)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*__go2rust_gosyntax0_22(Arc::new(GoCell::new(Some({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_22(v: Arc<GoCell<Option<runtime_MemStats>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("runtime.MemStats{".to_string())));
    { let __rhs = (format!("{}{}", "Alloc:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).alloc.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", TotalAlloc:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).total_alloc.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", Sys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", Lookups:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).lookups.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", Mallocs:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).mallocs.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", Frees:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).frees.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", HeapAlloc:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).heap_alloc.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", HeapSys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).heap_sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", HeapIdle:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).heap_idle.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", HeapInuse:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).heap_inuse.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", HeapReleased:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).heap_released.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", HeapObjects:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).heap_objects.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", StackInuse:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).stack_inuse.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", StackSys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).stack_sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", MSpanInuse:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).m_span_inuse.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", MSpanSys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).m_span_sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", MCacheInuse:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).m_cache_inuse.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", MCacheSys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).m_cache_sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", BuckHashSys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).buck_hash_sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", GCSys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).g_c_sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", OtherSys:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).other_sys.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", NextGC:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).next_g_c.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", LastGC:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).last_g_c.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", PauseTotalNs:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).pause_total_ns.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", PauseNs:".to_string(), (*__go2rust_gosyntax0_24(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).pause_ns.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", PauseEnd:".to_string(), (*__go2rust_gosyntax0_24(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).pause_end.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", NumGC:".to_string(), (*__go2rust_gosyntax0_25(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).num_g_c.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", NumForcedGC:".to_string(), (*__go2rust_gosyntax0_25(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).num_forced_g_c.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", GCCPUFraction:".to_string(), (*__go2rust_gosyntax0_26(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).g_c_c_p_u_fraction.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", EnableGC:".to_string(), (*__go2rust_gosyntax0_27(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).enable_g_c.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", DebugGC:".to_string(), (*__go2rust_gosyntax0_27(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).debug_g_c.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", BySize:".to_string(), (*__go2rust_gosyntax0_28(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).by_size.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_23(v: Arc<GoCell<Option<u64>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("0x{}", format!("{:x}", (*Arc::new(GoCell::new(Some(({ let __v = (*v.lock().unwrap().as_ref().unwrap()); __v }) as u64))).lock().unwrap().as_ref().unwrap()))))))
}

pub fn __go2rust_gosyntax0_24(v: Arc<GoCell<Option<[u64; 256]>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("[256]uint64{".to_string())));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = 256; __tmp_x < __tmp_y } {
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __rhs = (", ".to_string()); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    }
        { let __rhs = ({ let __s = __go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = v.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }; __arg_value })))); let __value = (*__s.lock().unwrap().as_ref().unwrap()).clone(); __value }); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_25(v: Arc<GoCell<Option<u32>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("0x{}", format!("{:x}", (*Arc::new(GoCell::new(Some(({ let __v = (*v.lock().unwrap().as_ref().unwrap()); __v }) as u64))).lock().unwrap().as_ref().unwrap()))))))
}

pub fn __go2rust_gosyntax0_26(v: Arc<GoCell<Option<f64>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("{}", { let __text = go_float_string(((*Arc::new(GoCell::new(Some(({ let __v = (*v.lock().unwrap().as_ref().unwrap()); __v }) as f64))).lock().unwrap().as_ref().unwrap())) as f64, false); __text }))))
}

pub fn __go2rust_gosyntax0_27(v: Arc<GoCell<Option<bool>>>) -> Arc<GoCell<Option<String>>> {
    if { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v } {
        return Arc::new(GoCell::new(Some("true".to_string())));
    }
    Arc::new(GoCell::new(Some("false".to_string())))
}

pub fn __go2rust_gosyntax0_28(v: Arc<GoCell<Option<[AnonymousStruct1; 61]>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("[61]struct { Size uint32; Mallocs uint64; Frees uint64 }{".to_string())));
    let mut i = Arc::new(GoCell::new(Some(0i64)));
    while { let __tmp_x = ({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v } as i64); let __tmp_y = 61; __tmp_x < __tmp_y } {
        if { let __tmp_x = { let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __rhs = (", ".to_string()); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    }
        { let __rhs = ({ let __s = __go2rust_gosyntax0_29(Arc::new(GoCell::new(Some({ let __arg_value = { let __seq = { let __seq_holder = v.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.__go_value_clone(); __arg_value })))); let __value = (*__s.lock().unwrap().as_ref().unwrap()).clone(); __value }); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
        { let mut guard = i.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + 1); }
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_29(v: Arc<GoCell<Option<AnonymousStruct1>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("struct { Size uint32; Mallocs uint64; Frees uint64 }{".to_string())));
    { let __rhs = (format!("{}{}", "Size:".to_string(), (*__go2rust_gosyntax0_25(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).size.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", Mallocs:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).mallocs.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", Frees:".to_string(), (*__go2rust_gosyntax0_23(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).frees.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_30(v: Arc<GoCell<Option<runtime_PanicNilError>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.PanicNilError)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_31(v: Arc<GoCell<Option<runtime_Pinner>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.Pinner)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_32(v: Arc<GoCell<Option<runtime_TypeAssertionError>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.TypeAssertionError)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_33(v: Arc<GoCell<Option<locked>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*main.locked)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*__go2rust_gosyntax0_34(Arc::new(GoCell::new(Some({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_34(v: Arc<GoCell<Option<locked>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("main.locked{".to_string())));
    { let __rhs = (format!("{}{}", "Mutex:".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", (*{ let __field = (*v.lock().unwrap().as_ref().unwrap()).mutex.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())))))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", n:".to_string(), (*__go2rust_gosyntax0_35(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_35(v: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*v.lock().unwrap().as_ref().unwrap()); __v }) as i64))).lock().unwrap().as_ref().unwrap()))))))
}

pub fn __go2rust_gosyntax0_36(v: Arc<GoCell<Option<waiting>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*main.waiting)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*__go2rust_gosyntax0_37(Arc::new(GoCell::new(Some({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_37(v: Arc<GoCell<Option<waiting>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("main.waiting{".to_string())));
    { let __rhs = (format!("{}{}", "WaitGroup:".to_string(), (*__go2rust_gosyntax0_38({ let __field = (*v.lock().unwrap().as_ref().unwrap()).wait_group.clone(); __field }).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_38(v: WaitGroup) -> Arc<GoCell<Option<String>>> {
    if { let __mutex = v.clone(); __mutex.go_is_nil() } {
        return Arc::new(GoCell::new(Some("(*sync.WaitGroup)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", "(*sync.WaitGroup)(".to_string()));
        __s.push_str(&format!("{}", (*Arc::new(GoCell::new(Some(format!("{:p}", Arc::as_ptr(&v))))).lock().unwrap().as_ref().unwrap())));
        __s.push_str(&format!("{}", ")".to_string()));
        __s
    })));
}

pub fn __go2rust_gosyntax0_39(v: Arc<GoCell<Option<counted>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*main.counted)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*__go2rust_gosyntax0_40(Arc::new(GoCell::new(Some({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_40(v: Arc<GoCell<Option<counted>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("main.counted{".to_string())));
    { let __rhs = (format!("{}{}", "Int64:".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", (*{ let __field = (*v.lock().unwrap().as_ref().unwrap()).int64.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())))))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_41(v: Arc<GoCell<Option<GoAtomicPointer<point>>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*atomic.Pointer[main.point])(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_42(v: Arc<GoCell<Option<unique_Handle<point>>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*unique.Handle[main.point])(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_43(v: Arc<GoCell<Option<tree>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*main.tree)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*__go2rust_gosyntax0_44(Arc::new(GoCell::new(Some({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_44(v: Arc<GoCell<Option<tree>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("main.tree{".to_string())));
    { let __rhs = (format!("{}{}", "Pointer:".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", (*{ let __field = (*v.lock().unwrap().as_ref().unwrap()).pointer.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())))))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", Handle:".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", (*{ let __field = (*v.lock().unwrap().as_ref().unwrap()).handle.clone(); __field }.lock().unwrap().as_ref().unwrap()).clone())))))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_45(v: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || { let __go_format_args = [{ let __go_format_arg = Box::new({ let __v = Arc::new(GoCell::new(Some({ let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v }.to_string()))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "%q".to_string(); go_sprintf(&__go_format, &__go_format_args, false) })))))
}

pub fn __go2rust_gosyntax0_46(v: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(func())(nil)".to_string())));
    }
    Arc::new(GoCell::new(Some("(func())(0xc000010000)".to_string())))
}

pub fn __go2rust_gosyntax0_47(v: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some(format!("{}", format!("{}", (*Arc::new(GoCell::new(Some(({ let __v = (*v.lock().unwrap().as_ref().unwrap()); __v }) as i64))).lock().unwrap().as_ref().unwrap()))))))
}

pub fn __go2rust_gosyntax0_48(v: Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*main.point)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*__go2rust_gosyntax0_49(Arc::new(GoCell::new(Some({ let __v = (*v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })))).lock().unwrap().as_ref().unwrap())))));
}

pub fn __go2rust_gosyntax0_49(v: Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<String>>> {
    let mut s = Arc::new(GoCell::new(Some("main.point{".to_string())));
    { let __rhs = (format!("{}{}", "x:".to_string(), (*__go2rust_gosyntax0_35(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).x.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    { let __rhs = (format!("{}{}", ", y:".to_string(), (*__go2rust_gosyntax0_35(Arc::new(GoCell::new(Some({ let __selector_holder = (*v.lock().unwrap().as_ref().unwrap()).y.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned })))).lock().unwrap().as_ref().unwrap()))).to_string(); (*s.lock().unwrap().as_mut().unwrap()).push_str(&__rhs); };
    return Arc::new(GoCell::new(Some(format!("{}{}", { let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }, "}".to_string()))));
}

pub fn __go2rust_gosyntax0_50(v: Arc<GoCell<Option<runtime_Func>>>) -> Arc<GoCell<Option<String>>> {
    if { let __nil_result = (*v.lock().unwrap()).is_none(); __nil_result } {
        return Arc::new(GoCell::new(Some("(*runtime.Func)(nil)".to_string())));
    }
    return Arc::new(GoCell::new(Some(format!("{}{}", "&".to_string(), (*Arc::new(GoCell::new(Some(format!("{}", go_format_plus(false, || format!("{}", { let __v = (*v.lock().unwrap().as_ref().unwrap()).clone(); __v })))))).lock().unwrap().as_ref().unwrap())))));
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub size: Arc<GoCell<Option<u32>>>,
    pub mallocs: Arc<GoCell<Option<u64>>>,
    pub frees: Arc<GoCell<Option<u64>>>,
}
impl PartialEq for AnonymousStruct1 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.size.lock().unwrap().as_ref().cloned() }; let __right = { other.size.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.mallocs.lock().unwrap().as_ref().cloned() }; let __right = { other.mallocs.lock().unwrap().as_ref().cloned() }; __left == __right }
                && { let __left = { self.frees.lock().unwrap().as_ref().cloned() }; let __right = { other.frees.lock().unwrap().as_ref().cloned() }; __left == __right }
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
            let __left = { self.size.lock().unwrap().as_ref().cloned() };
            let __right = { other.size.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.mallocs.lock().unwrap().as_ref().cloned() };
            let __right = { other.mallocs.lock().unwrap().as_ref().cloned() };
            match __left.cmp(&__right) {
                std::cmp::Ordering::Equal => {}
                __ord => return __ord,
            }
        }
        {
            let __left = { self.frees.lock().unwrap().as_ref().cloned() };
            let __right = { other.frees.lock().unwrap().as_ref().cloned() };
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
        let __go_clone_0_0 = { let __guard = self.size.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.mallocs.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.frees.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            size: __go_clone_0_0,
            mallocs: __go_clone_1_0,
            frees: __go_clone_2_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            size: __go_default_0_0,
            mallocs: __go_default_1_0,
            frees: __go_default_2_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_plus = f.alternate() || go_format_plus_active();
        let __go_fmt_0 = if __go_plus { format!("{:#}", (*self.size.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.size.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_1 = if __go_plus { format!("{:#}", (*self.mallocs.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.mallocs.lock().unwrap().as_ref().unwrap())) };
        let __go_fmt_2 = if __go_plus { format!("{:#}", (*self.frees.lock().unwrap().as_ref().unwrap())) } else { format!("{}", (*self.frees.lock().unwrap().as_ref().unwrap())) };
        if __go_plus {
            return write!(f, "{{Size:{} Mallocs:{} Frees:{}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2);
        }
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
    }
}
