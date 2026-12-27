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

pub mod debug {
    use super::*;
    pub fn set_g_c_percent<T0>(_arg0: T0) -> i64 {
        panic!("set_g_c_percent bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn set_panic_on_fault<T0>(_arg0: T0) -> bool {
        panic!("set_panic_on_fault bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone)]
pub struct pair {
    pub a: Arc<GoCell<Option<i64>>>,
    pub b: Arc<GoCell<Option<i64>>>,
}

impl pair {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.a.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.b.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            a: __go_clone_0_0,
            b: __go_clone_0_1,
        }
    }
}


impl Default for pair {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_0_1 = Arc::new(GoCell::new(Some(0)));
        Self {
            a: __go_default_0_0,
            b: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for pair {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.a.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.b.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct nested {
    pub inner: Arc<GoCell<Option<AnonymousStruct1>>>,
    pub next: Arc<GoCell<Option<pair>>>,
}

impl nested {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.inner.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_1_0 = self.next.clone();
        Self {
            inner: __go_clone_0_0,
            next: __go_clone_1_0,
        }
    }
}


impl Default for nested {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(AnonymousStruct1::default())));
        let __go_default_1_0 = Arc::new(GoCell::new(None));
        Self {
            inner: __go_default_0_0,
            next: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for nested {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.inner.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", { let __guard = self.next.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone, Default)]
pub struct embedded {
    pub pair: Arc<GoCell<Option<pair>>>,
}

impl embedded {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.pair.clone();
        Self {
            pair: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for embedded {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.pair.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone)]
pub struct large {
    pub first: Arc<GoCell<Option<i64>>>,
    pub list: Arc<GoCell<Option<[i64; 1048576]>>>,
    pub nothing: Arc<GoCell<Option<AnonymousStruct2>>>,
    pub last: Arc<GoCell<Option<i64>>>,
}

impl large {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.first.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.list.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.nothing.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        let __go_clone_3_0 = { let __guard = self.last.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            first: __go_clone_0_0,
            list: __go_clone_1_0,
            nothing: __go_clone_2_0,
            last: __go_clone_3_0,
        }
    }
}


impl Default for large {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 1048576, _>(|_| 0))));
        let __go_default_2_0 = Arc::new(GoCell::new(Some(AnonymousStruct2::default())));
        let __go_default_3_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            first: __go_default_0_0,
            list: __go_default_1_0,
            nothing: __go_default_2_0,
            last: __go_default_3_0,
        }
    }
}

impl std::fmt::Display for large {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.first.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", format_slice(&self.list));
        let __go_fmt_2 = format!("{}", (*self.nothing.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_3 = format!("{}", (*self.last.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3)
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn addr(&self) -> usize;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct AnonymousStruct1 {
    pub list: Arc<GoCell<Option<[pair; 3]>>>,
}
impl AnonymousStruct1 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.list.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.each_ref().map(|__go_elem| __go_elem.__go_value_clone())))) };
        Self {
            list: __go_clone_0_0,
        }
    }
}


impl Default for AnonymousStruct1 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 3, _>(|_| pair::default()))));
        Self {
            list: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for AnonymousStruct1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.list));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct2 {
}
impl AnonymousStruct2 {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}


impl std::fmt::Display for AnonymousStruct2 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
    }
}


pub(crate) static whole_1: std::sync::LazyLock<std::sync::Arc<GoCell<Option<Arc<GoCell<Option<pair>>>>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));

pub(crate) static good: std::sync::LazyLock<std::sync::Arc<GoCell<Option<nested>>>> = std::sync::LazyLock::new(|| std::sync::Arc::new(GoCell::new(None)));


fn __go_init_globals() {
    *whole_1.lock().unwrap() = Some(Arc::new(GoCell::new(None)));
    *good.lock().unwrap() = Some(Default::default());
    *whole_1.lock().unwrap() = Some(Arc::new(GoCell::new(Some(pair { a: Arc::new(GoCell::new(Some(1))), b: Arc::new(GoCell::new(Some(2))), ..Default::default() }))));
    *good.lock().unwrap() = Some(nested {
        next: Arc::new(GoCell::new(Some(pair { a: Arc::new(GoCell::new(Some(0))), b: Arc::new(GoCell::new(Some(0))) }))).clone(),
        ..Default::default()
    });
}


