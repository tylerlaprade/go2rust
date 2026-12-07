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
use std::rc::{Rc};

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
    pub fn from_array_arc_cell<const N: usize>(__cell: &std::sync::Arc<std::sync::Mutex<Option<[T; N]>>>, __lo: usize, __hi: usize, __max: usize) -> Self {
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

impl<T> GoSliceHeader<T> for std::sync::Arc<std::sync::Mutex<Option<GoSlice<T>>>> {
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

fn format_slice<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[T]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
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

fn format_slice_wrapped<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.borrow();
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
    static __GO_RECOVER_PAYLOAD: RefCell<Option<Box<dyn Any + Send>>> = RefCell::new(None);
    // The value a panic of anything but a string was raised with, which is
    // not Send and so can't be the panic's payload: the payload is its
    // text, and recover() gives back the value itself.
    static __GO_PANIC_VALUE: RefCell<Option<(String, Box<dyn Any>)>> = RefCell::new(None);
}

fn go_panic_value(__value: Box<dyn Any>, __text: String) -> ! {
    __GO_PANIC_VALUE.with(|slot| *slot.borrow_mut() = Some((__text.clone(), __value)));
    std::panic::panic_any(__text)
}

fn go_recover() -> Rc<RefCell<Option<Box<dyn Any>>>> {
    let __payload = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take());
    Rc::new(RefCell::new(__payload.map(|__payload| {
        // A value raised with go_panic_value comes back as itself.
        if let Some((__text, __value)) = __GO_PANIC_VALUE.with(|slot| slot.borrow_mut().take()) {
            let __raised = __payload.downcast_ref::<String>().map(|__payload| *__payload == __text).unwrap_or(false)
                || __payload.downcast_ref::<GoRuntimeError>().map(|__payload| __payload.0 == __text).unwrap_or(false);
            if __raised {
                return __value;
            }
        }
        // A runtime error is recovered as an error value, as Go's runtime.Error.
        match __payload.downcast::<GoRuntimeError>() {
            Ok(__err) => Box::new(Rc::new(RefCell::new(Some(Rc::new(*__err) as Rc<dyn std::error::Error>)))) as Box<dyn Any>,
            Err(__payload) => __payload as Box<dyn Any>,
        }
    })))
}

fn go_store_panic_payload(mut __payload: Box<dyn Any + Send>) {
    // A payload raised again by go_resume_unrecovered_panic arrives boxed
    // once more.
    loop {
        match __payload.downcast::<Box<dyn Any + Send>>() {
            Ok(__inner) => __payload = *__inner,
            Err(__outer) => {
                __payload = __outer;
                break;
            }
        }
    }
    let __payload: Box<dyn Any + Send> = match __payload.downcast::<&'static str>() {
        Ok(__text) => go_runtime_error_payload(go_runtime_error_text(__text.to_string())),
        Err(__payload) => match __payload.downcast::<String>() {
            Ok(__text) => go_runtime_error_payload(go_runtime_error_text_of_string(*__text)),
            Err(__payload) => __payload,
        },
    };
    __GO_RECOVER_PAYLOAD.with(|slot| *slot.borrow_mut() = Some(__payload));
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

fn go_take_panic_payload() -> Option<Box<dyn Any + Send>> {
    __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take())
}

