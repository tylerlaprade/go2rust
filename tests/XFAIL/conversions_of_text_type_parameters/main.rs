#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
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

#[derive(Debug)]
pub struct name_(pub Rc<RefCell<Option<String>>>);

impl Clone for name_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        name_(Rc::new(RefCell::new(__value)))
    }
}

impl Default for name_ {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for name_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for name_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for name_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for name_ {}

impl Ord for name_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for name_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for name_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.borrow().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for name_ {
    type Output = name_;
    fn add(self, other: Self) -> name_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other.0.borrow().as_ref().unwrap());
        name_(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for name_ {
    type Output = name_;
    fn add(self, other: String) -> name_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        name_(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for name_ {
    type Output = name_;
    fn add(self, other: &str) -> name_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        name_(Rc::new(RefCell::new(Some(__joined))))
    }
}


#[derive(Debug, Clone, Default)]
pub struct runes(pub Rc<RefCell<Option<Vec<i32>>>>);

impl Display for runes {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone, Default)]
pub struct octets(pub Rc<RefCell<Option<Vec<u8>>>>);

impl Display for octets {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub fn contains__string(r: Rc<RefCell<Option<i32>>>, s: Rc<RefCell<Option<String>>>) -> bool {
    { let __range_holder = Rc::new(RefCell::new(Some(((*s.borrow().as_ref().unwrap())).chars().map(|c| c as i32).collect::<Vec<_>>()))).clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter().copied() {
        if c == (*r.borrow().as_ref().unwrap()) {
        return true;
    }
    } }
    false
}

pub fn contains__slice_rune(r: Rc<RefCell<Option<i32>>>, s: Rc<RefCell<Option<Vec<i32>>>>) -> bool {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __range_holder = Rc::new(RefCell::new(Some(((*s.borrow().as_ref().unwrap())).chars().map(|c| c as i32).collect::<Vec<_>>()))).clone(); let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__range_guard); for c in __range_values.iter().copied() {
        if c == (*r.borrow().as_ref().unwrap()) {
        return true;
    }
    } }
    false
}

pub fn upper_first__string(s: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    let mut rs = Rc::new(RefCell::new(Some(((*s.borrow().as_ref().unwrap())).chars().map(|c| c as i32).collect::<Vec<_>>())));
    { let __idx = (0) as usize; let __rhs = (('a' as i32) - ('A' as i32)) as i32; let mut __seq_guard = rs.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] - __rhs; };
    return Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = rs.clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", " from ".to_string()));
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some((*s.borrow().as_ref().unwrap()).to_string()))).borrow().as_ref().unwrap())));
        __s
    })));
}

pub fn upper_first__name(s: Rc<RefCell<Option<name_>>>) -> Rc<RefCell<Option<String>>> {
    let mut rs = Rc::new(RefCell::new(Some(((*(*s.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()).chars().map(|c| c as i32).collect::<Vec<_>>())));
    { let __idx = (0) as usize; let __rhs = (('a' as i32) - ('A' as i32)) as i32; let mut __seq_guard = rs.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] - __rhs; };
    return Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = rs.clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", " from ".to_string()));
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some((*(*s.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()))).borrow().as_ref().unwrap())));
        __s
    })));
}

pub fn upper_first__runes(s: Rc<RefCell<Option<runes>>>) -> Rc<RefCell<Option<String>>> {
    let mut rs = { let __slice_header = GoSliceHeader::go_slice_header(&({ let __named_slice = s.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })); Rc::new(RefCell::new(__slice_header)) };
    { let __idx = (0) as usize; let __rhs = (('a' as i32) - ('A' as i32)) as i32; let mut __seq_guard = rs.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] - __rhs; };
    return Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = rs.clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", " from ".to_string()));
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = { let __named_slice = s.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())));
        __s
    })));
}

