#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
use std::error::Error as StdError;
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

#[derive(Debug, Clone, Default)]
pub struct fs_PathError {
    pub err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>,
    pub op: Arc<GoCell<Option<String>>>,
    pub path: Arc<GoCell<Option<String>>>,
}

impl std::fmt::Display for fs_PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __op_guard = self.op.lock().unwrap();
        let __path_guard = self.path.lock().unwrap();
        let __err_guard = self.err.lock().unwrap();
        let __op = __op_guard.as_deref().unwrap_or("");
        let __path = __path_guard.as_deref().unwrap_or("");
        let __err = __err_guard.as_ref().map(|e| e.to_string()).unwrap_or_default();
        if __op.is_empty() {
            write!(f, "{}: {}", __path, __err)
        } else {
            write!(f, "{} {}: {}", __op, __path, __err)
        }
    }
}

impl std::error::Error for fs_PathError {}

impl fs_PathError {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some::<String>(self.to_string())))
    }
    pub fn unwrap(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        self.err.clone()
    }
}


#[derive(Debug, Clone)]
pub struct os_File {
    pub __go_data: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    pub __go_closed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pub __go_wait_for_close: bool,
    /// How far Read has read __go_data; shared by every copy of the File.
    pub __go_read_pos: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    /// os.Stdin: Read reads the process's standard input.
    pub __go_stdin: bool,
    /// os.Stdout (1) or os.Stderr (2): writes go to the process's standard
    /// output or error, through the same handle as print!.
    pub __go_std_stream: u8,
    /// The file os.Create opened: reads and writes go to it, and Close
    /// closes it.
    pub __go_disk: std::sync::Arc<GoCell<Option<std::fs::File>>>,
    /// The name the File was opened with, for its errors.
    pub __go_name: String,
    /// This File was closed: shared by its copies, but not by the other
    /// end of a pipe, which __go_closed is.
    pub __go_handle_closed: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Default for os_File {
    fn default() -> Self {
        Self {
            __go_data: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            __go_closed: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            __go_wait_for_close: false,
            __go_read_pos: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            __go_stdin: false,
            __go_std_stream: 0,
            __go_disk: std::sync::Arc::new(GoCell::new(None)),
            __go_name: String::new(),
            __go_handle_closed: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }
}

/// The end of a File's input until a source-translated io registers its
/// io.EOF (__go_register_io_eof), the value callers compare with.
#[derive(Debug)]
pub struct GoStubEOF;

impl std::fmt::Display for GoStubEOF {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "EOF")
    }
}

impl std::error::Error for GoStubEOF {}

impl std::fmt::Display for os_File {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<os_File>")
    }
}

impl PartialEq for os_File {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.__go_data, &other.__go_data)
    }
}

impl Eq for os_File {}