impl embedded {
}

pub fn index(i: Arc<GoCell<Option<i64>>>) -> Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>> {
    let i_closure_clone = i.clone(); Arc::new(GoCell::new(Some(Arc::new(move || -> i64 {
        println!("{} {}", format!("{}", "index".to_string()), format!("{}", { let __v = (*i_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        return { let __v = (*i_closure_clone.lock().unwrap().as_ref().unwrap()).clone(); __v };
    }) as Arc<dyn Fn() -> i64 + Send + Sync>)))
}

pub fn at(address: Arc<GoCell<Option<usize>>>) -> Arc<GoCell<Option<usize>>> {
    Arc::new(GoCell::new(Some({ let __v = (*Arc::new(GoCell::new({ let __ptr = Arc::new(GoCell::new(Some(Arc::as_ptr(&address.clone()) as usize))).clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<usize>(unimplemented!("unsafe.Pointer conversion to usize")) } })).lock().unwrap().as_ref().unwrap()).clone(); __v })))
}

pub fn value(p: Arc<GoCell<Option<i64>>>) {
    let _ = { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn in_parentheses(p: Arc<GoCell<Option<i64>>>) {
    let _ = ({ let __v = (*(p).lock().unwrap().as_ref().unwrap()).clone(); __v });
}

pub fn structure(p: Arc<GoCell<Option<pair>>>) {
    let _ = { let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v };
}

pub fn field(p: Arc<GoCell<Option<pair>>>) {
    let _ = &(*p.lock().unwrap().as_ref().unwrap()).b;
}

pub fn field_of_value(p: Arc<GoCell<Option<pair>>>) {
    let _ = (*((*p.lock().unwrap().as_mut().unwrap())).b.lock().unwrap().as_ref().unwrap());
}

pub fn element(p: Arc<GoCell<Option<[i64; 4]>>>, i: Arc<GoCell<Option<i64>>>) {
    let _ = { let __seq = { let __seq_holder = p.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
}

pub fn element_of_value(p: Arc<GoCell<Option<[i64; 4]>>>, i: Arc<GoCell<Option<i64>>>) {
    let _ = { let __seq = ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }); __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
}

pub fn deep(p: Arc<GoCell<Option<nested>>>, i: Arc<GoCell<Option<i64>>>) {
    let _ = (*{ let __seq = { let __seq_holder = (*(*p.lock().unwrap().as_ref().unwrap()).inner.lock().unwrap().as_ref().unwrap()).list.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() }.b.lock().unwrap().as_ref().unwrap());
}

pub fn behind_a_field(p: Arc<GoCell<Option<nested>>>) {
    let _ = &(*{ let __base = (*p.lock().unwrap().as_ref().unwrap()).next.clone(); __base }.lock().unwrap().as_ref().unwrap()).a;
}

pub fn behind_an_embedded_pointer(e: Arc<GoCell<Option<embedded>>>) {
    let _ = &(*(*e.lock().unwrap().as_mut().unwrap()).pair.lock().unwrap().as_mut().unwrap()).b;
}

pub fn behind_two_structs(p: Arc<GoCell<Option<embedded>>>) {
    let _ = &(*(*p.lock().unwrap().as_mut().unwrap()).pair.lock().unwrap().as_mut().unwrap()).b;
}

pub fn declared(p: Arc<GoCell<Option<i64>>>) {
    let _ = Arc::new(GoCell::new(Some({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v })));
}

pub fn declared_with_another(p: Arc<GoCell<Option<pair>>>) -> i64 {
    let mut a = Arc::new(GoCell::new(Some(1i64)));let _ = Arc::new(GoCell::new(Some((*{ let __field = (*p.lock().unwrap().as_ref().unwrap()).b.clone(); __field }.lock().unwrap().as_ref().unwrap()))));
    return { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn defined_with_another(p: Arc<GoCell<Option<pair>>>) -> i64 {
    let (mut a, _) = (Arc::new(GoCell::new(Some(1i64))), { let __tuple_value = Arc::new(GoCell::new(Some({ let __selector_holder = (*p.lock().unwrap().as_ref().unwrap()).b.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))); __tuple_value });
    return { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn assigned_with_another(p: Arc<GoCell<Option<pair>>>) -> i64 {
    let mut a: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    {
        let __tmp_0 = 1;
        let __tmp_1 = &(*p.lock().unwrap().as_ref().unwrap()).b;
        *a.lock().unwrap() = Some(__tmp_0);
    };
    return { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn of_any_type__array2_string(p: Arc<GoCell<Option<[String; 2]>>>) {
    let _ = { let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn far_field(p: Arc<GoCell<Option<large>>>) {
    let _ = &(*p.lock().unwrap().as_ref().unwrap()).last;
}

pub fn far_element(p: Arc<GoCell<Option<large>>>, i: Arc<GoCell<Option<i64>>>) {
    let _ = { let __seq = { let __seq_holder = (*p.lock().unwrap().as_ref().unwrap()).list.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() };
}

pub fn of_no_size(p: Arc<GoCell<Option<large>>>) {
    let _ = &(*p.lock().unwrap().as_ref().unwrap()).nothing;
}

pub fn behind_a_pointer(p: Arc<GoCell<Option<Arc<GoCell<Option<i64>>>>>>) {
    let _ = { let __v = (*(*p.lock().unwrap().as_mut().unwrap()).lock().unwrap().as_ref().unwrap()).clone(); __v };
}

pub fn in_two_arrays(p: Arc<GoCell<Option<[[i64; 4]; 4]>>>, i: Arc<GoCell<Option<i64>>>, j: Arc<GoCell<Option<i64>>>) {
    let _ = ({ let __seq = { let __seq_holder = p.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __v = (*i.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone() })[({ let __v = (*j.lock().unwrap().as_ref().unwrap()).clone(); __v }) as usize].clone();
}

pub fn called(p: Arc<GoCell<Option<[i64; 4]>>>, i: Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>) {
    let _ = { let __seq = { let __seq_holder = p.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = i.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }) as usize].clone() };
}

pub fn both_called(p: Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>, i: Arc<GoCell<Option<Arc<dyn Fn() -> i64 + Send + Sync>>>>, a: Arc<GoCell<Option<[i64; 4]>>>) {
    let a_closure_clone = a.clone(); let p_closure_clone = p.clone(); let _ = { let __seq = { let __seq_holder = { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || -> Arc<GoCell<Option<[i64; 4]>>> {
        {
            let __f: Arc<dyn Fn() -> i64 + Send + Sync> = p_closure_clone.lock().unwrap().as_ref().unwrap().clone();
            (__f)(

            )
        };
        a_closure_clone.clone()
    }) as Arc<dyn Fn() -> Arc<GoCell<Option<[i64; 4]>>> + Send + Sync>))); let __f: Arc<dyn Fn() -> Arc<GoCell<Option<[i64; 4]>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({
        let __f: Arc<dyn Fn() -> i64 + Send + Sync> = i.lock().unwrap().as_ref().unwrap().clone();
        (__f)(

        )
    }) as usize].clone() };
}

pub fn changed_by_a_call(p: Arc<GoCell<Option<[i64; 4]>>>) {
    let mut __cell_p_1 = Arc::new(GoCell::new(Some(AnonymousStruct3 { v: p.clone() })));
    let __cell_p_1_closure_clone = __cell_p_1.clone(); let _ = { let __seq = { let __seq_holder = (*__cell_p_1_closure_clone.lock().unwrap().as_ref().unwrap()).v.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __f_holder = Arc::new(GoCell::new(Some({ let __cell_p_1_closure_clone_closure_clone = __cell_p_1_closure_clone.clone(); Arc::new(move || -> i64 {
        { let new_val = Arc::new(GoCell::new(None)); (*__cell_p_1_closure_clone_closure_clone.lock().unwrap().as_mut().unwrap()).v = new_val; };
        1
    }) as Arc<dyn Fn() -> i64 + Send + Sync> }))); let __f: Arc<dyn Fn() -> i64 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)() }) as usize].clone() };
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut err = go_recover();
        {
        let (mut at, mut ok) = ({
        let val = err.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface1 + Send + Sync>>)), false)
        }
    });;
        if ok {
            { let __go_print_arg_1 = { let __recv = (*at.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.addr(); __result }; let __go_print_value = print!("{}: {} at {}\n", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }), format!("{}", format!("{:#x}", __go_print_arg_1))); __go_print_value };;
            return;;
        }
    }
        print!("{}: {}\n", format!("{}", { let __v = (*name_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text }));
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

pub fn grow_stack(frames: Arc<GoCell<Option<i64>>>) -> i64 {
    let mut frame: Arc<GoCell<Option<[i64; 16]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 16, _>(|_| 0))));
    if { let __tmp_x = { let __v = (*frames.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0; __tmp_x > __tmp_y } {
        { let __idx = ({ let __tmp_x = { let __v = (*frames.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 16; __tmp_x % __tmp_y }) as usize; let __rhs = grow_stack(Arc::new(GoCell::new(Some({ let __tmp_x = { let __v = (*frames.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x - __tmp_y })))); (*frame.lock().unwrap().as_mut().unwrap())[__idx] = __rhs; };
    }
    return {
        let __tmp_x = { let __seq = { let __seq_holder = frame.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = ({ let __tmp_x = { let __v = (*frames.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1; __tmp_x + __tmp_y }); let __tmp_y = 16; __tmp_x % __tmp_y }) as usize].clone() };
        let __tmp_y = 1;
        __tmp_x + __tmp_y
    };
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    debug::set_g_c_percent(-1);
    grow_stack(Arc::new(GoCell::new(Some(1000))));
    debug::set_panic_on_fault(true);
    { let __range_values = vec![
    { let __v = Arc::new(GoCell::new(Some((*Arc::new(GoCell::new(Some(Arc::as_ptr(&good.clone()) as usize))).lock().unwrap().as_ref().unwrap()) as usize))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    0 as usize,
    8 as usize,
    0x5000 as usize,
]; for address in __range_values.iter().copied() {
        let mut p = at(Arc::new(GoCell::new(Some(address.clone()))));
        if { let __tmp_x = ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&good.clone()) as usize))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x != __tmp_y } {
        print!("{}\n", format!("{:#x}", address as u32));
    }
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("value".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        value(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<i64>(unimplemented!("unsafe.Pointer conversion to i64")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("in parentheses".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        in_parentheses(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<i64>(unimplemented!("unsafe.Pointer conversion to i64")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("struct".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        structure(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("field".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        field(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("field of a value".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        field_of_value(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("element".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        element(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } })),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        r#try(
            Arc::new(GoCell::new(Some("element out of range".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        element(
            Arc::new(GoCell::new(Some([0, 0, 0, 0]))),
            Arc::new(GoCell::new(Some(4)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("element of a value".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        element_of_value(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } })),
            Arc::new(GoCell::new(Some(1)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("deep".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        deep(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<nested>(unimplemented!("unsafe.Pointer conversion to nested")) } })),
            Arc::new(GoCell::new(Some(2)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        if { let __tmp_x = ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&good.clone()) as usize))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y } {
        r#try(
            Arc::new(GoCell::new(Some("behind a field".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        behind_a_field(good.clone());
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
    } else {
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("behind a field".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        behind_a_field(Arc::new(GoCell::new(Some({ let __arg_value = nested {
            next: Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })).clone(),
            ..Default::default()
        }; __arg_value }))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
    }
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("behind an embedded pointer".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        behind_an_embedded_pointer(Arc::new(GoCell::new(Some({ let __arg_value = embedded {
            pair: Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })).clone(),
            ..Default::default()
        }; __arg_value }))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("behind two structs".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        behind_two_structs({
            let __owner = Arc::new(GoCell::new(Some(embedded {
                pair: Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })).clone(),
                ..Default::default()
            })));
            let __embedded = { let __owner_guard = __owner.lock().unwrap(); __owner_guard.as_ref().unwrap().pair.clone() };
            let __embedded_key = { let __embedded_guard = __embedded.lock().unwrap(); __embedded_guard.as_ref().map(|__v| __v as *const _ as usize).unwrap_or(0) };
            go_register_embedded_owner(__embedded_key, __owner.clone());
            __owner
        });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("behind two structs, the first bad".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        behind_two_structs(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<embedded>(unimplemented!("unsafe.Pointer conversion to embedded")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("both called".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        both_called(
            index(Arc::new(GoCell::new(Some(7)))),
            index(Arc::new(GoCell::new(Some(2)))),
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } }))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("both called and out of range".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        both_called(
            index(Arc::new(GoCell::new(Some(7)))),
            index(Arc::new(GoCell::new(Some(4)))),
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } }))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("changed by a call".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        changed_by_a_call(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("declared".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        declared(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<i64>(unimplemented!("unsafe.Pointer conversion to i64")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("declared with another".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        declared_with_another(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("defined with another".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        defined_with_another(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("assigned with another".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        assigned_with_another(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<pair>(unimplemented!("unsafe.Pointer conversion to pair")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("of any type".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        of_any_type__array2_string(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[String; 2]>(unimplemented!("unsafe.Pointer conversion to [String; 2]")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("far field".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        far_field(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<large>(unimplemented!("unsafe.Pointer conversion to large")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("far element".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        far_element(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<large>(unimplemented!("unsafe.Pointer conversion to large")) } })),
            Arc::new(GoCell::new(Some(524288)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("far element out of range".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        far_element(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<large>(unimplemented!("unsafe.Pointer conversion to large")) } })),
            Arc::new(GoCell::new(Some(1048576)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("field of no size".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        of_no_size(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<large>(unimplemented!("unsafe.Pointer conversion to large")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("in two arrays".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        in_two_arrays(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[[i64; 4]; 4]>(unimplemented!("unsafe.Pointer conversion to [[i64; 4]; 4]")) } })),
            Arc::new(GoCell::new(Some(1))),
            Arc::new(GoCell::new(Some(2)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("in two arrays, out of range".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        in_two_arrays(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[[i64; 4]; 4]>(unimplemented!("unsafe.Pointer conversion to [[i64; 4]; 4]")) } })),
            Arc::new(GoCell::new(Some(4))),
            Arc::new(GoCell::new(Some(5)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("out of range".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        element(
            Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } })),
            Arc::new(GoCell::new(Some(4)))
        );
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("called".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __call_arg1 = index(Arc::new(GoCell::new(Some(2)))); called(
    Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } })),
    __call_arg1
) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("called and out of range".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        { let __call_arg1 = index(Arc::new(GoCell::new(Some(4)))); called(
    Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<[i64; 4]>(unimplemented!("unsafe.Pointer conversion to [i64; 4]")) } })),
    __call_arg1
) };
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        if { let __tmp_x = ({ let __v = (*p.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*Arc::new(GoCell::new(Some(Arc::as_ptr(&good.clone()) as usize))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x != __tmp_y } {
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("behind a pointer".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        behind_a_pointer(Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<Arc<GoCell<Option<i64>>>>(unimplemented!("unsafe.Pointer conversion to Arc<GoCell<Option<i64>>>")) } })));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
        let p_closure_clone = p.clone(); r#try(
            Arc::new(GoCell::new(Some("behind two pointers".to_string()))),
            Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut q = Arc::new(GoCell::new({ let __ptr = p_closure_clone.clone(); let __ptr_guard = __ptr.lock().unwrap(); if __ptr_guard.as_ref().map(|__v| *__v == 0).unwrap_or(true) { None } else { Some::<i64>(unimplemented!("unsafe.Pointer conversion to i64")) } }));
        behind_a_pointer(Arc::new(GoCell::new(Some(q.clone()))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
        );
    }
    } }
    let mut nothing = Arc::new(GoCell::new(Some(AnonymousStruct2 {  })));
    let mut __cell_nothing_2 = Arc::new(GoCell::new(Some(AnonymousStruct4 { v: nothing.clone() })));
    let __cell_nothing_2_closure_clone = __cell_nothing_2.clone(); r#try(Arc::new(GoCell::new(Some("of no size".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = { let __v = (*(*__cell_nothing_2_closure_clone.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    { let new_val = Arc::new(GoCell::new(None)); (*__cell_nothing_2.lock().unwrap().as_mut().unwrap()).v = new_val; };
    let __cell_nothing_2_closure_clone = __cell_nothing_2.clone(); r#try(Arc::new(GoCell::new(Some("of no size and nil".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = { let __v = (*(*__cell_nothing_2_closure_clone.lock().unwrap().as_ref().unwrap()).v.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v };
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct3 {
    pub v: Arc<GoCell<Option<[i64; 4]>>>,
}
impl AnonymousStruct3 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.v.clone();
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl std::fmt::Display for AnonymousStruct3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.v));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct4 {
    pub v: Arc<GoCell<Option<AnonymousStruct2>>>,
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
