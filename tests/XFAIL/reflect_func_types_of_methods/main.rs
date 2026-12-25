#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cmp::Ord;
use std::collections::BTreeMap;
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
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, u64) + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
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
    if val.is::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, u64) + Send + Sync>>>>>() { return "func(string, string) (string, uint64)" }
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


#[derive(Debug, Clone, Default)]
pub struct reflect_Method {
    pub r#type: Arc<GoCell<Option<reflect_Type>>>,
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
    pub fn interface(&self) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
        panic!("reflect_Value.interface bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn method<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.method bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn method_by_name<T0>(&self, _arg0: T0) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("reflect_Value.method_by_name bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
    pub fn r#type(&self) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("reflect_Value.r#type bridge: generic stub method body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


pub mod reflect {
    use super::*;
    pub fn func_of<T0, T1, T2>(_arg0: T0, _arg1: T1, _arg2: T2) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("func_of bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn make_func<T0, T1>(_arg0: T0, _arg1: T1) -> Arc<GoCell<Option<reflect_Value>>> {
        panic!("make_func bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn slice_of<T0>(_arg0: T0) -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("slice_of bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }

    pub fn type_for<T>() -> Arc<GoCell<Option<reflect_Type>>> {
        panic!("type_for bridge: generic stub function body has no implementation; add a custom emitter or remove the call — see AGENTS.md 'Strategy: Transpile stdlib, don't bridge it' and docs/bridge_debt.md")
    }
}


#[derive(Debug, Clone)]
pub struct point {
    pub x: Arc<GoCell<Option<i8>>>,
    pub y: Arc<GoCell<Option<i8>>>,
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
        let __go_fmt_0 = format!("{}", (*self.x.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.y.lock().unwrap().as_ref().unwrap()));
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
impl GoComparable for point {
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


pub trait shape: std::fmt::Display + Any {
    fn __go_clone_box_shape(&self) -> Box<dyn shape + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_shape(&self, other: &(dyn shape + Send + Sync)) -> bool;
    fn area(&self, scale: Arc<GoCell<Option<i32>>>) -> (f32, Arc<GoCell<Option<point>>>);
}

impl Clone for Box<dyn shape + Send + Sync> {
    fn clone(&self) -> Self {
        shape::__go_clone_box_shape(self.as_ref())
    }
}

pub trait hidden: std::fmt::Display + Any {
    fn __go_clone_box_hidden(&self) -> Box<dyn hidden + Send + Sync>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_hidden(&self, other: &(dyn hidden + Send + Sync)) -> bool;
    fn area(&self, scale: Arc<GoCell<Option<i32>>>, by: Arc<GoCell<Option<[u16; 3]>>>) -> bool;
}

impl Clone for Box<dyn hidden + Send + Sync> {
    fn clone(&self) -> Self {
        hidden::__go_clone_box_hidden(self.as_ref())
    }
}

pub trait both: hidden + std::fmt::Display + Any {
    fn __go_clone_box_both(&self) -> Box<dyn both + Send + Sync>;
    fn __go_eq_both(&self, other: &(dyn both + Send + Sync)) -> bool;
    fn other(&self, __arg0: Arc<GoCell<Option<[u16; 4]>>>);
}

impl Clone for Box<dyn both + Send + Sync> {
    fn clone(&self) -> Self {
        both::__go_clone_box_both(self.as_ref())
    }
}

impl hidden for Box<dyn both + Send + Sync> {
    fn __go_clone_box_hidden(&self) -> Box<dyn hidden + Send + Sync> {
        Box::new((*self).clone()) as Box<dyn hidden + Send + Sync>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_hidden(&self, other: &(dyn hidden + Send + Sync)) -> bool {
        hidden::__go_eq_hidden(&(**self), other)
    }
    fn area(&self, scale: Arc<GoCell<Option<i32>>>, by: Arc<GoCell<Option<[u16; 3]>>>) -> bool {
        (**self).area(scale, by)
    }
}

#[derive(Debug, Clone)]
pub struct box__int64 {
    pub v: Arc<GoCell<Option<i64>>>,
}

impl box__int64 {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.v.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            v: __go_clone_0_0,
        }
    }
}


impl Default for box__int64 {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(0)));
        Self {
            v: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for box__int64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.v.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for box__int64 {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.v.lock().unwrap().as_ref().cloned() }; let __right = { other.v.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


#[derive(Debug, Clone)]
pub struct wrapper {
    pub point: Arc<GoCell<Option<point>>>,
}

impl wrapper {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.point.lock().unwrap(); Arc::new(GoCell::new((*__guard).as_ref().map(|__go_field| __go_field.__go_value_clone()))) };
        Self {
            point: __go_clone_0_0,
        }
    }
}


impl Default for wrapper {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(point::default())));
        Self {
            point: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for wrapper {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.point.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for wrapper {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.point.lock().unwrap().as_ref().cloned() }; let __right = { other.point.lock().unwrap().as_ref().cloned() }; __left == __right }
        )
    }
}


