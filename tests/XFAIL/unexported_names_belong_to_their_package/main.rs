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
    } else if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
        go_format_any_pointer(nested, Arc::as_ptr(v) as *const (), || v.try_lock().map(|__guard| __guard.is_none()).unwrap_or(false), || match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{}", __pointee), None => "<nil>".to_string() })
    } else if let Some(v) = value.downcast_ref::<GetsPtr>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<GoNilAny>() {
        "<nil>".to_string()
    } else if let Some(v) = value.downcast_ref::<Plain>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<Quiet>() {
        format!("{}", v)
    } else if let Some(v) = value.downcast_ref::<hiddenErr>() {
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GetsPtr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Plain>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Quiet>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<hiddenErr>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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

pub trait GoComparable {
    fn go_eq(&self, other: &Self) -> bool;
    fn go_hash(&self, seed: usize) -> usize;
}

fn go_hash_value<T: std::hash::Hash>(value: &T, seed: usize) -> usize {
    let mut __hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&seed, &mut __hasher);
    std::hash::Hash::hash(value, &mut __hasher);
    std::hash::Hasher::finish(&__hasher) as usize
}

macro_rules! impl_go_comparable_hash {
    ($($t:ty),* $(,)?) => {
        $(impl GoComparable for $t {
            fn go_eq(&self, other: &Self) -> bool { self == other }
            fn go_hash(&self, seed: usize) -> usize { go_hash_value(self, seed) }
        })*
    };
}

impl_go_comparable_hash!(bool, char, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, String, &'static str);

impl GoComparable for f32 {
    fn go_eq(&self, other: &Self) -> bool { self == other }
    fn go_hash(&self, seed: usize) -> usize { go_hash_value(&self.to_bits(), seed) }
}

impl GoComparable for f64 {
    fn go_eq(&self, other: &Self) -> bool { self == other }
    fn go_hash(&self, seed: usize) -> usize { go_hash_value(&self.to_bits(), seed) }
}

fn go_any_comparable_eq(left: &(dyn Any + Send + Sync), right: &(dyn Any + Send + Sync)) -> bool {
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

fn go_any_comparable_hash(value: &(dyn Any + Send + Sync), seed: usize) -> usize {
    if let Some(v) = value.downcast_ref::<i32>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<i64>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<i8>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<i16>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<u32>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<u64>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<u8>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<u16>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<usize>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<isize>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<f64>() { return go_hash_value(&(value.type_id(), v.to_bits()), seed); }
    if let Some(v) = value.downcast_ref::<f32>() { return go_hash_value(&(value.type_id(), v.to_bits()), seed); }
    if let Some(v) = value.downcast_ref::<String>() { return go_hash_value(&(value.type_id(), v), seed); }
    if let Some(v) = value.downcast_ref::<&str>() { return go_hash_value(&(value.type_id(), v), seed); }
    if let Some(v) = value.downcast_ref::<bool>() { return go_hash_value(&(value.type_id(), *v), seed); }
    if let Some(v) = value.downcast_ref::<char>() { return go_hash_value(&(value.type_id(), *v), seed); }
    panic!("interface hash with uncomparable dynamic type")
}

impl GoComparable for Box<dyn Any + Send + Sync> {
    fn go_eq(&self, other: &Self) -> bool { go_any_comparable_eq(self.as_ref(), other.as_ref()) }
    fn go_hash(&self, seed: usize) -> usize { go_any_comparable_hash(self.as_ref(), seed) }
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
    if val.is::<Arc<GoCell<Option<GetsPtr>>>>() { return "*main.GetsPtr" }
    if val.is::<GetsPtr>() { return "main.GetsPtr" }
    if val.is::<GoNilAny>() { return "<nil>" }
    if val.is::<Plain>() { return "main.Plain" }
    if val.is::<Quiet>() { return "main.Quiet" }
    if val.is::<hiddenErr>() { return "main.hiddenErr" }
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

// An error that wraps others: fmt.Errorf with %w, or errors.Join. many is
// true when it wraps more than one, and then errors.Unwrap does not see it.
#[derive(Debug)]
struct GoWrapError {
    msg: String,
    wrapped: Vec<Arc<dyn StdError + Send + Sync>>,
    many: bool,
}

impl std::fmt::Display for GoWrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

impl StdError for GoWrapError {}

fn go_error_wrap(msg: String, wrapped: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Arc<dyn StdError + Send + Sync> {
    let many = wrapped.len() > 1;
    Arc::new(GoWrapError { msg, wrapped: wrapped.into_iter().flatten().collect(), many }) as Arc<dyn StdError + Send + Sync>
}

fn go_errors_join(errs: Vec<Option<Arc<dyn StdError + Send + Sync>>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let errs: Vec<Arc<dyn StdError + Send + Sync>> = errs.into_iter().flatten().collect();
    if errs.is_empty() {
        return None;
    }
    let msg = errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n");
    Some(Arc::new(GoWrapError { msg, wrapped: errs, many: true }) as Arc<dyn StdError + Send + Sync>)
}

// err and every error it wraps, depth first, in the order errors.Is and
// errors.As visit them.
fn go_error_chain(err: Option<Arc<dyn StdError + Send + Sync>>) -> Vec<Arc<dyn StdError + Send + Sync>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = err.into_iter().collect();
    while let Some(e) = stack.pop() {
        if let Some(w) = e.downcast_ref::<GoWrapError>() {
            stack.extend(w.wrapped.iter().rev().cloned());
        }
        out.push(e);
    }
    out
}

fn go_errors_unwrap(err: Option<Arc<dyn StdError + Send + Sync>>) -> Option<Arc<dyn StdError + Send + Sync>> {
    let err = err?;
    if let Some(w) = err.downcast_ref::<GoWrapError>() {
        return if w.many { None } else { w.wrapped.first().cloned() };
    }
    let e = err;
    let mut stack: Vec<Arc<dyn StdError + Send + Sync>> = Vec::new();
    stack.pop()
}

// Two errors are the same error when they point to the same value, as ==
// on two errors is written.
fn go_errors_is(err: Option<Arc<dyn StdError + Send + Sync>>, target: Option<Arc<dyn StdError + Send + Sync>>) -> bool {
    match (err, target) {
        (None, None) => true,
        (Some(err), Some(target)) => go_error_chain(Some(err)).iter().any(|e| std::ptr::addr_eq(&**e, &*target) || go_error_value_eq(e, &target)),
        _ => false,
    }
}

// Two errors of a comparable error type whose value is the error, type
// Code int, are equal when their values are, as == compares them in Go.
fn go_error_value_eq(e: &Arc<dyn StdError + Send + Sync>, target: &Arc<dyn StdError + Send + Sync>) -> bool {
    if let (Some(__a), Some(__b)) = (e.downcast_ref::<hiddenErr>(), target.downcast_ref::<hiddenErr>()) { return __a == __b; }
    false
}

// Whether value has a String or an Error method. fmt prints such a value as
// the one text the method returns.
fn go_format_is_text(__value: &(dyn Any + Send + Sync)) -> bool {
    false
        || __value.is::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>()
        || __value.is::<hiddenErr>()
}

// The basic value a newtype such as "type Level int" holds, boxed.
fn go_format_named_basic_value(__value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    None
}

// value as %+v prints it, when it is a struct.
fn go_format_fields_value(__value: &(dyn Any + Send + Sync)) -> Option<String> {
    if let Some(v) = __value.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
        return Some(match { let __pointee = (*v.lock().unwrap()).clone(); __pointee } { Some(__pointee) => format!("&{:#}", __pointee), None => "<nil>".to_string() });
    }
    if let Some(__v) = __value.downcast_ref::<GetsPtr>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Plain>() {
        return Some(format!("{:#}", __v));
    }
    if let Some(__v) = __value.downcast_ref::<Quiet>() {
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



#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ast_CommentMap;

impl std::fmt::Display for ast_CommentMap {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<ast_CommentMap>")
    }
}


impl ast_CommentMap {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Clone)]
pub struct ast_Expr {
    pub __go_id: usize,
    pub __go_pos: i32,
    pub __go_value: Arc<dyn std::any::Any + Send + Sync>,
}

impl ast_Expr {
    pub fn __go_from<T: 'static + Send + Sync>(value: T) -> Self {
        Self { __go_id: __go_next_external_interface_id(), __go_pos: 0, __go_value: Arc::new(value) }
    }
    pub fn __go_from_with_pos<T: 'static + Send + Sync>(value: T, pos: i32) -> Self {
        Self { __go_id: __go_next_external_interface_id(), __go_pos: pos, __go_value: Arc::new(value) }
    }
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.__go_value.as_ref().downcast_ref::<T>()
    }
    pub fn end(&self) -> Arc<GoCell<Option<token_Pos>>> {
        panic!("ast_Expr.end bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn pos(&self) -> Arc<GoCell<Option<token_Pos>>> {
        Arc::new(GoCell::new(Some(token_Pos(self.__go_pos))))
    }
}