impl os_File {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }

    pub fn __go_write_bytes(&self, data: &[u8]) {
        let _ = self.__go_write_bytes_result(data);
    }

    /// Go's text for an I/O error: the C library's text with a lowercase
    /// first letter, without Rust's " (os error N)".
    fn __go_io_text(err: &std::io::Error) -> String {
        let mut text = err.to_string();
        if let Some(code) = err.raw_os_error() {
            let suffix = format!(" (os error {})", code);
            if text.ends_with(&suffix) {
                text.truncate(text.len() - suffix.len());
            }
            let mut chars = text.chars();
            if let Some(first) = chars.next() {
                text = first.to_lowercase().collect::<String>() + chars.as_str();
            }
        }
        text
    }

    fn __go_op_error(&self, op: &str, err: std::io::Error) -> std::io::Error {
        std::io::Error::new(err.kind(), format!("{} {}: {}", op, self.__go_name, Self::__go_io_text(&err)))
    }

    fn __go_closed_error(&self, op: &str) -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::Other, format!("{} {}: file already closed", op, self.__go_name))
    }

    /// Writes data to the disk file os.Create or os.OpenFile opened, or
    /// else to the File's bytes, and reports how many bytes it wrote. A
    /// closed File takes no writes, as in Go. The disk lock is held from
    /// the closed check to the write, so Close cannot come in between.
    pub fn __go_write_counted(&self, data: &[u8]) -> (usize, Option<std::io::Error>) {
        let mut __disk = self.__go_disk.lock().unwrap();
        if self.__go_handle_closed.load(std::sync::atomic::Ordering::SeqCst) {
            return (0, Some(self.__go_closed_error("write")));
        }
        if self.__go_std_stream != 0 {
            drop(__disk);
            // os.Stdout is not buffered in Go: each write reaches it.
            let __result = if self.__go_std_stream == 1 {
                let mut __out = std::io::stdout().lock();
                std::io::Write::write_all(&mut __out, data).and_then(|_| std::io::Write::flush(&mut __out))
            } else {
                let mut __out = std::io::stderr().lock();
                std::io::Write::write_all(&mut __out, data)
            };
            return match __result {
                Ok(()) => (data.len(), None),
                Err(__err) => (0, Some(self.__go_op_error("write", __err))),
            };
        }
        if let Some(__file) = __disk.as_mut() {
            let mut __done = 0usize;
            while __done < data.len() {
                match std::io::Write::write(__file, &data[__done..]) {
                    Ok(0) => return (__done, Some(std::io::Error::new(std::io::ErrorKind::WriteZero, format!("write {}: short write", self.__go_name)))),
                    Ok(__count) => __done += __count,
                    Err(__err) if __err.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(__err) => return (__done, Some(self.__go_op_error("write", __err))),
                }
            }
            return (__done, None);
        }
        drop(__disk);
        self.__go_data.lock().unwrap().extend_from_slice(data);
        (data.len(), None)
    }

    pub fn __go_write_bytes_result(&self, data: &[u8]) -> std::io::Result<()> {
        match self.__go_write_counted(data) {
            (_, None) => Ok(()),
            (_, Some(__err)) => Err(__err),
        }
    }

    pub fn __go_read_all(&self) -> Vec<u8> {
        self.__go_data.lock().unwrap().clone()
    }

    /// File.Name: the name the File was opened with (part of the
    /// os-file-create shim).
    pub fn name(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some::<String>(self.__go_name.clone())))
    }

    pub fn close(&self) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        let mut __disk = self.__go_disk.lock().unwrap();
        if self.__go_handle_closed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            drop(__disk);
            let __err = self.__go_closed_error("close");
            return Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>)));
        }
        self.__go_closed.store(true, std::sync::atomic::Ordering::SeqCst);
        // Dropping a File closes it and discards the result. Go's Close
        // reports a failed close(2), so on Unix close the descriptor
        // directly. The handle stays closed either way.
        if let Some(__file) = __disk.take() {
            drop(__disk);
            #[cfg(unix)]
            {
                let __fd = std::os::fd::IntoRawFd::into_raw_fd(__file);
                unsafe extern "C" {
                    fn close(fd: i32) -> i32;
                }
                if unsafe { close(__fd) } != 0 {
                    let __err = self.__go_op_error("close", std::io::Error::last_os_error());
                    return Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>)));
                }
            }
            #[cfg(not(unix))]
            drop(__file);
        }
        Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))
    }

    pub fn write<T0: 'static>(&self, arg0: T0) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let bytes = if let Some(v) = (&arg0 as &dyn std::any::Any).downcast_ref::<Vec<u8>>() {
            v.clone()
        } else if let Some(v) = (&arg0 as &dyn std::any::Any).downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() {
            v.lock().unwrap().as_ref().cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        let (__count, __failure) = self.__go_write_counted(&bytes);
        let n = __count as i64;
        match __failure {
            Some(__err) => (n as i64, Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>)))),
            None => (n as i64, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))),
        }
    }

    pub fn write_string<T0: 'static>(&self, arg0: T0) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let value = if let Some(v) = (&arg0 as &dyn std::any::Any).downcast_ref::<String>() {
            v.clone()
        } else if let Some(v) = (&arg0 as &dyn std::any::Any).downcast_ref::<&str>() {
            (*v).to_string()
        } else if let Some(v) = (&arg0 as &dyn std::any::Any).downcast_ref::<Arc<GoCell<Option<String>>>>() {
            v.lock().unwrap().as_ref().cloned().unwrap_or_default()
        } else {
            String::new()
        };
        let (__count, __failure) = self.__go_write_counted(value.as_bytes());
        let n = __count as i64;
        match __failure {
            Some(__err) => (n as i64, Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>)))),
            None => (n as i64, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))),
        }
    }

    pub fn read<T0: 'static>(&self, arg0: T0) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        // Go's Read: fill as much of p as the input has, or report the end
        // of the input with no bytes read. The destination is locked before
        // the disk file, as in ReadAt.
        enum __ReadOutcome { Bytes(usize), End, Failed(std::io::Error) }
        // Close sets the closed flag while it holds the disk lock, so the
        // flag is read under that lock: a Close that lands between the check
        // and the read cannot turn a closed-file error into EOF. Go checks
        // for a closed file before the buffer length, nil buffers included.
        let __outcome = if let Some(__buf) = (&arg0 as &dyn std::any::Any).downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() {
            let mut __guard = __buf .lock().unwrap();
            let mut __disk = self.__go_disk.lock().unwrap();
            if self.__go_handle_closed.load(std::sync::atomic::Ordering::SeqCst) {
                __ReadOutcome::Failed(self.__go_closed_error("read"))
            } else {
                match __guard.as_mut() {
                    Some(__dst) => {
                        let __dst = __dst.as_mut_slice();
                        if __dst.is_empty() {
                            __ReadOutcome::Bytes(0)
                        } else if self.__go_stdin {
                            match std::io::Read::read(&mut std::io::stdin(), __dst) {
                                Ok(0) | Err(_) => __ReadOutcome::End,
                                Ok(__count) => __ReadOutcome::Bytes(__count),
                            }
                        } else if let Some(__disk) = __disk.as_mut() {
                            match std::io::Read::read(__disk, __dst) {
                                Ok(0) => __ReadOutcome::End,
                                Ok(__count) => __ReadOutcome::Bytes(__count),
                                Err(__err) => __ReadOutcome::Failed(self.__go_op_error("read", __err)),
                            }
                        } else {
                            let __data = self.__go_data.lock().unwrap();
                            let __pos = self.__go_read_pos.load(std::sync::atomic::Ordering::SeqCst).min(__data.len());
                            let __count = (__data.len() - __pos).min(__dst.len());
                            __dst[..__count].copy_from_slice(&__data[__pos..__pos + __count]);
                            self.__go_read_pos.store(__pos + __count, std::sync::atomic::Ordering::SeqCst);
                            if __count == 0 { __ReadOutcome::End } else { __ReadOutcome::Bytes(__count) }
                        }
                    }
                    None => __ReadOutcome::Bytes(0),
                }
            }
        } else {
            __ReadOutcome::Bytes(0)
        };
        match __outcome {
            __ReadOutcome::Bytes(__n) => {
                let n = __n;
                (n as i64, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)))
            }
            __ReadOutcome::End => (0, __go_stub_eof()),
            __ReadOutcome::Failed(__err) => (0, Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>)))),
        }
    }

    pub fn read_at<T0: 'static, T1: 'static>(&self, arg0: T0, arg1: T1) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        let offset = if let Some(v) = (&arg1 as &dyn std::any::Any).downcast_ref::<i64>() {
            *v
        } else if let Some(v) = (&arg1 as &dyn std::any::Any).downcast_ref::<Arc<GoCell<Option<i64>>>>() {
            v .lock().unwrap().as_ref().copied().unwrap_or_default()
        } else {
            0
        };
        if offset < 0 {
            let __err = std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("readat {}: negative offset", self.__go_name));
            return (0, Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>))));
        }
        let Some(v) = (&arg0 as &dyn std::any::Any).downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>() else {
            return (0, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)));
        };
        // The destination first, then the disk file, as in Read.
        let mut guard = v .lock().unwrap();
        let Some(target) = guard.as_mut() else {
            return (0, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)));
        };
        // Go's ReadAt reads nothing into an empty p, so it succeeds even on
        // a closed file.
        if target.is_empty() {
            return (0, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)));
        }
        let mut __done = 0usize;
        let mut __failure: Option<std::io::Error> = None;
        // The closed flag is read under the disk lock, as in Read.
        let mut __disk = self.__go_disk.lock().unwrap();
        if self.__go_handle_closed.load(std::sync::atomic::Ordering::SeqCst) {
            drop(__disk);
            let __err = self.__go_closed_error("read");
            return (0, Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>))));
        }
        if let Some(__file) = __disk.as_mut() {
            // ReadAt reads at offset without moving the File's own position.
            #[cfg(unix)]
            while __done < target.len() {
                match std::os::unix::fs::FileExt::read_at(&*__file, &mut target[__done..], offset as u64 + __done as u64) {
                    Ok(0) => break,
                    Ok(__count) => __done += __count,
                    Err(__err) if __err.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(__err) => {
                        __failure = Some(self.__go_op_error("read", __err));
                        break;
                    }
                }
            }
            #[cfg(not(unix))]
            {
                // ReadAt must leave the File's position where it was: without
                // the saved position, do not seek; a failed restore is the
                // call's error.
                match std::io::Seek::stream_position(__file) {
                    Err(__err) => __failure = Some(self.__go_op_error("read", __err)),
                    Ok(__saved) => {
                        if let Err(__err) = std::io::Seek::seek(__file, std::io::SeekFrom::Start(offset as u64)) {
                            __failure = Some(self.__go_op_error("read", __err));
                        } else {
                            while __done < target.len() {
                                match std::io::Read::read(__file, &mut target[__done..]) {
                                    Ok(0) => break,
                                    Ok(__count) => __done += __count,
                                    Err(__err) if __err.kind() == std::io::ErrorKind::Interrupted => {}
                                    Err(__err) => {
                                        __failure = Some(self.__go_op_error("read", __err));
                                        break;
                                    }
                                }
                            }
                        }
                        if let Err(__err) = std::io::Seek::seek(__file, std::io::SeekFrom::Start(__saved)) {
                            __failure.get_or_insert(self.__go_op_error("read", __err));
                        }
                    }
                }
            }
        } else {
            drop(__disk);
            let data = self.__go_read_all();
            let start = offset as usize;
            if start < data.len() {
                __done = std::cmp::min(target.len(), data.len() - start);
                target[..__done].copy_from_slice(&data[start..start + __done]);
            }
        }
        let n = __done as i64;
        match __failure {
            Some(__err) => (n as i64, Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(__err) as std::sync::Arc<dyn std::error::Error + Send + Sync>)))),
            // Go's ReadAt reports the end of the file when it cannot fill p.
            None if __done < target.len() => (n as i64, __go_stub_eof()),
            None => (n as i64, Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>))),
        }
    }
}