pub type hook = Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> u8 + Send + Sync>>>>;


impl point {
    pub fn never(&self, q: Arc<GoCell<Option<point>>>, n: Arc<GoCell<Option<i8>>>) -> (Arc<GoCell<Option<point>>>, bool) {
        return (
            { let __owned = q.lock().unwrap().as_ref().unwrap().__go_value_clone(); Arc::new(GoCell::new(Some(__owned))) },
            { let __tmp_x = { let __v = (*n.lock().unwrap().as_ref().unwrap()).clone(); __v }; let __tmp_y = 0 as i8; __tmp_x > __tmp_y }
        );
    }

    pub fn called(&mut self, n: Arc<GoCell<Option<i16>>>, names: Arc<GoCell<Option<Vec<String>>>>) {
        let mut names = Arc::new(GoCell::new((*names.lock().unwrap()).clone()));
        { let __target = self.x.clone(); let __rhs = { let __tmp_x = (*Arc::new(GoCell::new(Some(({ let __v = (*n.lock().unwrap().as_ref().unwrap()); __v }) as i8))).lock().unwrap().as_ref().unwrap()); let __tmp_y = (*Arc::new(GoCell::new(Some(({ let __len = (*names.lock().unwrap()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i8))).lock().unwrap().as_ref().unwrap()); __tmp_x + __tmp_y }; let mut guard = __target.lock().unwrap(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }
}

impl box__int64 {
    pub fn put(&self, v: Arc<GoCell<Option<i64>>>, n: Arc<GoCell<Option<u16>>>) -> Arc<GoCell<Option<box__int64>>> {
        Arc::new(GoCell::new(Some(box__int64 { v: Arc::new(GoCell::new(Some({ let __arg_holder = v.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() }))), ..Default::default() })))
    }
}

pub trait hookMethods {
    fn run(&self, p: Arc<GoCell<Option<point>>>, again: hook) -> u8;
}

impl hookMethods for hook {
    fn run(&self, p: Arc<GoCell<Option<point>>>, again: hook) -> u8 {
        let mut __self = { let __func_value = self.lock().unwrap().clone(); Arc::new(GoCell::new(__func_value)) };
        return { let __tmp_x = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> u8 + Send + Sync> = __self.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))
            )
        }; let __tmp_y = {
            let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> u8 + Send + Sync> = again.lock().unwrap().as_ref().unwrap().clone();
            (__f)(
                Arc::new(GoCell::new(Some({ let __arg_holder = p.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))
            )
        }; __tmp_x + __tmp_y };
    }
}

impl wrapper {
    pub fn called(&mut self, n: Arc<GoCell<Option<i16>>>, names: Arc<GoCell<Option<Vec<String>>>>) {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &mut *go_receiver_ptr_mut(&embedded) };
        embedded_ref.called(n, names)
    }

    pub fn never(&self, q: Arc<GoCell<Option<point>>>, n: Arc<GoCell<Option<i8>>>) -> (Arc<GoCell<Option<point>>>, bool) {
        // Forward to embedded type's method
        let embedded = self.point.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.never(q, n)
    }
}

pub fn t__point() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<point>()
}

pub fn t__int8() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<i8>()
}