impl Default for ast_Expr {
    fn default() -> Self {
        Self { __go_id: 0, __go_pos: 0, __go_value: Arc::new(()) }
    }
}

impl std::fmt::Debug for ast_Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<ast_Expr>")
    }
}

impl std::fmt::Display for ast_Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<ast_Expr>")
    }
}

impl PartialEq for ast_Expr {
    fn eq(&self, other: &Self) -> bool {
        self.__go_id == other.__go_id
    }
}

impl Eq for ast_Expr {}

impl PartialOrd for ast_Expr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for ast_Expr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.__go_id.cmp(&other.__go_id)
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ast_Ident;

impl std::fmt::Display for ast_Ident {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<ast_Ident>")
    }
}


impl ast_Ident {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ast_ObjKind(pub i64);

impl PartialEq<i64> for ast_ObjKind {
    fn eq(&self, other: &i64) -> bool {
        self.0 == *other
    }
}

impl PartialEq<ast_ObjKind> for i64 {
    fn eq(&self, other: &ast_ObjKind) -> bool {
        *self == other.0
    }
}

impl std::ops::BitAnd for ast_ObjKind {
    type Output = ast_ObjKind;
    fn bitand(self, other: Self) -> ast_ObjKind {
        ast_ObjKind(self.0 & other.0)
    }
}

impl std::ops::BitOr for ast_ObjKind {
    type Output = ast_ObjKind;
    fn bitor(self, other: Self) -> ast_ObjKind {
        ast_ObjKind(self.0 | other.0)
    }
}

impl std::fmt::Display for ast_ObjKind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<ast_ObjKind>")
    }
}


impl ast_ObjKind {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ast_Scope;

impl std::fmt::Display for ast_Scope {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<ast_Scope>")
    }
}


impl ast_Scope {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Clone)]
pub struct fmt_Stringer {
    pub __go_id: usize,
    pub __go_value: Arc<dyn std::any::Any + Send + Sync>,
    /// The text of the value's String method.
    pub __go_text: Option<Arc<dyn Fn() -> String + Send + Sync>>,
    /// Boxes the value for an interface{}, as its own type.
    pub __go_box: Option<Arc<dyn Fn() -> Box<dyn std::any::Any + Send + Sync> + Send + Sync>>,
}

impl fmt_Stringer {
    pub fn __go_from<T: 'static + Send + Sync>(value: T) -> Self {
        Self { __go_id: __go_next_external_interface_id(), __go_value: Arc::new(value), __go_text: None, __go_box: None }
    }
    /// A value whose type has a String method, which its Display impl calls.
    pub fn __go_from_display<T: std::fmt::Display + Send + Sync + 'static + Clone>(value: T) -> Self {
        let shared = Arc::new(value);
        let text = shared.clone();
        let boxed = shared.clone();
        let __into_any: Arc<dyn Fn() -> Box<dyn std::any::Any + Send + Sync> + Send + Sync> = Arc::new(move || Box::new((*boxed).clone()) as Box<dyn std::any::Any + Send + Sync>);
        Self { __go_id: __go_next_external_interface_id(), __go_value: shared, __go_text: Some(Arc::new(move || text.to_string())), __go_box: Some(__into_any) }
    }
    /// A pointer whose element type has a String method. The text comes
    /// from a copy of the pointee taken with the cell's lock released, since
    /// String can read it again through another pointer. A nil one prints
    /// <nil>, as fmt prints a nil pointer whose String panics.
    pub fn __go_from_display_cell<T: std::fmt::Display + Send + Sync + 'static + Clone>(cell: Arc<GoCell<Option<T>>>) -> Self {
        let text = cell.clone();
        let boxed = cell.clone();
        let __into_any: Arc<dyn Fn() -> Box<dyn std::any::Any + Send + Sync> + Send + Sync> = Arc::new(move || Box::new(boxed.clone()) as Box<dyn std::any::Any + Send + Sync>);
        Self { __go_id: __go_next_external_interface_id(), __go_value: Arc::new(cell), __go_text: Some(Arc::new(move || { let __pointee = (*text.lock().unwrap()).clone(); __pointee.as_ref().map(|__v| __v.to_string()).unwrap_or_else(|| "<nil>".to_string()) })), __go_box: Some(__into_any) }
    }
    /// A pointer whose element type's String has a pointer receiver, so
    /// that the element's Display prints its value: the text is text of a
    /// copy of the pointee (#467).
    /// A nil one prints <nil>, as fmt prints a nil pointer whose String
    /// panics.
    pub fn __go_from_text_cell<T: 'static + Send + Sync + Clone>(cell: Arc<GoCell<Option<T>>>, text: fn(&T) -> String) -> Self {
        let __text_cell = cell.clone();
        let boxed = cell.clone();
        let __into_any: Arc<dyn Fn() -> Box<dyn std::any::Any + Send + Sync> + Send + Sync> = Arc::new(move || Box::new(boxed.clone()) as Box<dyn std::any::Any + Send + Sync>);
        Self { __go_id: __go_next_external_interface_id(), __go_value: Arc::new(cell), __go_text: Some(Arc::new(move || { let __pointee = (*__text_cell.lock().unwrap()).clone(); __pointee.as_ref().map(|__v| text(__v)).unwrap_or_else(|| "<nil>".to_string()) })), __go_box: Some(__into_any) }
    }
    /// The value as an interface{} holds it: the value of its own type, so
    /// an assertion to that type finds it.
    pub fn __go_into_any(&self) -> Box<dyn std::any::Any + Send + Sync> {
        match &self.__go_box {
            Some(boxed) => boxed(),
            None => Box::new(self.clone()) as Box<dyn std::any::Any + Send + Sync>,
        }
    }
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.__go_value.as_ref().downcast_ref::<T>()
    }
    fn __go_string(&self) -> String {
        match &self.__go_text {
            Some(text) => text(),
            None => panic!("fmt.Stringer value of a type with no String method"),
        }
    }
    pub fn string(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some::<String>(self.__go_string())))
    }
}

impl Default for fmt_Stringer {
    fn default() -> Self {
        Self { __go_id: 0, __go_value: Arc::new(()), __go_text: None, __go_box: None }
    }
}

impl std::fmt::Debug for fmt_Stringer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<fmt_Stringer>")
    }
}

impl std::fmt::Display for fmt_Stringer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.__go_text {
            Some(text) => write!(f, "{}", text()),
            None => write!(f, "<fmt_Stringer>"),
        }
    }
}

impl PartialEq for fmt_Stringer {
    fn eq(&self, other: &Self) -> bool {
        self.__go_id == other.__go_id
    }
}

impl Eq for fmt_Stringer {}

impl PartialOrd for fmt_Stringer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for fmt_Stringer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.__go_id.cmp(&other.__go_id)
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct reflect_ChanDir(pub i64);

impl PartialEq<i64> for reflect_ChanDir {
    fn eq(&self, other: &i64) -> bool {
        self.0 == *other
    }
}

impl PartialEq<reflect_ChanDir> for i64 {
    fn eq(&self, other: &reflect_ChanDir) -> bool {
        *self == other.0
    }
}

impl std::ops::BitAnd for reflect_ChanDir {
    type Output = reflect_ChanDir;
    fn bitand(self, other: Self) -> reflect_ChanDir {
        reflect_ChanDir(self.0 & other.0)
    }
}

impl std::ops::BitOr for reflect_ChanDir {
    type Output = reflect_ChanDir;
    fn bitor(self, other: Self) -> reflect_ChanDir {
        reflect_ChanDir(self.0 | other.0)
    }
}