static __GO_STUB_IO_EOF: std::sync::OnceLock<Arc<dyn StdError + Send + Sync>> = std::sync::OnceLock::new();

/// io's init hands over io.EOF's value.
pub fn __go_register_io_eof(eof: Option<Arc<dyn StdError + Send + Sync>>) {
    if let Some(eof) = eof {
        let _ = __GO_STUB_IO_EOF.set(eof);
    }
}

fn __go_stub_eof() -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
    match __GO_STUB_IO_EOF.get() {
        Some(__eof) => Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(__eof.clone()))),
        None => Arc::new(GoCell::new(Some::<Arc<dyn StdError + Send + Sync>>(std::sync::Arc::new(GoStubEOF) as Arc<dyn StdError + Send + Sync>))),
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct os_LinkError;

impl std::fmt::Display for os_LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<os_LinkError>")
    }
}

impl std::error::Error for os_LinkError {}


impl os_LinkError {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        panic!("os_LinkError.error bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct os_SyscallError;

impl std::fmt::Display for os_SyscallError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<os_SyscallError>")
    }
}

impl std::error::Error for os_SyscallError {}


impl os_SyscallError {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        panic!("os_SyscallError.error bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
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


#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct syscall_Errno(pub usize);

impl PartialEq<usize> for syscall_Errno {
    fn eq(&self, other: &usize) -> bool {
        self.0 == *other
    }
}

impl PartialEq<syscall_Errno> for usize {
    fn eq(&self, other: &syscall_Errno) -> bool {
        *self == other.0
    }
}

impl std::ops::BitAnd for syscall_Errno {
    type Output = syscall_Errno;
    fn bitand(self, other: Self) -> syscall_Errno {
        syscall_Errno(self.0 & other.0)
    }
}

impl std::ops::BitOr for syscall_Errno {
    type Output = syscall_Errno;
    fn bitor(self, other: Self) -> syscall_Errno {
        syscall_Errno(self.0 | other.0)
    }
}

impl std::fmt::Display for syscall_Errno {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<syscall_Errno>")
    }
}

impl std::error::Error for syscall_Errno {}


impl syscall_Errno {
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        None
    }
    pub fn error(&self) -> Arc<GoCell<Option<String>>> {
        panic!("syscall_Errno.error bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub mod os {
    use super::*;
    pub fn create_temp<T0, T1>(_arg0: T0, _arg1: T1) -> (Arc<GoCell<Option<os_File>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        panic!("create_temp bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub mod syscall {
    use super::*;
    pub const E_B_A_D_F: syscall_Errno = syscall_Errno(9);
    pub const M_A_P__A_N_O_N: i64 = 32;
    pub const M_A_P__P_R_I_V_A_T_E: i64 = 2;
    pub const P_R_O_T__R_E_A_D: i64 = 1;
    pub const P_R_O_T__W_R_I_T_E: i64 = 2;
    pub const S_Y_S__C_L_O_S_E: i64 = 3;
    pub const S_Y_S__L_S_E_E_K: i64 = 8;
    pub const S_Y_S__M_M_A_P: i64 = 9;
    pub const S_Y_S__M_U_N_M_A_P: i64 = 11;

    pub fn pipe<T0>(_arg0: T0) -> Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>> {
        panic!("pipe bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn raw_syscall<T0, T1, T2, T3>(_arg0: T0, _arg1: T1, _arg2: T2, _arg3: T3) -> (usize, usize, Arc<GoCell<Option<syscall_Errno>>>) {
        panic!("raw_syscall bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn raw_syscall6<T0, T1, T2, T3, T4, T5, T6>(_arg0: T0, _arg1: T1, _arg2: T2, _arg3: T3, _arg4: T4, _arg5: T5, _arg6: T6) -> (usize, usize, Arc<GoCell<Option<syscall_Errno>>>) {
        panic!("raw_syscall6 bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn read<T0: 'static, T1: 'static>(_arg0: T0, _arg1: T1) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        fn __go_int(__v: &dyn std::any::Any) -> i64 {
            if let Some(__n) = __v.downcast_ref::<i64>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<i64>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<i32>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<i32>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<u32>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<u32>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<u64>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<u64>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<usize>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<usize>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<isize>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<isize>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<u8>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<u8>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<u16>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<u16>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<i8>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<i8>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            if let Some(__n) = __v.downcast_ref::<i16>() { return *__n as i64; }
            if let Some(__c) = __v.downcast_ref::<Arc<GoCell<Option<i16>>>>() { return __c.lock().unwrap().as_ref().map(|__n| *__n as i64).unwrap_or(0); }
            panic!("syscall: expected an integer argument")
        }
        use std::io::Read;
        use std::os::fd::FromRawFd;
        let __fd = __go_int(&_arg0);
        let __buf = (&_arg1 as &dyn std::any::Any).downcast_ref::<Arc<GoCell<Option<Vec<u8>>>>>().expect("syscall.Read: expected a []byte");
        let mut __guard = __buf.lock().unwrap();
        let mut __empty: [u8; 0] = [];
        let __bytes: &mut [u8] = match __guard.as_mut() { Some(__slice) => __slice.as_mut_slice(), None => &mut __empty };
        let mut __file = std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(__fd as i32) });
        match __file.read(__bytes) {
            Ok(__n) => (__n as i64, Arc::new(GoCell::new(None))),
            Err(__err) => (-1, Arc::new(GoCell::new(Some(std::sync::Arc::new(syscall_Errno(__err.raw_os_error().unwrap_or(5) as usize)) as std::sync::Arc<dyn std::error::Error + Send + Sync>)))),
        }
    }

    pub fn syscall<T0, T1, T2, T3>(_arg0: T0, _arg1: T1, _arg2: T2, _arg3: T3) -> (usize, usize, Arc<GoCell<Option<syscall_Errno>>>) {
        panic!("syscall bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn syscall6<T0, T1, T2, T3, T4, T5, T6>(_arg0: T0, _arg1: T1, _arg2: T2, _arg3: T3, _arg4: T4, _arg5: T5, _arg6: T6) -> (usize, usize, Arc<GoCell<Option<syscall_Errno>>>) {
        panic!("syscall6 bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn write<T0, T1>(_arg0: T0, _arg1: T1) -> (i64, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        panic!("write bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub fn check(err: Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
    if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
        std::panic::panic_any({ let __err_holder = err.clone(); let __err_guard = __err_holder.lock().unwrap(); match __err_guard.as_ref() { None => Box::new(GoNilAny) as Box<dyn Any + Send + Sync>, Some(__err) => Box::new(Arc::new(GoCell::new(Some(__err.clone())))) as Box<dyn Any + Send + Sync> } });
    }
}

pub fn mapped(size: Arc<GoCell<Option<usize>>>) {
    let (mut at, _, mut err) = syscall::syscall6(syscall::S_Y_S__M_M_A_P as usize, 0 as usize, { let __arg_holder = size.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, ((syscall::P_R_O_T__R_E_A_D as usize) | (syscall::P_R_O_T__W_R_I_T_E as usize)) as usize, ((syscall::M_A_P__A_N_O_N as usize) | (syscall::M_A_P__P_R_I_V_A_T_E as usize)) as usize, !(0 as usize) as usize, 0 as usize);
    if { let __tmp_x = ({ let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = syscall_Errno(0 as usize); __tmp_x != __tmp_y } {
        std::panic::panic_any(Box::new(({ let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>);
    }
    let mut bytes = { let __go_unsafe_result: Arc<GoCell<Option<Vec<u8>>>> = unimplemented!("unsafe.Slice requires unsafe intrinsic support"); __go_unsafe_result };
    let mut bytes = { let __slice_header = GoSliceHeader::go_slice_header(&bytes); Arc::new(GoCell::new(__slice_header)) };
    {
        let __go_lhs_sequence_0 = bytes.clone();
        let __go_lhs_index_0 = (0) as usize;
        let __go_lhs_sequence_1 = bytes.clone();
        let __go_lhs_index_1 = ({ let __tmp_x = { let __v = (*size.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1 as usize; __tmp_x - __tmp_y }) as usize;
        let __tmp_0 = 1;
        let __tmp_1 = 2;
        (*__go_lhs_sequence_0.lock().unwrap().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0 as u8;
        (*__go_lhs_sequence_1.lock().unwrap().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1 as u8;
    };
    println!("{} {}", format!("{}", { let __tmp_x = { let __tmp_x = at; let __tmp_y = 32; __tmp_x >> __tmp_y }; let __tmp_y = 0 as usize; __tmp_x != __tmp_y }), format!("{}", {
        let __tmp_x = { let __seq = { let __seq_holder = bytes.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() };
        let __tmp_y = { let __seq = { let __seq_holder = bytes.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[({ let __tmp_x = { let __v = (*size.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 1 as usize; __tmp_x - __tmp_y }) as usize].clone() };
        __tmp_x + __tmp_y
    }));
    { let (__tmp_0, __tmp_1, __tmp_2) = syscall::syscall(syscall::S_Y_S__M_U_N_M_A_P as usize, at, { let __arg_holder = size.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }, 0 as usize); let __moved_tmp_2 = { let mut __guard = __tmp_2.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_2; };
    println!("{}", format!("{}", { let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v }));
}

pub fn pipe() -> (i64, i64) {
    let mut from: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));
    let mut to: Arc<GoCell<Option<i64>>> = Arc::new(GoCell::new(Some(0)));

    if false {
        const pipeOnMacs: i64 = 42;

        let (mut first, mut second, mut err) = syscall::syscall(pipeOnMacs as usize, 0 as usize, 0 as usize, 0 as usize);
        if { let __tmp_x = ({ let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = syscall_Errno(0 as usize); __tmp_x != __tmp_y } {
        std::panic::panic_any(Box::new(({ let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v })) as Box<dyn Any + Send + Sync>);
    }
        return (
            { let __arg_value = (*Arc::new(GoCell::new(Some(first as i64))).lock().unwrap().as_ref().unwrap()); __arg_value },
            { let __arg_value = (*Arc::new(GoCell::new(Some(second as i64))).lock().unwrap().as_ref().unwrap()); __arg_value }
        );
    }
    let mut ends: Arc<GoCell<Option<[i64; 2]>>> = Arc::new(GoCell::new(Some(std::array::from_fn::<_, 2, _>(|_| 0))));
    check(syscall::pipe(Arc::new(GoCell::new(Some({ let __array_cell = ends.clone(); GoSlice::from_array_arc_cell(&__array_cell, 0, 2, 2) })))));
    return (
        { let __seq = { let __seq_holder = ends.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() },
        { let __seq = { let __seq_holder = ends.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = (*__seq_guard.as_ref().unwrap()).clone(); std::mem::drop(__seq_guard); __cloned }; __seq[(1) as usize].clone() }
    );
}

fn main() {
    go_install_panic_exit();
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        mapped(Arc::new(GoCell::new(Some(((1 as usize) << (16 as usize)) as usize))));
        mapped(Arc::new(GoCell::new(Some(((1 as usize) << (24 as usize)) as usize))));

        let (mut f, mut err) = os::create_temp("".to_string(), "offsets".to_string());
        check({ let __err_source = err.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
        let mut __go_call_arg_1 = { let __recv = f.clone(); let __recv_ptr: *mut os_File = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut os_File }; let __result = unsafe { &mut *__recv_ptr }.name(); __result };
    let __go_call_arg_1_defer_captured = Arc::new(GoCell::new((*__go_call_arg_1.lock().unwrap()).clone())); __defer_stack.push(Box::new(move || {
        { let __path = (*__go_call_arg_1_defer_captured.lock().unwrap().as_ref().unwrap()).clone(); match std::fs::remove_file(&__path) { Ok(()) => Arc::new(GoCell::new(None::<Arc<dyn StdError + Send + Sync>>)), Err(e) => Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from(e))))) } };
    }));
        for offset in vec![7 as usize, 0x80000000 as usize, 0xffffffff as usize, 0x1ffffffff as usize, 0x500000007 as usize].iter().copied() {
        let (mut at, _, mut err) = syscall::syscall(syscall::S_Y_S__L_S_E_E_K as usize, { let __recv = f.clone(); let __recv_ptr: *mut os_File = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut os_File }; let __result = unsafe { &mut *__recv_ptr }.fd(); __result }, offset.clone(), 0 as usize);
        println!("{} {} {}", format!("{}", at), format!("{}", { let __tmp_x = at; let __tmp_y = offset; __tmp_x == __tmp_y }), format!("{}", { let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        { let (__tmp_0, __tmp_1, __tmp_2) = syscall::syscall(syscall::S_Y_S__C_L_O_S_E as usize, ((1 as usize) << (20 as usize)) as usize, 0 as usize, 0 as usize); let __moved_tmp_2 = { let mut __guard = __tmp_2.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_2; };
        println!("{}", format!("{}", { let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        { let (__tmp_0, __tmp_1, __tmp_2) = syscall::raw_syscall(syscall::S_Y_S__L_S_E_E_K as usize, { let __recv = f.clone(); let __recv_ptr: *mut os_File = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut os_File }; let __result = unsafe { &mut *__recv_ptr }.fd(); __result }, 0 as usize, 1 as usize); at = __tmp_0; let __moved_tmp_2 = { let mut __guard = __tmp_2.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_2; };
        println!("{} {} {}", format!("{}", at), format!("{}", { let __tmp_x = at; let __tmp_y = offset; __tmp_x == __tmp_y }), format!("{}", { let __v = (*err.lock().unwrap().as_ref().unwrap()).clone(); __v }));
    }
        check({ let __recv = f.clone(); let __recv_ptr: *mut os_File = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut os_File }; let __result = unsafe { &mut *__recv_ptr }.close(); __result });

        let (mut at, mut second, mut failed) = syscall::syscall6(syscall::S_Y_S__L_S_E_E_K as usize, !(0 as usize) as usize, 0 as usize, 0 as usize, 0 as usize, 0 as usize, 0 as usize);
        println!("{} {} {} {}", format!("{}", (*Arc::new(GoCell::new(Some(at as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", second), format!("{}", {
            let __tmp_x = ({ let __v = (*failed.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_y = syscall::E_B_A_D_F;
            __tmp_x == __tmp_y
        }), format!("{}", { let __v = (*failed.lock().unwrap().as_ref().unwrap()).clone(); __v }));
        { let (__tmp_0, __tmp_1, __tmp_2) = syscall::raw_syscall6(syscall::S_Y_S__C_L_O_S_E as usize, ((1 as usize) << (20 as usize)) as usize, 0 as usize, 0 as usize, 0 as usize, 0 as usize, 0 as usize); at = __tmp_0; second = __tmp_1; let __moved_tmp_2 = { let mut __guard = __tmp_2.lock().unwrap(); __guard.take() }; *failed.lock().unwrap() = __moved_tmp_2; };
        println!("{} {} {} {}", format!("{}", (*Arc::new(GoCell::new(Some(at as i64))).lock().unwrap().as_ref().unwrap())), format!("{}", second), format!("{}", {
            let __tmp_x = ({ let __v = (*failed.lock().unwrap().as_ref().unwrap()).clone(); __v });
            let __tmp_y = syscall::E_B_A_D_F;
            __tmp_x == __tmp_y
        }), format!("{}", { let __v = (*failed.lock().unwrap().as_ref().unwrap()).clone(); __v }));

        let (mut from, mut to) = pipe();
        let (mut n, __tmp_1) = syscall::write(to, Arc::new(GoCell::new(Some(("through".to_string()).as_bytes().to_go_slice())))); let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1;;
        println!("{} {} {}", format!("{}", n), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }), format!("{}", { let __tmp_x = from; let __tmp_y = to; __tmp_x != __tmp_y }));
        let mut got = Arc::new(GoCell::new(Some(vec![0u8; (16) as usize])));
        { let (__tmp_0, __tmp_1) = syscall::read(from, got.clone()); n = __tmp_0; let __moved_tmp_1 = { let mut __guard = __tmp_1.lock().unwrap(); __guard.take() }; *err.lock().unwrap() = __moved_tmp_1; };
        println!("{} {}", format!("{}", (*Arc::new(GoCell::new(Some(String::from_utf8(std::vec::Vec::from((Arc::new(GoCell::new(Some({
            let __seq_holder = got.clone();
            let __seq_guard = __seq_holder.lock().unwrap();
            let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0);
            let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default();
            std::mem::drop(__seq_guard);
            let __low = 0;
            let __high = (n) as usize;
            let __max = __source_cap;
            __seq.reslice3_zeroed(__low, __high, __max)
        }))).lock().unwrap().as_ref().cloned().unwrap_or_default()))).unwrap()))).lock().unwrap().as_ref().unwrap())), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));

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