pub fn t__bool() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<bool>()
}

pub fn t__int16() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<i16>()
}

pub fn t__slice_string() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<Vec<String>>()
}

pub fn t__int32() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<i32>()
}

pub fn t__float32() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<f32>()
}

pub fn t__array3_uint16() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<[u16; 3]>()
}

pub fn t__array4_uint16() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<[u16; 4]>()
}

pub fn t__int64() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<i64>()
}

pub fn t__uint16() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<u16>()
}

pub fn t__box_int64() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<box__int64>()
}

pub fn t__hook() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> u8 + Send + Sync>>()
}

pub fn t__uint8() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<u8>()
}

pub fn t__uint32() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<u32>()
}

pub fn t__slice_point() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<Vec<point>>()
}

pub fn t__map_point_uint32() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<BTreeMap<point, Arc<GoCell<Option<u32>>>>>()
}

pub fn t__shape() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<Box<dyn shape + Send + Sync>>()
}

pub fn t__hidden() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<Box<dyn hidden + Send + Sync>>()
}

pub fn t__both() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<Box<dyn both + Send + Sync>>()
}

pub fn t__slice_func1_1() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<Vec<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> i8 + Send + Sync>>>>>>()
}

pub fn t__ptr_point() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<point>()
}

pub fn t__array2_int8() -> Arc<GoCell<Option<reflect_Type>>> {
    reflect::type_for::<[i8; 2]>()
}

pub fn made(variadic: Arc<GoCell<Option<bool>>>, r#in: Arc<GoCell<Option<Vec<reflect_Type>>>>, out: Arc<GoCell<Option<Vec<reflect_Type>>>>) -> Arc<GoCell<Option<reflect_Type>>> {
    let mut r#in = Arc::new(GoCell::new((*r#in.lock().unwrap()).clone()));
    let mut out = Arc::new(GoCell::new((*out.lock().unwrap()).clone()));
    return reflect::func_of(r#in.clone(), out.clone(), { let __arg_holder = variadic.clone(); let __arg_guard = __arg_holder.lock().unwrap(); (*__arg_guard.as_ref().unwrap()).clone() });
}

pub fn plain(a: Arc<GoCell<Option<u32>>>, b: Arc<GoCell<Option<Vec<point>>>>) -> Arc<GoCell<Option<BTreeMap<point, Arc<GoCell<Option<u32>>>>>>> {
    let mut b = Arc::new(GoCell::new((*b.lock().unwrap()).clone()));
    return Arc::new(GoCell::new(Some(BTreeMap::<point, Arc<GoCell<Option<u32>>>>::from([({ let __seq = { let __seq_holder = b.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }, Arc::new(GoCell::new(Some({ let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }))))]))));
}

pub fn generic__string(v: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>> {
    let v_closure_clone = v.clone(); return Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<String>>>, b: Arc<GoCell<Option<String>>>| -> (Arc<GoCell<Option<String>>>, u64) {
        return ({ let __owned = v_closure_clone.lock().unwrap().as_ref().unwrap().clone(); Arc::new(GoCell::new(Some(__owned))) }, 1);
    }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>, Arc<GoCell<Option<String>>>) -> (Arc<GoCell<Option<String>>>, u64) + Send + Sync>))).clone()) as Box<dyn Any + Send + Sync>)));
}

pub fn assert__ptr_point__array2_int8(f: Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>) -> Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<[i8; 2]>>> + Send + Sync>>>> {
    Arc::new(GoCell::new(Some(({
        let val = f.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<[i8; 2]>>> + Send + Sync>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "func(*main.point) [2]int8")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "func(*main.point) [2]int8")
        }
    }))))
}