pub fn from_runes__string(rs: Rc<RefCell<Option<Vec<i32>>>>) -> Rc<RefCell<Option<String>>> {
    let mut rs = Rc::new(RefCell::new((*rs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new(Some({ let __rune_slice_holder = rs.clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } })));
    { let __idx = (0) as usize; let __rhs = ('#' as i32); (*rs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return { let __owned = t.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };
}

pub fn from_runes__name(rs: Rc<RefCell<Option<Vec<i32>>>>) -> Rc<RefCell<Option<name_>>> {
    let mut rs = Rc::new(RefCell::new((*rs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some({ let __rune_slice_holder = rs.clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } })))))));
    { let __idx = (0) as usize; let __rhs = ('#' as i32); (*rs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return { let __owned = t.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };
}

pub fn from_runes__slice_rune(rs: Rc<RefCell<Option<Vec<i32>>>>) -> Rc<RefCell<Option<Vec<i32>>>> {
    let mut rs = Rc::new(RefCell::new((*rs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new(Some(((*rs.borrow().as_ref().unwrap())).chars().map(|c| c as i32).collect::<Vec<_>>())));
    { let __idx = (0) as usize; let __rhs = ('#' as i32); (*rs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return t.clone();
}

pub fn from_runes__runes(rs: Rc<RefCell<Option<Vec<i32>>>>) -> Rc<RefCell<Option<runes>>> {
    let mut rs = Rc::new(RefCell::new((*rs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new(Some(runes({ let __slice_header = GoSliceHeader::go_slice_header(&(rs.clone())); Rc::new(RefCell::new(__slice_header)) }))));
    { let __idx = (0) as usize; let __rhs = ('#' as i32); (*rs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return t.clone();
}

pub fn from_string__name(s: Rc<RefCell<Option<String>>>) -> (Rc<RefCell<Option<name_>>>, i64) {
    let mut t = Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some((*s.borrow().as_ref().unwrap()).clone())))))));
    return ({ let __owned = t.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }, { let __arg_value = ((*(*t.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()).len() as i64; __arg_value });
}

pub fn from_string__runes(s: Rc<RefCell<Option<String>>>) -> (Rc<RefCell<Option<runes>>>, i64) {
    let mut t = Rc::new(RefCell::new(Some(runes(Rc::new(RefCell::new(Some(((*s.borrow().as_ref().unwrap())).chars().map(|c| c as i32).collect::<Vec<_>>())))))));
    return (t.clone(), { let __arg_value = { let __slice_holder = { let __named_slice = t.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.len()).unwrap_or(0) } as i64; __arg_value });
}

pub fn dash_first__string(s: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    let mut bs = Rc::new(RefCell::new(Some(((*s.borrow().as_ref().unwrap())).as_bytes().to_go_slice())));
    { let __idx = (0) as usize; let __rhs = ('-' as u8) as u8; (*bs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((bs.borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", " from ".to_string()));
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some((*s.borrow().as_ref().unwrap()).to_string()))).borrow().as_ref().unwrap())));
        __s
    })));
}

pub fn dash_first__name(s: Rc<RefCell<Option<name_>>>) -> Rc<RefCell<Option<String>>> {
    let mut bs = Rc::new(RefCell::new(Some(((*(*s.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()).as_bytes().to_go_slice())));
    { let __idx = (0) as usize; let __rhs = ('-' as u8) as u8; (*bs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((bs.borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", " from ".to_string()));
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some((*(*s.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()))).borrow().as_ref().unwrap())));
        __s
    })));
}

pub fn dash_first__octets(s: Rc<RefCell<Option<octets>>>) -> Rc<RefCell<Option<String>>> {
    let mut bs = { let __slice_header = GoSliceHeader::go_slice_header(&({ let __named_slice = s.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })); Rc::new(RefCell::new(__slice_header)) };
    { let __idx = (0) as usize; let __rhs = ('-' as u8) as u8; (*bs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return Rc::new(RefCell::new(Some({
        let mut __s = String::new();
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((bs.borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())));
        __s.push_str(&format!("{}", " from ".to_string()));
        __s.push_str(&format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from({ let __bytes = { let __named_slice = s.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __bytes_guard = __bytes.borrow(); let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value })).unwrap()))).borrow().as_ref().unwrap())));
        __s
    })));
}

pub fn from_bytes__string(bs: Rc<RefCell<Option<Vec<u8>>>>) -> Rc<RefCell<Option<String>>> {
    let mut bs = Rc::new(RefCell::new((*bs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((bs.borrow().as_ref().cloned().unwrap_or_default()))).unwrap())));
    { let __idx = (0) as usize; let __rhs = ('#' as u8) as u8; (*bs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return { let __owned = t.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };
}

pub fn from_bytes__name(bs: Rc<RefCell<Option<Vec<u8>>>>) -> Rc<RefCell<Option<name_>>> {
    let mut bs = Rc::new(RefCell::new((*bs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((bs.borrow().as_ref().cloned().unwrap_or_default()))).unwrap())))))));
    { let __idx = (0) as usize; let __rhs = ('#' as u8) as u8; (*bs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return { let __owned = t.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) };
}