impl std::fmt::Display for reflect_ChanDir {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_ChanDir>")
    }
}


impl reflect_ChanDir {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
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
    pub pkg_path: Arc<GoCell<Option<String>>>,
    pub r#type: Arc<GoCell<Option<reflect_Type>>>,
}

impl Default for reflect_Method {
    fn default() -> Self {
        Self {
            name: Arc::new(GoCell::new(Some(String::new()))),
            pkg_path: Arc::new(GoCell::new(Some(String::new()))),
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
    pub fn is_exported(&self) -> bool {
        panic!("reflect_Method.is_exported bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct reflect_StructField;

impl std::fmt::Display for reflect_StructField {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<reflect_StructField>")
    }
}


impl reflect_StructField {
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
    pub fn interface(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        panic!("reflect_Value.interface bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn method<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.method bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn num_method(&self) -> i64 {
        panic!("reflect_Value.num_method bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn r#type(&self) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("reflect_Value.r#type bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn set<T0>(&self, _arg0: T0) {
        panic!("reflect_Value.set bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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
pub struct testing_BenchmarkResult;

impl std::fmt::Display for testing_BenchmarkResult {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<testing_BenchmarkResult>")
    }
}


impl testing_BenchmarkResult {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


#[derive(Clone)]
pub struct testing_TB {
    pub __go_id: usize,
    pub __go_value: Arc<dyn std::any::Any + Send + Sync>,
}

impl testing_TB {
    pub fn __go_from<T: 'static + Send + Sync>(value: T) -> Self {
        Self { __go_id: __go_next_external_interface_id(), __go_value: Arc::new(value) }
    }
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.__go_value.as_ref().downcast_ref::<T>()
    }
}

impl Default for testing_TB {
    fn default() -> Self {
        Self { __go_id: 0, __go_value: Arc::new(()) }
    }
}

impl std::fmt::Debug for testing_TB {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<testing_TB>")
    }
}

impl std::fmt::Display for testing_TB {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<testing_TB>")
    }
}

impl PartialEq for testing_TB {
    fn eq(&self, other: &Self) -> bool {
        self.__go_id == other.__go_id
    }
}

impl Eq for testing_TB {}

impl PartialOrd for testing_TB {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Ord for testing_TB {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.__go_id.cmp(&other.__go_id)
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct token_Pos(pub i64);

impl PartialEq<i64> for token_Pos {
    fn eq(&self, other: &i64) -> bool {
        self.0 == *other
    }
}

impl PartialEq<token_Pos> for i64 {
    fn eq(&self, other: &token_Pos) -> bool {
        *self == other.0
    }
}

impl std::ops::BitAnd for token_Pos {
    type Output = token_Pos;
    fn bitand(self, other: Self) -> token_Pos {
        token_Pos(self.0 & other.0)
    }
}

impl std::ops::BitOr for token_Pos {
    type Output = token_Pos;
    fn bitor(self, other: Self) -> token_Pos {
        token_Pos(self.0 | other.0)
    }
}

impl std::fmt::Display for token_Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<token_Pos>")
    }
}


impl token_Pos {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
}


pub mod reflect {
    use super::*;
    pub const POINTER: reflect_Kind = reflect_Kind(22);

    pub fn new<T0>(_arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("new bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn struct_of<T0>(_arg0: T0) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("struct_of bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn type_for<T>() -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("type_for bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone)]
pub struct hid {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl hid {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for hid {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for hid {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for hid {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}
impl GoComparable for hid {
    fn go_eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
    fn go_hash(&self, seed: usize) -> usize {
        let mut __hasher = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(&seed, &mut __hasher);
        std::hash::Hash::hash(&(self as *const Self as usize), &mut __hasher);
        std::hash::Hasher::finish(&__hasher) as usize
    }
}


pub trait getter: std::fmt::Display + Any {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn getter + Send + Sync> {
    fn clone(&self) -> Self {
        getter::__go_clone_box_getter(self.as_ref())
    }
}

#[derive(Clone)]
pub struct getterAsAnonymousInterface1(pub Box<dyn getter + Send + Sync>);

impl std::fmt::Display for getterAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for getterAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn getter + Send + Sync>>()) {
            return (*self.0).__go_eq_getter(__other.as_ref());
        }
        if AnonymousInterface1::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

pub trait both: std::fmt::Display + Any {
    fn __go_clone_box_both(&self) -> Box<dyn both + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_both(&self, other: &(dyn both + Send + Sync)) -> bool;
    fn get(&self) -> i64;
    fn seen(&self) -> i64;
}

impl Clone for Box<dyn both + Send + Sync> {
    fn clone(&self) -> Self {
        both::__go_clone_box_both(self.as_ref())
    }
}

#[derive(Clone)]
pub struct bothAsAnonymousInterface1(pub Box<dyn both + Send + Sync>);

impl std::fmt::Display for bothAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for bothAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn both + Send + Sync>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if AnonymousInterface1::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone)]
pub struct bothAsgetter(pub Box<dyn both + Send + Sync>);

impl std::fmt::Display for bothAsgetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl getter for bothAsgetter {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn both + Send + Sync>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if getter::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to getter from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_getter(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

pub trait mixed: std::fmt::Display + Any {
    fn __go_clone_box_mixed(&self) -> Box<dyn mixed + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_mixed(&self, other: &(dyn mixed + Send + Sync)) -> bool;
    fn end(&self) -> Arc<GoCell<Option<token_Pos>>>;
    fn pos(&self) -> Arc<GoCell<Option<token_Pos>>>;
    fn expr_node(&self);
    fn get(&self) -> i64;
}

impl Clone for Box<dyn mixed + Send + Sync> {
    fn clone(&self) -> Self {
        mixed::__go_clone_box_mixed(self.as_ref())
    }
}

#[derive(Clone)]
pub struct mixedAsAnonymousInterface1(pub Box<dyn mixed + Send + Sync>);

impl std::fmt::Display for mixedAsAnonymousInterface1 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface1 for mixedAsAnonymousInterface1 {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn mixed + Send + Sync>>()) {
            return (*self.0).__go_eq_mixed(__other.as_ref());
        }
        if AnonymousInterface1::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface1 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface1(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone)]
pub struct mixedAsgetter(pub Box<dyn mixed + Send + Sync>);

impl std::fmt::Display for mixedAsgetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl getter for mixedAsgetter {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn mixed + Send + Sync>>()) {
            return (*self.0).__go_eq_mixed(__other.as_ref());
        }
        if getter::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to getter from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_getter(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Clone, Default)]
pub struct wrapped {
    pub expr: Arc<GoCell<Option<ast_Expr>>>,
}

impl wrapped {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.expr.clone();
        Self {
            expr: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for wrapped {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.expr.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for wrapped {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.expr.lock().unwrap().as_ref().cloned() }; let __right = { other.expr.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct embeds {
    pub hid: Arc<GoCell<Option<hid>>>,
}

impl embeds {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.hid.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            hid: __go_clone_0_0,
        }
    }
}


impl Default for embeds {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(hid::default())));
        Self {
            hid: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for embeds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.hid.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for embeds {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.hid.lock().unwrap().as_ref().cloned() }; let __right = { other.hid.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone, Default)]
pub struct hiddenErr {
}

impl hiddenErr {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for hiddenErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for hiddenErr {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}


#[derive(Debug, Clone)]
pub struct Plain {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl Plain {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for Plain {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Plain {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Plain {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct GetsPtr {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl GetsPtr {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for GetsPtr {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for GetsPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for GetsPtr {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub trait Getter: std::fmt::Display + Any {
    fn __go_clone_box_getter(&self) -> Box<dyn Getter + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_getter(&self, other: &(dyn Getter + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn Getter + Send + Sync> {
    fn clone(&self) -> Self {
        Getter::__go_clone_box_getter(self.as_ref())
    }
}

#[derive(Clone)]
pub struct GetterAsAnonymousInterface5(pub Box<dyn Getter + Send + Sync>);

impl std::fmt::Display for GetterAsAnonymousInterface5 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl AnonymousInterface5 for GetterAsAnonymousInterface5 {
    fn __go_clone_box_anonymous_interface5(&self) -> Box<dyn AnonymousInterface5 + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn AnonymousInterface5 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Getter + Send + Sync>>()) {
            return (*self.0).__go_eq_getter(__other.as_ref());
        }
        if AnonymousInterface5::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to AnonymousInterface5 from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_anonymous_interface5(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

#[derive(Debug, Clone)]
pub struct Quiet {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl Quiet {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for Quiet {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for Quiet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for Quiet {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone, Default)]
pub struct otherErr {
}

impl otherErr {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for otherErr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", (*self.error().lock().unwrap().as_ref().unwrap()))
    }
}
impl PartialEq for otherErr {
    fn eq(&self, other: &Self) -> bool {
        true
    }
}


pub trait AnonymousInterface1: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn AnonymousInterface1 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface1::__go_clone_box_anonymous_interface1(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AnonymousInterface1Asgetter(pub Box<dyn AnonymousInterface1 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface1Asgetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl getter for AnonymousInterface1Asgetter {
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface1 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface1(__other.as_ref());
        }
        if getter::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to getter from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_getter(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

pub trait AnonymousInterface2: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool;
    fn set(&self, __arg0: Arc<GoCell<Option<i64>>>);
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
    fn expr_node(&self);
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
    fn code(&self) -> i64;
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
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool;
    fn get(&self) -> i64;
}

impl Clone for Box<dyn AnonymousInterface5 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface5::__go_clone_box_anonymous_interface5(self.as_ref())
    }
}

#[derive(Clone)]
pub struct AnonymousInterface5AsGetter(pub Box<dyn AnonymousInterface5 + Send + Sync>);

impl std::fmt::Display for AnonymousInterface5AsGetter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Getter for AnonymousInterface5AsGetter {
    fn __go_clone_box_getter(&self) -> Box<dyn Getter + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn Getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_getter(&self, other: &(dyn Getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn AnonymousInterface5 + Send + Sync>>()) {
            return (*self.0).__go_eq_anonymous_interface5(__other.as_ref());
        }
        if Getter::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Getter from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_getter(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn get(&self) -> i64 {
        (*self.0).get()
    }
}

pub trait AnonymousInterface6: std::fmt::Display + Any {
    fn __go_clone_box_anonymous_interface6(&self) -> Box<dyn AnonymousInterface6 + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_anonymous_interface6(&self, other: &(dyn AnonymousInterface6 + Send + Sync)) -> bool;
    fn val(&self) -> i64;
}

impl Clone for Box<dyn AnonymousInterface6 + Send + Sync> {
    fn clone(&self) -> Self {
        AnonymousInterface6::__go_clone_box_anonymous_interface6(self.as_ref())
    }
}

impl hid {
    pub fn get(&self) -> i64 {
        1
    }

    pub fn set(&self, __arg0: Arc<GoCell<Option<i64>>>) {
    }

    pub fn seen(&self) -> i64 {
        2
    }
}

impl AnonymousInterface1 for hid {
    fn get(&self) -> i64 {
        hid::get(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hid>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct hidPtr(pub Arc<GoCell<Option<hid>>>);

impl std::fmt::Display for hidPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for hidPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const hid = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const hid };
        let __recv = unsafe { &*__recv_ptr };
        hid::get(__recv)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<hidPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for hid {
    fn set(&self, __arg0: Arc<GoCell<Option<i64>>>) {
        hid::set(self, __arg0)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hid>() {
            self == __other
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for hidPtr {
    fn set(&self, __arg0: Arc<GoCell<Option<i64>>>) {
        __go_nil_recv_hid_set(self.0.clone(), __arg0)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hidPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl both for hid {
    fn seen(&self) -> i64 {
        hid::seen(self)
    }
    fn get(&self) -> i64 {
        hid::get(self)
    }
    fn __go_clone_box_both(&self) -> Box<dyn both + Send + Sync> {
        Box::new(self.clone()) as Box<dyn both + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_both(&self, other: &(dyn both + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hid>() {
            self == __other
        } else {
            false
        }
    }
}

impl both for hidPtr {
    fn seen(&self) -> i64 {
        let __recv_ptr: *const hid = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const hid };
        let __recv = unsafe { &*__recv_ptr };
        hid::seen(__recv)
    }
    fn get(&self) -> i64 {
        let __recv_ptr: *const hid = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const hid };
        let __recv = unsafe { &*__recv_ptr };
        hid::get(__recv)
    }
    fn __go_clone_box_both(&self) -> Box<dyn both + Send + Sync> {
        Box::new(self.clone()) as Box<dyn both + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_both(&self, other: &(dyn both + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hidPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl getter for hid {
    fn get(&self) -> i64 {
        hid::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hid>() {
            self == __other
        } else {
            false
        }
    }
}

impl getter for hidPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const hid = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const hid };
        let __recv = unsafe { &*__recv_ptr };
        hid::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hidPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl hiddenErr {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("hidden".to_string())))
    }

    pub fn code(&self) -> i64 {
        7
    }
}

impl StdError for hiddenErr {}


impl AnonymousInterface4 for hiddenErr {
    fn code(&self) -> i64 {
        hiddenErr::code(self)
    }
    fn __go_clone_box_anonymous_interface4(&self) -> Box<dyn AnonymousInterface4 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface4 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface4(&self, other: &(dyn AnonymousInterface4 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hiddenErr>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct hiddenErrPtr(pub Arc<GoCell<Option<hiddenErr>>>);

impl std::fmt::Display for hiddenErrPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface4 for hiddenErrPtr {
    fn code(&self) -> i64 {
        let __recv_ptr: *const hiddenErr = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const hiddenErr };
        let __recv = unsafe { &*__recv_ptr };
        hiddenErr::code(__recv)
    }
    fn __go_clone_box_anonymous_interface4(&self) -> Box<dyn AnonymousInterface4 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface4 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => format!("{}", __v), None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface4(&self, other: &(dyn AnonymousInterface4 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<hiddenErrPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Plain {
    pub fn get(&self) -> i64 {
        return (*self.v.lock().unwrap().as_ref().unwrap());
    }
}

impl AnonymousInterface5 for Plain {
    fn get(&self) -> i64 {
        Plain::get(self)
    }
    fn __go_clone_box_anonymous_interface5(&self) -> Box<dyn AnonymousInterface5 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Plain>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct PlainPtr(pub Arc<GoCell<Option<Plain>>>);

impl std::fmt::Display for PlainPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface5 for PlainPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const Plain = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Plain };
        let __recv = unsafe { &*__recv_ptr };
        Plain::get(__recv)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<PlainPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Getter for Plain {
    fn get(&self) -> i64 {
        Plain::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn Getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn Getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Plain>() {
            self == __other
        } else {
            false
        }
    }
}

impl Getter for PlainPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const Plain = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Plain };
        let __recv = unsafe { &*__recv_ptr };
        Plain::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn Getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn Getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<PlainPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl GetsPtr {
    pub fn get(&self) -> i64 {
        return { let __tmp_x = (*self.v.lock().unwrap().as_ref().unwrap()); let __tmp_y = 100; __tmp_x + __tmp_y };
    }

    pub fn val(&self) -> i64 {
        return { let __tmp_x = (*self.v.lock().unwrap().as_ref().unwrap()); let __tmp_y = 200; __tmp_x + __tmp_y };
    }
}

impl AnonymousInterface5 for GetsPtr {
    fn get(&self) -> i64 {
        GetsPtr::get(self)
    }
    fn __go_clone_box_anonymous_interface5(&self) -> Box<dyn AnonymousInterface5 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface5(&self, other: &(dyn AnonymousInterface5 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<GetsPtr>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct GetsPtrPtr(pub Arc<GoCell<Option<GetsPtr>>>);

impl std::fmt::Display for GetsPtrPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface5 for GetsPtrPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const GetsPtr = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const GetsPtr };
        let __recv = unsafe { &*__recv_ptr };
        GetsPtr::get(__recv)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<GetsPtrPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface6 for GetsPtr {
    fn val(&self) -> i64 {
        GetsPtr::val(self)
    }
    fn __go_clone_box_anonymous_interface6(&self) -> Box<dyn AnonymousInterface6 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface6(&self, other: &(dyn AnonymousInterface6 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<GetsPtr>() {
            self == __other
        } else {
            false
        }
    }
}

impl AnonymousInterface6 for GetsPtrPtr {
    fn val(&self) -> i64 {
        let __recv_ptr: *const GetsPtr = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const GetsPtr };
        let __recv = unsafe { &*__recv_ptr };
        GetsPtr::val(__recv)
    }
    fn __go_clone_box_anonymous_interface6(&self) -> Box<dyn AnonymousInterface6 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface6(&self, other: &(dyn AnonymousInterface6 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<GetsPtrPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Getter for GetsPtr {
    fn get(&self) -> i64 {
        GetsPtr::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn Getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn Getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<GetsPtr>() {
            self == __other
        } else {
            false
        }
    }
}

impl Getter for GetsPtrPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const GetsPtr = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const GetsPtr };
        let __recv = unsafe { &*__recv_ptr };
        GetsPtr::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn Getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn Getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn Getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<GetsPtrPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Quiet {
    pub fn get(&self) -> i64 {
        return (*self.v.lock().unwrap().as_ref().unwrap());
    }
}

impl AnonymousInterface1 for Quiet {
    fn get(&self) -> i64 {
        Quiet::get(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Quiet>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct QuietPtr(pub Arc<GoCell<Option<Quiet>>>);

impl std::fmt::Display for QuietPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for QuietPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const Quiet = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Quiet };
        let __recv = unsafe { &*__recv_ptr };
        Quiet::get(__recv)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<QuietPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl getter for Quiet {
    fn get(&self) -> i64 {
        Quiet::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<Quiet>() {
            self == __other
        } else {
            false
        }
    }
}

impl getter for QuietPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const Quiet = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const Quiet };
        let __recv = unsafe { &*__recv_ptr };
        Quiet::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<QuietPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl otherErr {
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some("other".to_string())))
    }
}

impl StdError for otherErr {}


impl embeds {
    pub fn seen(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.hid.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.seen()
    }

    pub fn get(&self) -> i64 {
        // Forward to embedded type's method
        let embedded = self.hid.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.get()
    }

    pub fn set(&self, __arg0: Arc<GoCell<Option<i64>>>) {
        // Forward to embedded type's method
        let embedded = self.hid.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.set(__arg0)
    }
}

impl AnonymousInterface1 for embeds {
    fn get(&self) -> i64 {
        embeds::get(self)
    }
    fn __go_clone_box_anonymous_interface1(&self) -> Box<dyn AnonymousInterface1 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface1(&self, other: &(dyn AnonymousInterface1 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embeds>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct embedsPtr(pub Arc<GoCell<Option<embeds>>>);

impl std::fmt::Display for embedsPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.lock().unwrap();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl AnonymousInterface1 for embedsPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const embeds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embeds };
        let __recv = unsafe { &*__recv_ptr };
        embeds::get(__recv)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for embeds {
    fn set(&self, __arg0: Arc<GoCell<Option<i64>>>) {
        embeds::set(self, __arg0)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embeds>() {
            self == __other
        } else {
            false
        }
    }
}

impl AnonymousInterface2 for embedsPtr {
    fn set(&self, __arg0: Arc<GoCell<Option<i64>>>) {
        let __recv_ptr: *const embeds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embeds };
        let __recv = unsafe { &*__recv_ptr };
        embeds::set(__recv, __arg0)
    }
    fn __go_clone_box_anonymous_interface2(&self) -> Box<dyn AnonymousInterface2 + Send + Sync> {
        Box::new(self.clone()) as Box<dyn AnonymousInterface2 + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_anonymous_interface2(&self, other: &(dyn AnonymousInterface2 + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl both for embeds {
    fn seen(&self) -> i64 {
        embeds::seen(self)
    }
    fn get(&self) -> i64 {
        embeds::get(self)
    }
    fn __go_clone_box_both(&self) -> Box<dyn both + Send + Sync> {
        Box::new(self.clone()) as Box<dyn both + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_both(&self, other: &(dyn both + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embeds>() {
            self == __other
        } else {
            false
        }
    }
}

impl both for embedsPtr {
    fn seen(&self) -> i64 {
        let __recv_ptr: *const embeds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embeds };
        let __recv = unsafe { &*__recv_ptr };
        embeds::seen(__recv)
    }
    fn get(&self) -> i64 {
        let __recv_ptr: *const embeds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embeds };
        let __recv = unsafe { &*__recv_ptr };
        embeds::get(__recv)
    }
    fn __go_clone_box_both(&self) -> Box<dyn both + Send + Sync> {
        Box::new(self.clone()) as Box<dyn both + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_both(&self, other: &(dyn both + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl getter for embeds {
    fn get(&self) -> i64 {
        embeds::get(self)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embeds>() {
            self == __other
        } else {
            false
        }
    }
}

impl getter for embedsPtr {
    fn get(&self) -> i64 {
        let __recv_ptr: *const embeds = { let __recv_guard = self.0.lock().unwrap(); __recv_guard.as_ref().unwrap() as *const embeds };
        let __recv = unsafe { &*__recv_ptr };
        embeds::get(__recv)
    }
    fn __go_clone_box_getter(&self) -> Box<dyn getter + Send + Sync> {
        Box::new(self.clone()) as Box<dyn getter + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.lock().unwrap()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_getter(&self, other: &(dyn getter + Send + Sync)) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<embedsPtr>() {
            Arc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl wrapped {
    pub fn end(&self) -> Arc<GoCell<Option<token_Pos>>> {
        let embedded = self.expr.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.end()
    }

    pub fn pos(&self) -> Arc<GoCell<Option<token_Pos>>> {
        let embedded = self.expr.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.pos()
    }
}

pub fn impl__iface(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn AnonymousInterface1 + Send + Sync>>())));
}

pub fn impl__getter(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn getter + Send + Sync>>())));
}

pub fn impl__both(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn both + Send + Sync>>())));
}

pub fn impl__mixed(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn mixed + Send + Sync>>())));
}

pub fn impl__iface_2(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn AnonymousInterface2 + Send + Sync>>())));
}

pub fn impl__ast__expr(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<ast_Expr>())));
}

pub fn impl__iface_3(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<Box<dyn AnonymousInterface3 + Send + Sync>>())));
}

pub fn impl__testing__t_b(name: Arc<GoCell<Option<String>>>, t: Arc<GoCell<Option<reflect_Type>>>) {
    print!("{}{}{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", (*t.lock().unwrap().as_ref().unwrap()).implements(reflect::type_for::<testing_TB>())));
}

pub fn r#try(name: Arc<GoCell<Option<String>>>, f: Arc<GoCell<Option<Arc<dyn Fn() -> () + Send + Sync>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        print!("{}{}", format!("{}", { let __v = (*name.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", ":".to_string()));
        __defer_stack.push(Box::new(move || {
        { let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move || {
        {
        let mut r = go_recover();;
        if !{ let __nil_result = (*r.lock().unwrap()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result } {
            print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", format!("{}", " panic: ".to_string())); let __print_is_string_0 = true; __print_text.push_str(&__print_part_0); let __print_part_1 = format!("{}", format!("{}", { let __text = match r.lock().unwrap().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() }; __text })); let __print_is_string_1 = { let __print_holder = r.clone(); let __print_guard = __print_holder.lock().unwrap(); __print_guard.as_ref().map_or(false, |__value| __value.is::<String>()) }; if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); __print_text });;
        }
    }
        println!();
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

pub fn methods(t: Arc<GoCell<Option<reflect_Type>>>) {
    for i in 0..(({ let __range_len = (*t.lock().unwrap().as_ref().unwrap()).num_method(); __range_len }) as i64) {
        let mut m = (*t.lock().unwrap().as_ref().unwrap()).method(Arc::new(GoCell::new(Some(i))));
        print!("{}", { let __go_format_args = [{ let __go_format_arg = Box::new({ let __selector_holder = (*m.lock().unwrap().as_ref().unwrap()).name.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __selector_holder = (*m.lock().unwrap().as_ref().unwrap()).pkg_path.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg: Box<dyn Any + Send + Sync> = if { let __nil_target = (*m.lock().unwrap().as_ref().unwrap()).r#type.clone(); let __nil_result = (*__nil_target.lock().unwrap()).is_none(); __nil_result } { Box::new(GoFormatNil) } else { Box::new({ let __selector_holder = (*m.lock().unwrap().as_ref().unwrap()).r#type.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync> }; __go_format_arg }, { let __go_format_arg = Box::new((*m.lock().unwrap().as_ref().unwrap()).is_exported()) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = " %s/%q/%v/%v".to_string(); go_sprintf(&__go_format, &__go_format_args, false) });
    }
}

pub fn struct_of(v: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>, more: Arc<GoCell<Option<Vec<reflect_StructField>>>>) -> Arc<GoCell<Option<reflect_Value>>> {
    let mut more = Arc::new(GoCell::new((*more.lock().unwrap()).clone()));
    let mut t = Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("interface {}".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(20)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) })));
    let mut name = (*t.lock().unwrap().as_ref().unwrap()).name();
    if {
        let __tmp_x = (*(*t.lock().unwrap().as_ref().unwrap()).kind().lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = reflect::POINTER;
        __tmp_x == __tmp_y
    } {
        { let new_val = {
            let __recv = (*t.lock().unwrap().as_ref().unwrap()).elem();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).name();
            __result
        }; let __moved_val = { let mut __guard = new_val.lock().unwrap(); __guard.take() }; *name.lock().unwrap() = __moved_val; };
    }
    let mut f = reflect_StructField { name: Arc::new(GoCell::new(Some({ let __arg_holder = name.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), r#type: t.clone(), anonymous: Arc::new(GoCell::new(Some(true))), ..Default::default() };
    let mut r = {
        let __recv = reflect::new(reflect::struct_of({ let __append_target = Arc::new(GoCell::new(Some(vec![f]))).clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.lock().unwrap(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<reflect_StructField> = (*__append_target.lock().unwrap()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.lock().unwrap()).is_none(); Arc::new(GoCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) }));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
        __result
    };
    {
        let __recv = (*r.lock().unwrap().as_ref().unwrap()).field(0);
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
            Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))),
        );
        __result
    };
    return { let __owned = r.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) };
}

pub fn from_to__error__ptr_other_err(x: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<otherErr>>> {
    ({
        let val = Arc::new(GoCell::new(Some(Box::new((*x.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<otherErr>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.otherErr")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.otherErr")
        }
    })
}

pub fn from_to__error__fmt__stringer(x: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) -> Arc<GoCell<Option<fmt_Stringer>>> {
    Arc::new(GoCell::new(Some(({
        let val = Arc::new(GoCell::new(Some(Box::new((*x.lock().unwrap().as_ref().unwrap()).clone()) as Box<dyn Any + Send + Sync>))).clone();
        let __stringer: Result<fmt_Stringer, String> = {
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { Ok(typed_val.clone()) } else { Err(format!("interface conversion: {} is not fmt.Stringer: missing method String", __go_type_name(&**any_val))) }
        } else {
            Err("interface conversion: interface is nil, not fmt.Stringer".to_string())
        }
        };
        match __stringer { Ok(__s) => __s, Err(__message) => panic!("{}", __message) }
    }))))
}

pub fn assert_to__fmt__stringer(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<fmt_Stringer>>> {
    Arc::new(GoCell::new(Some(({
        let val = x.clone();
        let __stringer: Result<fmt_Stringer, String> = {
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { Ok(typed_val.clone()) } else { Err(format!("interface conversion: {} is not fmt.Stringer: missing method String", __go_type_name(&**any_val))) }
        } else {
            Err("interface conversion: interface is nil, not fmt.Stringer".to_string())
        }
        };
        match __stringer { Ok(__s) => __s, Err(__message) => panic!("{}", __message) }
    }))))
}

pub fn assert_to__error(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            { if let Some(__err_handle) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { (*__err_handle.lock().unwrap()).clone().expect("type assertion failed") } else if let Some(typed_val) = any_val.downcast_ref::<hiddenErr>() { Arc::new(typed_val.clone()) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<otherErr>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<reflect_ValueError>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<hiddenErr>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else { panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "error") } }
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "error")
        }
    }))))
}

pub fn assert_to__any(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<any>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "interface {}")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "interface {}")
        }
    }).clone()
}

pub fn assert_to__int(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> i64 {
    ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<i64>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "int")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "int")
        }
    })
}

pub fn assert_to__getter(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn getter + Send + Sync>>>> {
    ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Quiet>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<embeds>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<hid>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<QuietPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<embedsPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<hidPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Quiet>>>>() {
                Arc::new(GoCell::new(Some(Box::new(QuietPtr(typed_val.clone())) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<embeds>>>>() {
                Arc::new(GoCell::new(Some(Box::new(embedsPtr(typed_val.clone())) as Box<dyn getter + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<hid>>>>() {
                Arc::new(GoCell::new(Some(Box::new(hidPtr(typed_val.clone())) as Box<dyn getter + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone()
}

pub fn assert_to__iface(x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>> {
    ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Quiet>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<embeds>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<hid>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<QuietPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<embedsPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<hidPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Quiet>>>>() {
                Arc::new(GoCell::new(Some(Box::new(QuietPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<embeds>>>>() {
                Arc::new(GoCell::new(Some(Box::new(embedsPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<hid>>>>() {
                Arc::new(GoCell::new(Some(Box::new(hidPtr(typed_val.clone())) as Box<dyn AnonymousInterface1 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone()
}

fn main() {
    go_install_panic_exit();
    { let __range_values = Vec::<reflect_Type>::from([
    { let __v = reflect::type_for::<hid>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<hid>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<embeds>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::</* unknown struct */>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::</* unknown struct */>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<Box<dyn getter + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<Box<dyn both + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<Box<dyn mixed + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<wrapped>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<ast_Ident>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<testing_TB>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
]); for t in __range_values.iter() {
        print!("{}{}", format!("{}", t), format!("{}", ":".to_string()));
        impl__iface(Arc::new(GoCell::new(Some("literal".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        impl__getter(Arc::new(GoCell::new(Some("getter".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        impl__both(Arc::new(GoCell::new(Some("both".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        impl__mixed(Arc::new(GoCell::new(Some("mixed".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        impl__iface_2(Arc::new(GoCell::new(Some("set".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        impl__ast__expr(Arc::new(GoCell::new(Some("Expr".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        impl__iface_3(Arc::new(GoCell::new(Some("exprNode".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        impl__testing__t_b(Arc::new(GoCell::new(Some("TB".to_string()))), Arc::new(GoCell::new(Some((*t).clone()))));
        println!();
    } }
    { let __range_values = Vec::<reflect_Type>::from([
    { let __v = reflect::type_for::<Box<dyn getter + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<Box<dyn AnonymousInterface1 + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<Box<dyn both + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<Box<dyn mixed + Send + Sync>>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<ast_Expr>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<hid>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
    { let __v = reflect::type_for::<hid>(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned },
]); for t in __range_values.iter() {
        print!("{}", { let __go_format_args = [{ let __go_format_arg: Box<dyn Any + Send + Sync> = if false { Box::new(GoFormatNil) } else { Box::new(t.clone()) as Box<dyn Any + Send + Sync> }; __go_format_arg }, { let __go_format_arg = Box::new({ let __v = t.pkg_path(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "%v %q:".to_string(); go_sprintf(&__go_format, &__go_format_args, false) });
        methods(Arc::new(GoCell::new(Some((*t).clone()))));
        println!();
    } }
    let mut st = reflect::type_for::</* unknown struct */>();
    print!("{}", { let __go_format_args = [{ let __go_format_arg: Box<dyn Any + Send + Sync> = if { let __nil_result = (*st.lock().unwrap()).is_none(); __nil_result } { Box::new(GoFormatNil) } else { Box::new({ let __arg_holder = st.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }) as Box<dyn Any + Send + Sync> }; __go_format_arg }, { let __go_format_arg = Box::new({ let __v = (*st.lock().unwrap().as_ref().unwrap()).pkg_path(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __selector_holder = (*(*st.lock().unwrap().as_ref().unwrap()).field(Arc::new(GoCell::new(Some(0)))).lock().unwrap().as_ref().unwrap()).pkg_path.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>; __go_format_arg }, { let __go_format_arg = Box::new({ let __selector_holder = (*(*st.lock().unwrap().as_ref().unwrap()).field(Arc::new(GoCell::new(Some(1)))).lock().unwrap().as_ref().unwrap()).pkg_path.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "%v %q %q %q\n".to_string(); go_sprintf(&__go_format, &__go_format_args, false) });
    let mut coder: Arc<GoCell<Option<Box<dyn AnonymousInterface4 + Send + Sync>>>> = Arc::new(GoCell::new(None));

    println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some({ let mut __as_found = None; for __as_err in go_error_chain({ let __err_handle = Arc::new(GoCell::new(Some(go_error_wrap(format!("{}", { let __go_format_args = [{ let __go_format_arg = Box::new(hiddenErr {  }) as Box<dyn Any + Send + Sync>; __go_format_arg }]; let __go_format = "x: %w".to_string(); go_sprintf(&__go_format, &__go_format_args, true) }), vec![{ let __err_handle = Arc::new(GoCell::new(Some(Arc::new(hiddenErr {  }) as Arc<dyn StdError + Send + Sync>))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }])))); let __err_value = (*__err_handle.lock().unwrap()).clone(); __err_value }) { if let Some(typed_val) = __as_err.downcast_ref::<hiddenErr>() { __as_found = Some(Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface4 + Send + Sync>)))); } if __as_found.is_some() { break; } } match __as_found { Some(__as_value) => { let __as_inner = __as_value.lock().unwrap().take(); *coder.lock().unwrap() = __as_inner; true } None => false } }))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __nil_result = (*coder.lock().unwrap()).is_some(); __nil_result } && { let __tmp_x = { let __recv = (*coder.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.code(); __result }; let __tmp_y = 7; __tmp_x == __tmp_y }));

    r#try(
        Arc::new(GoCell::new(Some("value".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = struct_of(Arc::new(GoCell::new(Some(Box::new(Plain { v: Arc::new(GoCell::new(Some(5))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(None)));
        let (mut g, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Plain>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<PlainPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Plain>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(PlainPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
        }
    });
        print!("{}{} {} {}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()), format!("{}", {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
                reflect::type_for::<Box<dyn Getter + Send + Sync>>(),
            );
            __result
        }));
        print!("{}{} {} {}", format!("{}", " ".to_string()), format!("{}", { let __recv = (*g.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(); __result }), format!("{}", { let __seq = { let __seq_holder = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                (),
            );
            __result
        }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }), format!("{}", {
            let __recv = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Plain>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<PlainPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Plain>>>>() {
                Arc::new(GoCell::new(Some(Box::new(PlainPtr(typed_val.clone())) as Box<dyn AnonymousInterface5 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
            let mut __recv = (*__recv.lock().unwrap().as_ref().unwrap()).clone();
            let __result = __recv.get();
            __result
        }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("value and a field".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = struct_of(Arc::new(GoCell::new(Some(Box::new(Plain { v: Arc::new(GoCell::new(Some(6))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(Some(vec![reflect_StructField { name: Arc::new(GoCell::new(Some("X".to_string()))), r#type: reflect::type_for::<String>(), ..Default::default() }]))));
        let (mut g, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Plain>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<PlainPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Plain>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(PlainPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
        }
    });
        print!("{}{} {} {}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()), format!("{}", format!("{}", (*((*v.lock().unwrap().as_ref().unwrap()).r#type()).lock().unwrap().as_ref().unwrap()))));
        print!("{}{} {}", format!("{}", " ".to_string()), format!("{}", { let __recv = (*g.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(); __result }), format!("{}", { let __seq = { let __seq_holder = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                (),
            );
            __result
        }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("pointer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = struct_of(Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(GetsPtr { v: Arc::new(GoCell::new(Some(7))), ..Default::default() }))).clone()) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(None)));
        let (mut g, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Plain>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<PlainPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Plain>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(PlainPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
        }
    });
        print!("{}{} {}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()));
        print!("{}{} {}", format!("{}", " ".to_string()), format!("{}", { let __recv = (*g.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(); __result }), format!("{}", { let __seq = { let __seq_holder = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).method(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                (),
            );
            __result
        }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
        let (mut w, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn AnonymousInterface6 + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface6 + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn AnonymousInterface6 + Send + Sync>>)), false)
        }
    });
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", ok));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __recv = (*w.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.val(); __result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("value whose pointer has it".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = struct_of(Arc::new(GoCell::new(Some(Box::new(GetsPtr { v: Arc::new(GoCell::new(Some(8))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(None)));
        let (_, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Plain>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<PlainPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Plain>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(PlainPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
        }
    });
        let (_, mut ok2) = ({
        let val = {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).addr();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Plain>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<PlainPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Plain>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(PlainPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
        }
    });
        let mut w = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn AnonymousInterface6 + Send + Sync>)))
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn AnonymousInterface6 + Send + Sync>)))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    }).clone();
        print!("{}{} {} {} {}{}{}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", ok2), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()), format!("{}", {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).addr();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).num_method();
            __result
        }), format!("{}", " ".to_string()), format!("{}", { let __recv = (*w.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.val(); __result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("unexported".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut v = struct_of(Arc::new(GoCell::new(Some(Box::new(Quiet { v: Arc::new(GoCell::new(Some(9))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(None)));
        let (_, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<Quiet>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<embeds>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<hid>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<QuietPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<embedsPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<hidPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Quiet>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(QuietPtr(typed_val.clone())) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<embeds>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(embedsPtr(typed_val.clone())) as Box<dyn getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<hid>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(hidPtr(typed_val.clone())) as Box<dyn getter + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn getter + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn getter + Send + Sync>>)), false)
        }
    });
        print!("{}{} {} {}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()), format!("{}", {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).r#type();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).implements(
                reflect::type_for::<Box<dyn getter + Send + Sync>>(),
            );
            __result
        }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("interface".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut t = reflect::struct_of(Arc::new(GoCell::new(Some(vec![reflect_StructField { name: Arc::new(GoCell::new(Some("Getter".to_string()))), r#type: reflect::type_for::<Box<dyn Getter + Send + Sync>>(), anonymous: Arc::new(GoCell::new(Some(true))), ..Default::default() }]))));
        let mut v = {
            let __recv = reflect::new(t.clone());
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
            __result
        };
        {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).field(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
                Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))),
            );
            __result
        };
        let (mut g, mut ok) = ({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<GetsPtrPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Plain>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<PlainPtr>() {
                (Arc::new(GoCell::new(Some(Box::new(typed_val.clone()) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<GetsPtr>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(GetsPtrPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<Plain>>>>() {
                (Arc::new(GoCell::new(Some(Box::new(PlainPtr(typed_val.clone())) as Box<dyn Getter + Send + Sync>))), true)
            } else {
                (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
            }
        } else {
            (Arc::new(GoCell::new(None::<Box<dyn Getter + Send + Sync>>)), false)
        }
    });
        print!("{}{} {}", format!("{}", " ".to_string()), format!("{}", ok), format!("{}", (*v.lock().unwrap().as_ref().unwrap()).num_method()));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __recv = (*g.lock().unwrap().as_ref().unwrap()).clone(); let __result = __recv.get(); __result }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("interface called by reflect".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut t = reflect::struct_of(Arc::new(GoCell::new(Some(vec![reflect_StructField { name: Arc::new(GoCell::new(Some("Getter".to_string()))), r#type: reflect::type_for::<Box<dyn Getter + Send + Sync>>(), anonymous: Arc::new(GoCell::new(Some(true))), ..Default::default() }]))));
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __seq = { let __seq_holder = {
            let __recv = {
                let __recv = {
                    let __recv = reflect::new(t.clone());
                    let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
                    __result
                };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                    0,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).call(
                (),
            );
            __result
        }.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("stringer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut t = reflect::struct_of(Arc::new(GoCell::new(Some(vec![reflect_StructField { name: Arc::new(GoCell::new(Some("Kind".to_string()))), r#type: reflect::type_for::<reflect_Kind>(), anonymous: Arc::new(GoCell::new(Some(true))), ..Default::default() }]))));
        let mut v = {
            let __recv = reflect::new(t.clone());
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).elem();
            __result
        };
        {
            let __recv = (*v.lock().unwrap().as_ref().unwrap()).field(0);
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).set(
                Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))),
            );
            __result
        };
        print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", format!("{}", " ".to_string())); let __print_is_string_0 = true; __print_text.push_str(&__print_part_0); let __print_value_1 = { let __any_holder = (*v.lock().unwrap().as_ref().unwrap()).interface().clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }; let __print_part_1 = format_any(__print_value_1.as_ref()); let __print_is_string_1 = __print_value_1.is::<String>() || __print_value_1.is::<&'static str>(); if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); __print_text });
        let mut s = Arc::new(GoCell::new(Some(({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let __stringer: Result<fmt_Stringer, String> = {
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { Ok(typed_val.clone()) } else { Err(format!("interface conversion: {} is not fmt.Stringer: missing method String", __go_type_name(&**any_val))) }
        } else {
            Err("interface conversion: interface is nil, not fmt.Stringer".to_string())
        }
        };
        match __stringer { Ok(__s) => __s, Err(__message) => panic!("{}", __message) }
    }))));
        print!("{}{}{}", format!("{}", " ".to_string()), format!("{}", (*(*s.lock().unwrap().as_ref().unwrap()).string().lock().unwrap().as_ref().unwrap())), format!("{}", { let __tmp_x = ({ let __v = (*s.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*({
        let val = (*v.lock().unwrap().as_ref().unwrap()).interface().clone();
        let __stringer: Result<fmt_Stringer, String> = {
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { Ok(typed_val.clone()) } else { Err(format!("interface conversion: {} is not fmt.Stringer: missing method String", __go_type_name(&**any_val))) }
        } else {
            Err("interface conversion: interface is nil, not fmt.Stringer".to_string())
        }
        };
        match __stringer { Ok(__s) => __s, Err(__message) => panic!("{}", __message) }
    }).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("missing".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = {
            let __recv = struct_of(Arc::new(GoCell::new(Some(Box::new(Plain { v: Arc::new(GoCell::new(Some(5))), ..Default::default() }) as Box<dyn Any + Send + Sync>))), Arc::new(GoCell::new(None)));
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
            __result
        }.clone();
        let __stringer: Result<fmt_Stringer, String> = {
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { Ok(typed_val.clone()) } else { Err(format!("interface conversion: {} is not fmt.Stringer: missing method String", __go_type_name(&**any_val))) }
        } else {
            Err("interface conversion: interface is nil, not fmt.Stringer".to_string())
        }
        };
        match __stringer { Ok(__s) => __s, Err(__message) => panic!("{}", __message) }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );

    r#try(
        Arc::new(GoCell::new(Some("assert Stringer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        assert_to__fmt__stringer(Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert error nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        assert_to__error(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert any nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        assert_to__any(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert int nil".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        assert_to__int(Arc::new(GoCell::new(None::<Box<dyn Any + Send + Sync>>)));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert int".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        assert_to__int(Arc::new(GoCell::new(Some(Box::new("s".to_string()) as Box<dyn Any + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert getter".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        assert_to__getter(Arc::new(GoCell::new(Some(Box::new(Plain { v: Arc::new(GoCell::new(Some(0))) }) as Box<dyn Any + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert literal".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        assert_to__iface(Arc::new(GoCell::new(Some(Box::new(Plain { v: Arc::new(GoCell::new(Some(0))) }) as Box<dyn Any + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert from error".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Arc::new(hiddenErr {  }) as Arc<dyn StdError + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<fmt_Stringer>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "error", __go_type_name(&**any_val), "fmt.Stringer")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "error", "fmt.Stringer")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert from error to a type".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let _ = ({
        let val = Arc::new(GoCell::new(Some(Arc::new(hiddenErr {  }) as Arc<dyn StdError + Send + Sync>))).clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<otherErr>() {
                Arc::new(GoCell::new(Some(typed_val.clone())))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(Arc::new(GoCell::new(Some("assert from nil error to a type".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let _ = ({
        let val = err.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<otherErr>() {
                Arc::new(GoCell::new(Some(typed_val.clone())))
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    r#try(
        Arc::new(GoCell::new(Some("assert from a type parameter".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        from_to__error__ptr_other_err(Arc::new(GoCell::new(Some(Arc::new(hiddenErr {  }) as Arc<dyn StdError + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert from a type parameter to Stringer".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        from_to__error__fmt__stringer(Arc::new(GoCell::new(Some(Arc::new(hiddenErr {  }) as Arc<dyn StdError + Send + Sync>))));
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(
        Arc::new(GoCell::new(Some("assert from a literal".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x: Arc<GoCell<Option<Box<dyn AnonymousInterface1 + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(hid { v: Arc::new(GoCell::new(Some(0))) }) as Box<dyn AnonymousInterface1 + Send + Sync>)));
        let _ = ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = <dyn AnonymousInterface1 + Send + Sync>::__go_as_any(any_val.as_ref()).downcast_ref::<embeds>() {
            typed_val.__go_value_clone()
            } else {
                panic!("type assertion failed")
            }
        } else {
            panic!("type assertion on nil interface")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
    r#try(Arc::new(GoCell::new(Some("plain Stringer".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(Some(Box::new(1i64) as Box<dyn Any + Send + Sync>)));
        let _ = ({
        let val = x.clone();
        let __stringer: Result<fmt_Stringer, String> = {
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            if let Some(typed_val) = any_val.downcast_ref::<fmt_Stringer>() { Ok(typed_val.clone()) } else { Err(format!("interface conversion: {} is not fmt.Stringer: missing method String", __go_type_name(&**any_val))) }
        } else {
            Err("interface conversion: interface is nil, not fmt.Stringer".to_string())
        }
        };
        match __stringer { Ok(__s) => __s, Err(__message) => panic!("{}", __message) }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    r#try(Arc::new(GoCell::new(Some("plain error nil".to_string()))), Arc::new(GoCell::new(Some(Arc::new(move || {
        let mut x: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> = Arc::new(GoCell::new(None));
        let _ = ({
        let val = x.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            { if let Some(__err_handle) = any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>>() { (*__err_handle.lock().unwrap()).clone().expect("type assertion failed") } else if let Some(typed_val) = any_val.downcast_ref::<hiddenErr>() { Arc::new(typed_val.clone()) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<otherErr>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<reflect_ValueError>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else if let Some(typed_val) = any_val.downcast_ref::<Arc<GoCell<Option<hiddenErr>>>>() { Arc::new(GoPointerError::new(typed_val.clone())) as Arc<dyn StdError + Send + Sync> } else { panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "error") } }
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "error")
        }
    });
    }) as Arc<dyn Fn() -> () + Send + Sync>))));
    r#try(
        Arc::new(GoCell::new(Some("ok".to_string()))),
        Arc::new(GoCell::new(Some(Arc::new(move || {
        print!("{}", { let mut __print_text = String::new(); let __print_part_0 = format!("{}", format!("{}", " ".to_string())); let __print_is_string_0 = true; __print_text.push_str(&__print_part_0); let __print_part_1 = format!("{}", format!("{}", { let __text = match assert_to__error(Arc::new(GoCell::new(Some(Box::new(hiddenErr {  }) as Box<dyn Any + Send + Sync>)))).lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text })); let __print_is_string_1 = false; if !__print_is_string_0 && !__print_is_string_1 { __print_text.push(' '); } __print_text.push_str(&__print_part_1); let __print_value_2 = { let __any_holder = assert_to__any(Arc::new(GoCell::new(Some(Box::new(3i64) as Box<dyn Any + Send + Sync>)))).clone(); let __any_guard = __any_holder.lock().unwrap(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync> } }; let __print_part_2 = format_any(__print_value_2.as_ref()); let __print_is_string_2 = __print_value_2.is::<String>() || __print_value_2.is::<&'static str>(); if !__print_is_string_1 && !__print_is_string_2 { __print_text.push(' '); } __print_text.push_str(&__print_part_2); __print_text });
    }) as Arc<dyn Fn() -> () + Send + Sync>)))
    );
}

pub fn __go_nil_recv_hid_set(__recv: Arc<GoCell<Option<hid>>>, __arg1: Arc<GoCell<Option<i64>>>) {
}

pub fn __go_nil_recv_other_err_error(__recv: Arc<GoCell<Option<otherErr>>>) -> Arc<GoCell<Option<String>>> {
    Arc::new(GoCell::new(Some("other".to_string())))
}