fn go_resume_unrecovered_panic(__outer: Option<Box<dyn Any + Send>>) {
    if let Some(__payload) = __GO_RECOVER_PAYLOAD.with(|slot| slot.borrow_mut().take()) {
        match __payload.downcast::<String>() {
            Ok(__text) => std::panic::panic_any(*__text),
            // panic_any, not resume_unwind: the panic hook must see a panic
            // that nothing recovers, to end the program as Go does.
            Err(__payload) => match __payload.downcast::<GoRuntimeError>() {
                Ok(__err) => std::panic::panic_any(__err.0),
                Err(__payload) => std::panic::panic_any(__payload),
            },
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
    if let Some(__err) = __payload.downcast_ref::<std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>>>>() {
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

/// Inner and Outer have the same method: Outer lists Inner's M again.
pub trait Inner: std::fmt::Display + Any {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool;
    fn m(&self) -> i64;
}

impl Clone for Box<dyn Inner> {
    fn clone(&self) -> Self {
        Inner::__go_clone_box_inner(self.as_ref())
    }
}

pub trait Outer: Inner + std::fmt::Display + Any {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer>;
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool;
}

impl Clone for Box<dyn Outer> {
    fn clone(&self) -> Self {
        Outer::__go_clone_box_outer(self.as_ref())
    }
}

impl Inner for Box<dyn Outer> {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new((*self).clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        Inner::__go_eq_inner(&(**self), other)
    }
    fn m(&self) -> i64 {
        (**self).m()
    }
}

/// Wide has M without embedding either, so it is adapted to both.
pub trait Wide: std::fmt::Display + Any {
    fn __go_clone_box_wide(&self) -> Box<dyn Wide>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_wide(&self, other: &dyn Wide) -> bool;
    fn m(&self) -> i64;
    fn n(&self) -> i64;
}

impl Clone for Box<dyn Wide> {
    fn clone(&self) -> Self {
        Wide::__go_clone_box_wide(self.as_ref())
    }
}

#[derive(Clone)]
pub struct WideAsInner(pub Box<dyn Wide>);

impl std::fmt::Display for WideAsInner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Inner for WideAsInner {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new((*self).clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Wide>>()) {
            return (*self.0).__go_eq_wide(__other.as_ref());
        }
        if Inner::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Inner from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_inner(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn m(&self) -> i64 {
        (*self.0).m()
    }
}

#[derive(Clone)]
pub struct WideAsOuter(pub Box<dyn Wide>);

impl std::fmt::Display for WideAsOuter {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Outer for WideAsOuter {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new((*self).clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Wide>>()) {
            return (*self.0).__go_eq_wide(__other.as_ref());
        }
        if Inner::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Outer from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_outer(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
}

impl Inner for WideAsOuter {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new((*self).clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Wide>>()) {
            return (*self.0).__go_eq_wide(__other.as_ref());
        }
        if Inner::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Inner from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_inner(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn m(&self) -> i64 {
        (*self.0).m()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct v {
    pub n: Rc<RefCell<Option<i64>>>,
}

impl v {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for v {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for v {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


/// Joined embeds two interfaces, and Both has their methods without
/// embedding them.
pub trait A: std::fmt::Display + Any {
    fn __go_clone_box_a(&self) -> Box<dyn A>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_a(&self, other: &dyn A) -> bool;
    fn fa(&self) -> i64;
}

impl Clone for Box<dyn A> {
    fn clone(&self) -> Self {
        A::__go_clone_box_a(self.as_ref())
    }
}

pub trait B: std::fmt::Display + Any {
    fn __go_clone_box_b(&self) -> Box<dyn B>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_b(&self, other: &dyn B) -> bool;
    fn fb(&self) -> i64;
}

impl Clone for Box<dyn B> {
    fn clone(&self) -> Self {
        B::__go_clone_box_b(self.as_ref())
    }
}

pub trait Joined: A + B + std::fmt::Display + Any {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined>;
    fn __go_eq_joined(&self, other: &dyn Joined) -> bool;
}

impl Clone for Box<dyn Joined> {
    fn clone(&self) -> Self {
        Joined::__go_clone_box_joined(self.as_ref())
    }
}

impl A for Box<dyn Joined> {
    fn __go_clone_box_a(&self) -> Box<dyn A> {
        Box::new((*self).clone()) as Box<dyn A>
    }
    fn __go_as_any(&self) -> &dyn Any {
        A::__go_as_any(&**self)
    }
    fn __go_eq_a(&self, other: &dyn A) -> bool {
        A::__go_eq_a(&(**self), other)
    }
    fn fa(&self) -> i64 {
        (**self).fa()
    }
}

impl B for Box<dyn Joined> {
    fn __go_clone_box_b(&self) -> Box<dyn B> {
        Box::new((*self).clone()) as Box<dyn B>
    }
    fn __go_as_any(&self) -> &dyn Any {
        A::__go_as_any(&**self)
    }
    fn __go_eq_b(&self, other: &dyn B) -> bool {
        B::__go_eq_b(&(**self), other)
    }
    fn fb(&self) -> i64 {
        (**self).fb()
    }
}

pub trait Both: std::fmt::Display + Any {
    fn __go_clone_box_both(&self) -> Box<dyn Both>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_both(&self, other: &dyn Both) -> bool;
    fn fa(&self) -> i64;
    fn fb(&self) -> i64;
    fn w(&self) -> i64;
}

impl Clone for Box<dyn Both> {
    fn clone(&self) -> Self {
        Both::__go_clone_box_both(self.as_ref())
    }
}

#[derive(Clone)]
pub struct BothAsA(pub Box<dyn Both>);

impl std::fmt::Display for BothAsA {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl A for BothAsA {
    fn __go_clone_box_a(&self) -> Box<dyn A> {
        Box::new((*self).clone()) as Box<dyn A>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_a(&self, other: &dyn A) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if A::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to A from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_a(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fa(&self) -> i64 {
        (*self.0).fa()
    }
}

#[derive(Clone)]
pub struct BothAsB(pub Box<dyn Both>);

impl std::fmt::Display for BothAsB {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl B for BothAsB {
    fn __go_clone_box_b(&self) -> Box<dyn B> {
        Box::new((*self).clone()) as Box<dyn B>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_b(&self, other: &dyn B) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if B::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to B from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_b(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fb(&self) -> i64 {
        (*self.0).fb()
    }
}

#[derive(Clone)]
pub struct BothAsJoined(pub Box<dyn Both>);

impl std::fmt::Display for BothAsJoined {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Joined for BothAsJoined {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined> {
        Box::new((*self).clone()) as Box<dyn Joined>
    }
    fn __go_eq_joined(&self, other: &dyn Joined) -> bool {
        if let Some(__other) = A::__go_adapted(other).and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if A::__go_as_any(self).type_id() != A::__go_as_any(other).type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to Joined from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_joined(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
}

impl A for BothAsJoined {
    fn __go_clone_box_a(&self) -> Box<dyn A> {
        Box::new((*self).clone()) as Box<dyn A>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_a(&self, other: &dyn A) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if A::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to A from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_a(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fa(&self) -> i64 {
        (*self.0).fa()
    }
}

impl B for BothAsJoined {
    fn __go_clone_box_b(&self) -> Box<dyn B> {
        Box::new((*self).clone()) as Box<dyn B>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (*self.0).__go_as_any()
    }
    fn __go_adapted(&self) -> Option<&dyn Any> {
        Some(&self.0)
    }
    fn __go_eq_b(&self, other: &dyn B) -> bool {
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Both>>()) {
            return (*self.0).__go_eq_both(__other.as_ref());
        }
        if B::__go_as_any(self).type_id() != other.__go_as_any().type_id() {
            return false;
        }
        thread_local! { static COMPARING: std::cell::RefCell<Vec<(usize, usize)>> = std::cell::RefCell::new(Vec::new()); }
        let __pair = (self as *const Self as *const () as usize, std::ptr::addr_of!(*other) as *const () as usize);
        if COMPARING.with(|__comparing| { let __comparing = __comparing.borrow(); __comparing.contains(&__pair) || __comparing.contains(&(__pair.1, __pair.0)) }) {
            panic!("interface equality between values adapted to B from two other interfaces");
        }
        COMPARING.with(|__comparing| __comparing.borrow_mut().push(__pair));
        let __eq = other.__go_eq_b(self);
        COMPARING.with(|__comparing| { __comparing.borrow_mut().pop(); });
        __eq
    }
    fn fb(&self) -> i64 {
        (*self.0).fb()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct j {
    pub n: Rc<RefCell<Option<i64>>>,
}

impl j {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for j {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for j {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


#[derive(Clone, Default)]
pub struct holder {
    pub o: Rc<RefCell<Option<Box<dyn Outer>>>>,
}

impl holder {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.o.clone();
        Self {
            o: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for holder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.o.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}
impl PartialEq for holder {
    fn eq(&self, other: &Self) -> bool {
        (
            { let __left = { self.o.borrow().clone() }; let __right = { other.o.borrow().clone() }; match (__left.as_ref(), __right.as_ref()) { (Some(__left), Some(__right)) => __left.as_ref().__go_eq_outer(__right.as_ref()), (None, None) => true, _ => false } }
        )
    }
}


/// u holds a slice, so comparing two of its values panics.
#[derive(Debug, Clone, Default)]
pub struct u {
    pub s: Rc<RefCell<Option<Vec<i64>>>>,
}

impl u {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.s.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            s: __go_clone_0_0,
        }
    }
}

impl std::fmt::Display for u {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.s));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl v {
    pub fn m(&self) -> i64 {
        return (*self.n.borrow().as_ref().unwrap());
    }

    pub fn n(&self) -> i64 {
        return (*self.n.borrow().as_ref().unwrap()) * 2;
    }
}

impl Inner for v {
    fn m(&self) -> i64 {
        v::m(self)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new(self.clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<v>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct vPtr(pub Rc<RefCell<Option<v>>>);

impl std::fmt::Display for vPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Inner for vPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::m(__recv)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new(self.clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<vPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Outer for v {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new(self.clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<v>() {
            self == __other
        } else {
            false
        }
    }
}

impl Outer for vPtr {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new(self.clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<vPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Wide for v {
    fn m(&self) -> i64 {
        v::m(self)
    }
    fn n(&self) -> i64 {
        v::n(self)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide> {
        Box::new(self.clone()) as Box<dyn Wide>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wide(&self, other: &dyn Wide) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<v>() {
            self == __other
        } else {
            false
        }
    }
}

impl Wide for vPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::m(__recv)
    }
    fn n(&self) -> i64 {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::n(__recv)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide> {
        Box::new(self.clone()) as Box<dyn Wide>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_wide(&self, other: &dyn Wide) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<vPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl j {
    pub fn fa(&self) -> i64 {
        return (*self.n.borrow().as_ref().unwrap());
    }

    pub fn fb(&self) -> i64 {
        return (*self.n.borrow().as_ref().unwrap()) + 1;
    }

    pub fn w(&self) -> i64 {
        0
    }
}

impl A for j {
    fn fa(&self) -> i64 {
        j::fa(self)
    }
    fn __go_clone_box_a(&self) -> Box<dyn A> {
        Box::new(self.clone()) as Box<dyn A>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_a(&self, other: &dyn A) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct jPtr(pub Rc<RefCell<Option<j>>>);

impl std::fmt::Display for jPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl A for jPtr {
    fn fa(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fa(__recv)
    }
    fn __go_clone_box_a(&self) -> Box<dyn A> {
        Box::new(self.clone()) as Box<dyn A>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_a(&self, other: &dyn A) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<jPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl B for j {
    fn fb(&self) -> i64 {
        j::fb(self)
    }
    fn __go_clone_box_b(&self) -> Box<dyn B> {
        Box::new(self.clone()) as Box<dyn B>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_b(&self, other: &dyn B) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

impl B for jPtr {
    fn fb(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fb(__recv)
    }
    fn __go_clone_box_b(&self) -> Box<dyn B> {
        Box::new(self.clone()) as Box<dyn B>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_b(&self, other: &dyn B) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<jPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Both for j {
    fn fa(&self) -> i64 {
        j::fa(self)
    }
    fn fb(&self) -> i64 {
        j::fb(self)
    }
    fn w(&self) -> i64 {
        j::w(self)
    }
    fn __go_clone_box_both(&self) -> Box<dyn Both> {
        Box::new(self.clone()) as Box<dyn Both>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_both(&self, other: &dyn Both) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

impl Both for jPtr {
    fn fa(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fa(__recv)
    }
    fn fb(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::fb(__recv)
    }
    fn w(&self) -> i64 {
        let __recv_ptr: *const j = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const j };
        let __recv = unsafe { &*__recv_ptr };
        j::w(__recv)
    }
    fn __go_clone_box_both(&self) -> Box<dyn Both> {
        Box::new(self.clone()) as Box<dyn Both>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_both(&self, other: &dyn Both) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<jPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Joined for j {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined> {
        Box::new(self.clone()) as Box<dyn Joined>
    }
    fn __go_eq_joined(&self, other: &dyn Joined) -> bool {
        if let Some(__other) = A::__go_as_any(other).downcast_ref::<j>() {
            self == __other
        } else {
            false
        }
    }
}

impl Joined for jPtr {
    fn __go_clone_box_joined(&self) -> Box<dyn Joined> {
        Box::new(self.clone()) as Box<dyn Joined>
    }
    fn __go_eq_joined(&self, other: &dyn Joined) -> bool {
        if let Some(__other) = A::__go_as_any(other).downcast_ref::<jPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl u {
    pub fn m(&self) -> i64 {
        ({ let __len_target = { let __field = self.s.clone(); __field }; let __len_guard = __len_target.borrow(); __len_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) }) as i64
    }

    pub fn n(&self) -> i64 {
        0
    }
}

impl Inner for u {
    fn m(&self) -> i64 {
        u::m(self)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new(self.clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u>() {
            panic!("interface comparison with uncomparable dynamic type")
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct uPtr(pub Rc<RefCell<Option<u>>>);

impl std::fmt::Display for uPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Inner for uPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const u = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const u };
        let __recv = unsafe { &*__recv_ptr };
        u::m(__recv)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new(self.clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<uPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Outer for u {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new(self.clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u>() {
            panic!("interface comparison with uncomparable dynamic type")
        } else {
            false
        }
    }
}

impl Outer for uPtr {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new(self.clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<uPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Wide for u {
    fn m(&self) -> i64 {
        u::m(self)
    }
    fn n(&self) -> i64 {
        u::n(self)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide> {
        Box::new(self.clone()) as Box<dyn Wide>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_wide(&self, other: &dyn Wide) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u>() {
            panic!("interface comparison with uncomparable dynamic type")
        } else {
            false
        }
    }
}

impl Wide for uPtr {
    fn m(&self) -> i64 {
        let __recv_ptr: *const u = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const u };
        let __recv = unsafe { &*__recv_ptr };
        u::m(__recv)
    }
    fn n(&self) -> i64 {
        let __recv_ptr: *const u = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const u };
        let __recv = unsafe { &*__recv_ptr };
        u::n(__recv)
    }
    fn __go_clone_box_wide(&self) -> Box<dyn Wide> {
        Box::new(self.clone()) as Box<dyn Wide>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_wide(&self, other: &dyn Wide) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<uPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn compare_uncomparable(w: Rc<RefCell<Option<Box<dyn Wide>>>>) -> (bool, bool) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut eq: Rc<RefCell<Option<bool>>> = Rc::new(RefCell::new(Some(false)));
    let mut panicked: Rc<RefCell<Option<bool>>> = Rc::new(RefCell::new(Some(false)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut panicked_defer_captured = panicked.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        let mut panicked_defer_captured = panicked_defer_captured.clone();
        { let new_val = !{ let __nil_result = (*go_recover().borrow()).as_ref().map_or(true, |__any| (**__any).is::<GoNilAny>()); __nil_result }; *panicked_defer_captured.borrow_mut() = Some(new_val); };
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        let mut a: Rc<RefCell<Option<Box<dyn Inner>>>> = { let __inner: Option<Box<dyn Inner>> = (*w.borrow()).clone().map(|__v| -> Box<dyn Inner> { Box::new(WideAsInner(__v)) as Box<dyn Inner> }); Rc::new(RefCell::new(__inner)) };
        let mut b: Rc<RefCell<Option<Box<dyn Inner>>>> = { let __inner: Option<Box<dyn Inner>> = (*w.borrow()).clone().map(|__v| -> Box<dyn Inner> { Box::new(WideAsInner(__v)) as Box<dyn Inner> }); Rc::new(RefCell::new(__inner)) };
        {
        { let new_val = { let __left_value = { let __holder = a.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Inner> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = b.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Inner> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }; *eq.borrow_mut() = Some(new_val); };;
        { let new_val = false; *panicked.borrow_mut() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*eq.borrow().as_ref().unwrap()), (*panicked.borrow().as_ref().unwrap()));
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
            ((*eq.borrow().as_ref().unwrap()), (*panicked.borrow().as_ref().unwrap()))
        }
    }
}

fn main() {
    go_install_panic_exit();
    let mut w: Rc<RefCell<Option<Box<dyn Wide>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Wide>)));
    let mut o: Rc<RefCell<Option<Box<dyn Outer>>>> = { let __inner: Option<Box<dyn Outer>> = (*w.borrow()).clone().map(|__v| -> Box<dyn Outer> { Box::new(WideAsOuter(__v)) as Box<dyn Outer> }); Rc::new(RefCell::new(__inner)) };
    let mut i: Rc<RefCell<Option<Box<dyn Inner>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Inner>)));
    let mut o2: Rc<RefCell<Option<Box<dyn Outer>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Outer>)));
    { let __go_print_arg_1 = { let __recv = (*o.borrow().as_ref().unwrap()).clone(); let __result = __recv.m(); __result }; let __go_print_arg_2 = { let __recv = (*o2.borrow().as_ref().unwrap()).clone(); let __result = __recv.m(); __result }; let __go_print_value = println!("{} {} {} {} {} {}", format!("{}", { let __narrow_holder = o.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = o.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = o2.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = o2.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; !__eq }), format!("{}", __go_print_arg_1), format!("{}", __go_print_arg_2)); __go_print_value };

    let mut both: Rc<RefCell<Option<Box<dyn Both>>>> = Rc::new(RefCell::new(Some(Box::new(j { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Both>)));
    let mut jw: Rc<RefCell<Option<Box<dyn Joined>>>> = { let __inner: Option<Box<dyn Joined>> = (*both.borrow()).clone().map(|__v| -> Box<dyn Joined> { Box::new(BothAsJoined(__v)) as Box<dyn Joined> }); Rc::new(RefCell::new(__inner)) };
    let mut jv: Rc<RefCell<Option<Box<dyn Joined>>>> = Rc::new(RefCell::new(Some(Box::new(j { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Joined>)));
    let mut jx: Rc<RefCell<Option<Box<dyn Joined>>>> = Rc::new(RefCell::new(Some(Box::new(j { n: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Joined>)));
    println!("{} {} {} {} {}", format!("{}", { let __left_value = { let __holder = jw.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Joined> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = jv.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Joined> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_joined(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = jv.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Joined> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = jw.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Joined> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_joined(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = jw.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Joined> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = jx.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Joined> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_joined(__right), _ => false }; __eq }), format!("{}", { let __recv = (*jw.borrow().as_ref().unwrap()).clone(); let __result = __recv.fa(); __result }), format!("{}", { let __recv = (*jw.borrow().as_ref().unwrap()).clone(); let __result = __recv.fb(); __result }));

    let mut p = o.clone();
    let mut q = i.clone();
    println!("{} {} {} {}", format!("{}", { let __narrow_holder = p.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = p.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = p.clone(); let __wide_holder = q.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = q.clone(); let __narrow_holder = o2.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; !__eq }));
    { let __iface_handle = o2.clone(); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *o.borrow_mut() = __iface_value; };
    println!("{} {}", format!("{}", { let __narrow_holder = p.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = p.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Outer> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = o2.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Outer> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_outer(__right), _ => false }; __eq }));
    let mut h = Rc::new(RefCell::new(Some(holder { o: Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Outer>))), ..Default::default() })));
    let mut r = (*h.borrow().as_ref().unwrap()).o.clone();
    println!("{} {} {}", format!("{}", { let __left_value = { let __holder = r.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Outer> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = o2.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Outer> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_outer(__right), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = r.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = r.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Outer> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = p.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Outer> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_outer(__right), _ => false }; !__eq }));

    let (mut __go_mv_1_0, mut __go_mv_1_1) = compare_uncomparable(Rc::new(RefCell::new(Some(Box::new(u { s: Default::default() }) as Box<dyn Wide>))));
    println!("{} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1));
}