fn main() {
    go_install_panic_exit();
    let mut never = made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__point(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = t__int8(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__point().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }, { let __arg_value = (*t__bool().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }]))));
    let mut called = made(Arc::new(GoCell::new(Some(true))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__int16(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = t__slice_string(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(None)));
    let mut area = made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__int32(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__float32().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }, { let __arg_value = (*t__point().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }]))));
    let mut unseen = made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__int32(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = t__array3_uint16(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__bool().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }]))));
    let mut other = made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__array4_uint16(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(None)));
    let mut put = made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__int64(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = t__uint16(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__box_int64().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }]))));
    let mut run = made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__point(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = t__hook(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__uint8().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }]))));
    let mut whole = made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__uint32(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }, { let __v = t__slice_point(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__map_point_uint32().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }]))));

    let mut p = Arc::new(GoCell::new(Some(point { x: Arc::new(GoCell::new(Some(1 as i8))), y: Arc::new(GoCell::new(Some(2 as i8))), ..Default::default() })));
    { let __recv = p.clone(); let __recv_ptr: *mut point = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut point }; let __result = unsafe { &mut *__recv_ptr }.called(Arc::new(GoCell::new(Some(3 as i16))), Arc::new(GoCell::new(Some(vec!["a".to_string()])))); __result };
    println!("{} {}", format!("{}", {
        let __tmp_x = ({ let __v = (*never.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*{
            let __recv = {
                let __recv = { let __reflect_target = p.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("X".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Y".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int8".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(3)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int8".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(3)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                    "Never".to_string(),
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
            __result
        }.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", match never.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    println!("{} {}", format!("{}", {
        let __tmp_x = ({ let __v = (*called.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*{
            let __recv = {
                let __recv = { let __reflect_target = p.clone(); Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("main.point".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(25)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![GoReflectField { name: Arc::new(GoCell::new(Some("X".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }, GoReflectField { name: Arc::new(GoCell::new(Some("Y".to_string()))), tag: Arc::new(GoCell::new(Some(GoReflectStructTag { raw: Arc::new(GoCell::new(Some("".to_string()))) }))) }]))) }))), fields: Arc::new(GoCell::new(Some(vec![GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int8".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(3)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }, GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("int8".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(3)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: None }))) };
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                    "Called".to_string(),
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
            __result
        }.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", match called.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    let (mut m, _) = {
        let __recv = t__shape();
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
            Arc::new(GoCell::new(Some("Area".to_string()))),
        );
        __result
    };
    println!("{} {}", format!("{}", { let __tmp_x = ({ let __v = (*area.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = { let __selector_holder = (*m.lock().unwrap().as_ref().unwrap()).r#type.clone(); let __selector_guard = __selector_holder.lock().unwrap(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }; __tmp_x == __tmp_y }), format!("{}", match area.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    println!("{} {} {}", format!("{}", {
        let __tmp_x = ({ let __v = (*unseen.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*(*{
            let __recv = t__hidden();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                Arc::new(GoCell::new(Some(0))),
            );
            __result
        }.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", {
        let __tmp_x = ({ let __v = (*unseen.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*(*{
            let __recv = t__both();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                Arc::new(GoCell::new(Some(1))),
            );
            __result
        }.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", match unseen.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    println!("{} {}", format!("{}", {
        let __tmp_x = ({ let __v = (*other.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*(*{
            let __recv = t__both();
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                Arc::new(GoCell::new(Some(0))),
            );
            __result
        }.lock().unwrap().as_ref().unwrap()).r#type.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", match other.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    println!("{} {}", format!("{}", {
        let __tmp_x = ({ let __v = (*put.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*{
            let __recv = {
                let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                    0,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
            __result
        }.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", match put.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    println!("{}", format!("{}", {
        let __tmp_x = ({ let __v = (*never.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*{
            let __recv = {
                let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method_by_name(
                    "Never".to_string(),
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
            __result
        }.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }));
    println!("{} {}", format!("{}", {
        let __tmp_x = ({ let __v = (*run.lock().unwrap().as_ref().unwrap()).clone(); __v });
        let __tmp_y = (*{
            let __recv = {
                let __recv = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") })));
                let __result = (*__recv.lock().unwrap().as_ref().unwrap()).method(
                    0,
                );
                __result
            };
            let __result = (*__recv.lock().unwrap().as_ref().unwrap()).r#type();
            __result
        }.lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }), format!("{}", match run.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    println!("{} {} {}", format!("{}", format_map(&plain(
        Arc::new(GoCell::new(Some(4 as u32))),
        Arc::new(GoCell::new(Some({ let __arg_value = vec![{ let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v }]; __arg_value })))
    ))), format!("{}", { let __tmp_x = ({ let __v = (*whole.lock().unwrap().as_ref().unwrap()).clone(); __v }); let __tmp_y = (*Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("func(uint32, []main.point) map[main.point]uint32".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(19)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))).lock().unwrap().as_ref().unwrap()).clone(); __tmp_x == __tmp_y }), format!("{}", match whole.lock().unwrap().as_ref() { Some(__iface) => format!("{}", __iface), None => "<nil>".to_string() }));
    let mut fs = Arc::new(GoCell::new(Some(vec![Arc::new(GoCell::new(Some(Arc::new(move |p: Arc<GoCell<Option<point>>>| -> i8 {
        return (*(*p.lock().unwrap().as_ref().unwrap()).y.lock().unwrap().as_ref().unwrap());
    }) as Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> i8 + Send + Sync>)))])));
    println!("{} {}", format!("{}", { let __f_holder = { let __seq = { let __seq_holder = fs.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; __seq[(0) as usize].clone() }; let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> i8 + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some({ let __v = (*p.lock().unwrap().as_ref().unwrap()).__go_value_clone(); __v })))) }), format!("{}", {
        let __tmp_x = (*t__slice_func1_1().lock().unwrap().as_ref().unwrap()).clone();
        let __tmp_y = (*reflect::slice_of(made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__point(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__int8().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }]))))).lock().unwrap().as_ref().unwrap()).clone();
        __tmp_x == __tmp_y
    }));

    let mut swap = {
        let __recv = reflect::make_func(made(Arc::new(GoCell::new(Some(false))), Arc::new(GoCell::new(Some({ let __arg_value = Vec::<reflect_Type>::from([{ let __v = t__ptr_point(); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }]); __arg_value }))), Arc::new(GoCell::new(Some(vec![{ let __arg_value = (*t__array2_int8().lock().unwrap().as_ref().unwrap()).clone(); __arg_value }])))), Arc::new(GoCell::new(Some(Arc::new(move |r#in: Arc<GoCell<Option<Vec<reflect_Value>>>>| -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        let mut r#in = Arc::new(GoCell::new((*r#in.lock().unwrap()).clone()));
        let mut at = ({
        let val = {
            let __recv = {
                let __seq = { let __seq_holder = r#in.clone(); let __seq_guard = __seq_holder.lock().unwrap(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned };
                __seq[(0) as usize].clone()
            };
            let __result = __recv.interface();
            __result
        }.clone();
        let guard = val.lock().unwrap();
        if let Some(ref any_val) = *guard {
            any_val.downcast_ref::<Arc<GoCell<Option<point>>>>().unwrap_or_else(|| panic!("interface conversion: {} is {}, not {}", "interface {}", __go_type_name(&**any_val), "*main.point")).clone()
        } else {
            panic!("interface conversion: {} is nil, not {}", "interface {}", "*main.point")
        }
    }).clone();
        return Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<reflect_Value>>>>) -> Arc<GoCell<Option<Vec<reflect_Value>>>> + Send + Sync>))));
        let __result = (*__recv.lock().unwrap().as_ref().unwrap()).interface();
        __result
    };
    println!("{}", format!("{}", format_slice(&{ let __f_holder = assert__ptr_point__array2_int8(go_any_handle_copy(&swap)); let __f: Arc<dyn Fn(Arc<GoCell<Option<point>>>) -> Arc<GoCell<Option<[i8; 2]>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(p.clone()) })));

    let mut f = reflect::make_func(whole.clone(), Arc::new(GoCell::new(Some(Arc::new(move |r#in: Arc<GoCell<Option<Vec<reflect_Value>>>>| -> Arc<GoCell<Option<Vec<reflect_Value>>>> {
        let mut r#in = Arc::new(GoCell::new((*r#in.lock().unwrap()).clone()));
        return Arc::new(GoCell::new(Some(vec![{ let __v = Arc::new(GoCell::new(Some(GoReflectValue { typ: Arc::new(GoCell::new(Some(GoReflectType { name: Arc::new(GoCell::new(Some("".to_string()))), kind: Arc::new(GoCell::new(Some(reflect_Kind(0)))), elem: Arc::new(GoCell::new(None::<Box<GoReflectType>>)), fields: Arc::new(GoCell::new(Some(vec![]))) }))), fields: Arc::new(GoCell::new(Some(vec![]))), bool_getter: Arc::new(GoCell::new(None)), bool_setter: Arc::new(GoCell::new(None)), unsupported: Some("reflect.ValueOf requires statically known pointer-to-struct type") }))); let __owned = (*__v.lock().unwrap().as_ref().unwrap()).clone(); __owned }])));
    }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<reflect_Value>>>>) -> Arc<GoCell<Option<Vec<reflect_Value>>>> + Send + Sync>))));
    let mut call = ({ let val = (*f.lock().unwrap().as_ref().unwrap()).interface().clone(); let guard = val.lock().unwrap(); if let Some(ref any_val) = *guard { any_val.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<u32>>>, Arc<GoCell<Option<Vec<point>>>>) -> Arc<GoCell<Option<BTreeMap<point, Arc<GoCell<Option<u32>>>>>>> + Send + Sync>>>>>().expect("type assertion failed").clone() } else { panic!("type assertion on nil interface") } });
    let mut call = Arc::new(GoCell::new(GoFuncValue::go_func_value(&call)));
    println!("{}", format!("{}", format_map(&{
        let __f: Arc<dyn Fn(Arc<GoCell<Option<u32>>>, Arc<GoCell<Option<Vec<point>>>>) -> Arc<GoCell<Option<BTreeMap<point, Arc<GoCell<Option<u32>>>>>>> + Send + Sync> = call.lock().unwrap().as_ref().unwrap().clone();
        (__f)(
            Arc::new(GoCell::new(Some(7 as u32))),
            Arc::new(GoCell::new(None))
        )
    })));
    print!("{}\n", { let __type_name = match (generic__string(Arc::new(GoCell::new(Some("x".to_string()))))).lock().unwrap().as_ref() { Some(__any_value) => __go_type_name(&**__any_value), None => "<nil>" }; __type_name });
    println!("{}", format!("{}", (*{ let __f_holder = Arc::new(GoCell::new(Some(Arc::new(move |a: Arc<GoCell<Option<i8>>>, b: Arc<GoCell<Option<u64>>>| -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some(format!("{} {}", format!("{}", { let __v = (*a.lock().unwrap().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*b.lock().unwrap().as_ref().unwrap()).clone(); __v })))))
    }) as Arc<dyn Fn(Arc<GoCell<Option<i8>>>, Arc<GoCell<Option<u64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>))); let __f: Arc<dyn Fn(Arc<GoCell<Option<i8>>>, Arc<GoCell<Option<u64>>>) -> Arc<GoCell<Option<String>>> + Send + Sync> = __f_holder.lock().unwrap().as_ref().unwrap().clone(); (__f)(Arc::new(GoCell::new(Some(1 as i8))), Arc::new(GoCell::new(Some(2 as u64)))) }.lock().unwrap().as_ref().unwrap())));
}