pub fn from_bytes__slice_byte(bs: Rc<RefCell<Option<Vec<u8>>>>) -> Rc<RefCell<Option<Vec<u8>>>> {
    let mut bs = Rc::new(RefCell::new((*bs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new((*bs.borrow()).clone()));
    { let __idx = (0) as usize; let __rhs = ('#' as u8) as u8; (*bs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return t.clone();
}

pub fn from_bytes__octets(bs: Rc<RefCell<Option<Vec<u8>>>>) -> Rc<RefCell<Option<octets>>> {
    let mut bs = Rc::new(RefCell::new((*bs.borrow()).clone()));
    let mut t = Rc::new(RefCell::new(Some(octets({ let __slice_header = GoSliceHeader::go_slice_header(&(bs.clone())); Rc::new(RefCell::new(__slice_header)) }))));
    { let __idx = (0) as usize; let __rhs = ('#' as u8) as u8; (*bs.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    return t.clone();
}

pub fn is_nil__string(s: Rc<RefCell<Option<String>>>) -> bool {
    { let __nil_result = (*Rc::new(RefCell::new(Some(((*s.borrow().as_ref().unwrap())).as_bytes().to_go_slice()))).borrow()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }
}

pub fn is_nil__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>) -> bool {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return { let __nil_result = (*Rc::new(RefCell::new((*s.borrow()).clone())).borrow()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result };
}

pub fn is_nil__octets(s: Rc<RefCell<Option<octets>>>) -> bool {
    { let __nil_result = (*{ let __slice_header = GoSliceHeader::go_slice_header(&({ let __named_slice = s.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })); Rc::new(RefCell::new(__slice_header)) }.borrow()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }
}

pub fn between__slice_byte__octets(v: Rc<RefCell<Option<Vec<u8>>>>) -> Rc<RefCell<Option<octets>>> {
    let mut v = Rc::new(RefCell::new((*v.borrow()).clone()));
    return Rc::new(RefCell::new(Some(octets({ let __slice_header = GoSliceHeader::go_slice_header(&(v.clone())); Rc::new(RefCell::new(__slice_header)) }))));
}

pub fn between__slice_byte__name(v: Rc<RefCell<Option<Vec<u8>>>>) -> Rc<RefCell<Option<name_>>> {
    let mut v = Rc::new(RefCell::new((*v.borrow()).clone()));
    return Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((v.borrow().as_ref().cloned().unwrap_or_default()))).unwrap())))))));
}

pub fn between__name__slice_byte(v: Rc<RefCell<Option<name_>>>) -> Rc<RefCell<Option<Vec<u8>>>> {
    Rc::new(RefCell::new(Some(((*(*v.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()).as_bytes().to_go_slice())))
}

pub fn between__string__name(v: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<name_>>> {
    Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some((*v.borrow().as_ref().unwrap()).clone())))))))
}

pub fn between__string__octets(v: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<octets>>> {
    Rc::new(RefCell::new(Some(octets(Rc::new(RefCell::new(Some(((*v.borrow().as_ref().unwrap())).as_bytes().to_go_slice())))))))
}

pub fn between_runes__slice_rune__runes(v: Rc<RefCell<Option<Vec<i32>>>>) -> Rc<RefCell<Option<runes>>> {
    let mut v = Rc::new(RefCell::new((*v.borrow()).clone()));
    return Rc::new(RefCell::new(Some(runes({ let __slice_header = GoSliceHeader::go_slice_header(&(v.clone())); Rc::new(RefCell::new(__slice_header)) }))));
}

pub fn between_runes__slice_rune__name(v: Rc<RefCell<Option<Vec<i32>>>>) -> Rc<RefCell<Option<name_>>> {
    let mut v = Rc::new(RefCell::new((*v.borrow()).clone()));
    return Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some({ let __rune_slice_holder = v.clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } })))))));
}

pub fn between_runes__name__runes(v: Rc<RefCell<Option<name_>>>) -> Rc<RefCell<Option<runes>>> {
    Rc::new(RefCell::new(Some(runes(Rc::new(RefCell::new(Some((*(*v.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone().chars().map(|c| c as i32).collect::<Vec<_>>())))))))
}

pub fn between_runes__runes__slice_rune(v: Rc<RefCell<Option<runes>>>) -> Rc<RefCell<Option<Vec<i32>>>> {
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __named_slice = v.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })); Rc::new(RefCell::new(__slice_header)) }
}

pub fn between_runes__string__name(v: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<name_>>> {
    Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some((*v.borrow().as_ref().unwrap()).clone())))))))
}

pub fn same__string(v: Rc<RefCell<Option<String>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some((*v.borrow().as_ref().unwrap()).to_string())))
}

pub fn same__slice_byte(v: Rc<RefCell<Option<Vec<u8>>>>) -> Rc<RefCell<Option<Vec<u8>>>> {
    let mut v = Rc::new(RefCell::new((*v.borrow()).clone()));
    return Rc::new(RefCell::new((*v.borrow()).clone()));
}

pub fn same_list__array2_int(v: Rc<RefCell<Option<[i64; 2]>>>) -> Rc<RefCell<Option<[i64; 2]>>> {
    (*v.borrow().as_ref().unwrap())
}

pub fn same_list__slice_int(v: Rc<RefCell<Option<Vec<i64>>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut v = Rc::new(RefCell::new((*v.borrow()).clone()));
    return (*v.borrow().as_ref().unwrap());
}

fn main() {
    go_install_panic_exit();
    println!("{} {}", format!("{}", contains__string(Rc::new(RefCell::new(Some(('\u{e9}' as i32) as i32))), Rc::new(RefCell::new(Some("caf\u{e9}".to_string()))))), format!("{}", contains__string(Rc::new(RefCell::new(Some(('x' as i32) as i32))), Rc::new(RefCell::new(Some("caf\u{e9}".to_string()))))));
    println!("{} {}", format!("{}", contains__slice_rune(Rc::new(RefCell::new(Some(('\u{e9}' as i32) as i32))), Rc::new(RefCell::new(Some(("caf\u{e9}".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>()))))), format!("{}", contains__slice_rune(Rc::new(RefCell::new(Some(('x' as i32) as i32))), Rc::new(RefCell::new(Some(("caf\u{e9}".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>()))))));

    println!("{} {}", format!("{}", (*upper_first__string(Rc::new(RefCell::new(Some("\u{e9}lan".to_string())))).borrow().as_ref().unwrap())), format!("{}", (*upper_first__name(Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some("abc".to_string())))))))).borrow().as_ref().unwrap())));
    let mut shared = Rc::new(RefCell::new(Some(runes(Rc::new(RefCell::new(Some(("abc".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>())))))));
    println!("{} {}", format!("{}", (*upper_first__runes(Rc::new(RefCell::new(Some({ let __arg_holder = shared.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = { let __named_slice = shared.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())));

    println!("{} {}", format!("{}", (*from_runes__string(Rc::new(RefCell::new(Some(("\u{e9}\u{e9}n".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>())))).borrow().as_ref().unwrap())), format!("{}", (*from_runes__name(Rc::new(RefCell::new(Some(("two".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>())))).borrow().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = from_runes__slice_rune(Rc::new(RefCell::new(Some(("\u{e9}\u{e9}n".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>())))).clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = { let __named_slice = from_runes__runes(Rc::new(RefCell::new(Some(("two".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>())))).borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())));

    let (mut s, mut n) = from_string__name(Rc::new(RefCell::new(Some("\u{e9}\u{e9}n".to_string()))));
    println!("{} {}", format!("{}", { let __v = (*s.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", n));
    let (mut rs, __tmp_1) = from_string__runes(Rc::new(RefCell::new(Some("\u{e9}\u{e9}n".to_string())))); n = __tmp_1;;
    println!("{} {}", format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = { let __named_slice = rs.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())), format!("{}", n));

    println!("{} {}", format!("{}", (*dash_first__string(Rc::new(RefCell::new(Some("abc".to_string())))).borrow().as_ref().unwrap())), format!("{}", (*dash_first__name(Rc::new(RefCell::new(Some(name_(Rc::new(RefCell::new(Some("abc".to_string())))))))).borrow().as_ref().unwrap())));
    let mut bytes = Rc::new(RefCell::new(Some(octets(Rc::new(RefCell::new(Some(("abc".to_string()).as_bytes().to_go_slice())))))));
    println!("{} {}", format!("{}", (*dash_first__octets(Rc::new(RefCell::new(Some({ let __arg_holder = bytes.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from({ let __bytes = { let __named_slice = bytes.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __bytes_guard = __bytes.borrow(); let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value })).unwrap()))).borrow().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*from_bytes__string(Rc::new(RefCell::new(Some(("abc".to_string()).as_bytes().to_go_slice())))).borrow().as_ref().unwrap())), format!("{}", (*from_bytes__name(Rc::new(RefCell::new(Some(("abc".to_string()).as_bytes().to_go_slice())))).borrow().as_ref().unwrap())));
    println!("{} {}", format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((from_bytes__slice_byte(Rc::new(RefCell::new(Some(("abc".to_string()).as_bytes().to_go_slice())))).borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from({ let __bytes = { let __named_slice = from_bytes__octets(Rc::new(RefCell::new(Some(("abc".to_string()).as_bytes().to_go_slice())))).borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __bytes_guard = __bytes.borrow(); let __bytes_value = __bytes_guard.as_ref().cloned().unwrap_or_default(); __bytes_value })).unwrap()))).borrow().as_ref().unwrap())));
    println!("{} {} {} {}", format!("{}", is_nil__string(Rc::new(RefCell::new(Some("".to_string()))))), format!("{}", is_nil__slice_byte(Rc::new(RefCell::new(Some(Vec::<u8>::new()))))), format!("{}", is_nil__slice_byte(Rc::new(RefCell::new(None::<Vec<u8>>)))), format!("{}", is_nil__octets(Rc::new(RefCell::new(Some(octets(Rc::new(RefCell::new(None::<Vec<u8>>)))))))));

    let mut text = Rc::new(RefCell::new(Some(("abc".to_string()).as_bytes().to_go_slice())));
    let (mut again, mut copied) = (between__slice_byte__octets(text.clone()), between__slice_byte__name(text.clone()));
    { let __idx = (0) as usize; let __rhs = ('#' as u8) as u8; (*{ let __named_slice = again.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    println!("{} {} {} {}", format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((text.borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())), format!("{}", { let __v = (*copied.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((between__name__slice_byte(Rc::new(RefCell::new(Some({ let __arg_holder = copied.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))).borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())), format!("{}", (*between__string__name(Rc::new(RefCell::new(Some("x".to_string())))).borrow().as_ref().unwrap())));
    println!("{} {}", format!("{}", { let __slice_holder = { let __named_slice = between__slice_byte__octets(Rc::new(RefCell::new(None))).borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.borrow(); let __nil = (*__slice_guard).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil }), format!("{}", { let __slice_holder = { let __named_slice = between__string__octets(Rc::new(RefCell::new(Some("".to_string())))).borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __slice_guard = __slice_holder.borrow(); let __nil = (*__slice_guard).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil }));

    let mut letters = Rc::new(RefCell::new(Some(("\u{e9}\u{e9}n".to_string()).chars().map(|c| c as i32).collect::<Vec<_>>())));
    let (mut list, mut word) = (between_runes__slice_rune__runes(letters.clone()), between_runes__slice_rune__name(letters.clone()));
    { let __idx = (0) as usize; let __rhs = ('#' as i32); (*{ let __named_slice = list.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    println!("{} {} {} {}", format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = letters.clone(); let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())), format!("{}", { let __v = (*word.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", (*Rc::new(RefCell::new(Some({ let __rune_slice_holder = { let __named_slice = between_runes__name__runes(Rc::new(RefCell::new(Some({ let __arg_holder = word.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))).borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __rune_slice_guard = __rune_slice_holder.borrow(); match __rune_slice_guard.as_ref() { Some(__runes) => (*__runes).iter().map(|&c| char::from_u32(c as u32).unwrap_or('\u{FFFD}')).collect::<String>(), None => String::new() } }))).borrow().as_ref().unwrap())), format!("{}", { let __nil_result = (*between_runes__runes__slice_rune(Rc::new(RefCell::new(Some(Default::default())))).borrow()).as_ref().map_or(true, |__slice| __slice.is_nil()); __nil_result }));
    println!("{} {} {} {} {}", format!("{}", (*between_runes__string__name(Rc::new(RefCell::new(Some(String::from_utf8_lossy(&[0x61u8, 0xffu8, 0x62u8]).into_owned().to_string())))).borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap().clone() == String::from_utf8_lossy(&[0x61u8, 0xffu8, 0x62u8]).into_owned().to_string()), format!("{}", (*same__string(Rc::new(RefCell::new(Some("same".to_string())))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some(String::from_utf8(std::vec::Vec::from((same__slice_byte(text.clone()).borrow().as_ref().cloned().unwrap_or_default()))).unwrap()))).borrow().as_ref().unwrap())), format!("{}", format_slice(&same_list__array2_int(Rc::new(RefCell::new(Some([1i64, 2i64])))))), format!("{}", format_slice(&same_list__slice_int(Rc::new(RefCell::new(Some(vec![3i64])))))));
}