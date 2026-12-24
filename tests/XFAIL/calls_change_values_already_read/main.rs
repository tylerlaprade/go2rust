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

fn format_map<K: Display + Ord + Clone, V>(map: &Rc<RefCell<Option<BTreeMap<K, Rc<RefCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Rc<RefCell<Option<BTreeMap<K, Rc<RefCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Rc<RefCell<Option<V>>>)>> = { let guard = map.borrow(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.borrow(); v_guard.clone() };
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

fn go_hint_receiver_mut<T: 'static>(handle: &std::rc::Rc<std::cell::RefCell<Option<T>>>) -> *mut T {
    let __ptr = handle.borrow_mut().as_mut().unwrap() as *mut T;
    go_set_receiver_handle(handle, __ptr as *const () as usize);
    __ptr
}

fn go_hint_receiver<T: 'static>(handle: &std::rc::Rc<std::cell::RefCell<Option<T>>>) -> *const T {
    let __ptr = handle.borrow().as_ref().unwrap() as *const T;
    go_set_receiver_handle(handle, __ptr as *const () as usize);
    __ptr
}

fn go_receiver_ptr_mut<T>(handle: &std::rc::Rc<std::cell::RefCell<Option<T>>>) -> *mut T {
    handle.borrow_mut().as_mut().unwrap() as *mut T
}

fn go_receiver_ptr<T>(handle: &std::rc::Rc<std::cell::RefCell<Option<T>>>) -> *const T {
    handle.borrow().as_ref().unwrap() as *const T
}

fn go_take_receiver_handle<T: 'static>(address: usize) -> Option<std::rc::Rc<std::cell::RefCell<Option<T>>>> {
    __GO_RECEIVER_HANDLES.with(|__handles| {
        let mut __handles = __handles.borrow_mut();
        let __at = __handles.iter().rposition(|(__address, __handle)| *__address == address && __handle.is::<std::rc::Rc<std::cell::RefCell<Option<T>>>>())?;
        // A hint is recorded just before its call's arguments run, so the
        // hints after this one belong to calls among those arguments, which
        // have all returned: any still here were never taken.
        let __handle = __handles.drain(__at..).next()?;
        __handle.1.downcast::<std::rc::Rc<std::cell::RefCell<Option<T>>>>().ok().map(|__handle| *__handle)
    })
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

#[derive(Debug, Clone)]
pub struct item {
    pub name: Rc<RefCell<Option<String>>>,
    pub n: Rc<RefCell<Option<i64>>>,
}

impl item {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            n: __go_clone_1_0,
        }
    }
}


impl Default for item {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(String::new())));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            name: __go_default_0_0,
            n: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for item {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


#[derive(Debug, Clone)]
pub struct r#box {
    pub items: Rc<RefCell<Option<Vec<item>>>>,
    pub nums: Rc<RefCell<Option<Vec<i64>>>>,
    pub grid: Rc<RefCell<Option<[i64; 3]>>>,
    pub next: Rc<RefCell<Option<r#box>>>,
    pub count: Rc<RefCell<Option<BTreeMap<String, Rc<RefCell<Option<i64>>>>>>>,
    pub n: Rc<RefCell<Option<i64>>>,
}

impl r#box {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.items.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.nums.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.grid.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_3_0 = self.next.clone();
        let __go_clone_4_0 = self.count.clone();
        let __go_clone_5_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            items: __go_clone_0_0,
            nums: __go_clone_1_0,
            grid: __go_clone_2_0,
            next: __go_clone_3_0,
            count: __go_clone_4_0,
            n: __go_clone_5_0,
        }
    }
}


impl Default for r#box {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(None));
        let __go_default_1_0 = Rc::new(RefCell::new(None));
        let __go_default_2_0 = Rc::new(RefCell::new(Some(std::array::from_fn::<_, 3, _>(|_| 0))));
        let __go_default_3_0 = Rc::new(RefCell::new(None));
        let __go_default_4_0 = Rc::new(RefCell::new(None));
        let __go_default_5_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            items: __go_default_0_0,
            nums: __go_default_1_0,
            grid: __go_default_2_0,
            next: __go_default_3_0,
            count: __go_default_4_0,
            n: __go_default_5_0,
        }
    }
}

impl std::fmt::Display for r#box {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", format_slice(&self.items));
        let __go_fmt_1 = format!("{}", format_slice(&self.nums));
        let __go_fmt_2 = format!("{}", format_slice(&self.grid));
        let __go_fmt_3 = format!("{}", { let __guard = self.next.borrow(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_4 = format!("{}", format_map(&self.count));
        let __go_fmt_5 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{} {} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4, __go_fmt_5)
    }
}


#[derive(Debug, Clone)]
pub struct outer {
    pub r#box: Rc<RefCell<Option<r#box>>>,
    pub name: Rc<RefCell<Option<String>>>,
}

impl outer {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = self.r#box.clone();
        let __go_clone_1_0 = { let __guard = self.name.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            r#box: __go_clone_0_0,
            name: __go_clone_1_0,
        }
    }
}


impl Default for outer {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(None));
        let __go_default_1_0 = Rc::new(RefCell::new(Some(String::new())));
        Self {
            r#box: __go_default_0_0,
            name: __go_default_1_0,
        }
    }
}

impl std::fmt::Display for outer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", { let __guard = self.r#box.borrow(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_1 = format!("{}", (*self.name.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub(crate) struct GoGlobal<T> {
    value: std::cell::UnsafeCell<Option<std::rc::Rc<std::cell::RefCell<Option<T>>>>>,
}
unsafe impl<T> Sync for GoGlobal<T> {}
impl<T> GoGlobal<T> {
    pub(crate) const fn new() -> Self {
        Self { value: std::cell::UnsafeCell::new(None) }
    }
    fn handle(&'static self) -> &'static std::rc::Rc<std::cell::RefCell<Option<T>>> {
        unsafe { (*self.value.get()).get_or_insert_with(|| std::rc::Rc::new(std::cell::RefCell::new(None))) }
    }
    pub(crate) fn borrow(&'static self) -> &'static Option<T> {
        unsafe { &*self.handle().as_ptr() }
    }
    pub(crate) fn borrow_mut(&'static self) -> &'static mut Option<T> {
        unsafe { &mut *self.handle().as_ptr() }
    }
    pub(crate) fn clone(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> where T: Clone {
        std::rc::Rc::new(std::cell::RefCell::new(self.borrow().clone()))
    }
    pub(crate) fn address(&'static self) -> std::rc::Rc<std::cell::RefCell<Option<T>>> {
        self.handle().clone()
    }
}

pub(crate) static b_1: GoGlobal<Rc<RefCell<Option<r#box>>>> = GoGlobal::new();


fn __go_init_globals() {
    *b_1.borrow_mut() = Some(Rc::new(RefCell::new(None)));
}


impl r#box {
    pub fn sum(&self, n: Rc<RefCell<Option<i64>>>) -> i64 {
        return (*self.n.borrow().as_ref().unwrap()) + (*self.nums.borrow().as_ref().unwrap())[(0) as usize].clone() + (*n.borrow().as_ref().unwrap());
    }

    pub fn add(&self, n: Rc<RefCell<Option<i64>>>) -> i64 {
        return (*self.n.borrow().as_ref().unwrap()) + (*self.nums.borrow().as_ref().unwrap())[(0) as usize].clone() + (*n.borrow().as_ref().unwrap());
    }
}

impl item {
    pub fn times(&self, n: Rc<RefCell<Option<i64>>>) -> i64 {
        return (*self.n.borrow().as_ref().unwrap()) * (*n.borrow().as_ref().unwrap());
    }
}

impl outer {
    pub fn add(&self, n: Rc<RefCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.add(n)
    }

    pub fn sum(&self, n: Rc<RefCell<Option<i64>>>) -> i64 {
        // Forward to embedded type's method
        let embedded = self.r#box.clone();
        let embedded_ref = unsafe { &*go_receiver_ptr(&embedded) };
        embedded_ref.sum(n)
    }
}

pub fn reset() {
    { let new_val = Rc::new(RefCell::new(Some(r#box { items: Rc::new(RefCell::new(Some(vec![item { name: Rc::new(RefCell::new(Some("one".to_string()))), n: Rc::new(RefCell::new(Some(1))), ..Default::default() }, item { name: Rc::new(RefCell::new(Some("two".to_string()))), n: Rc::new(RefCell::new(Some(2))), ..Default::default() }, item { name: Rc::new(RefCell::new(Some("three".to_string()))), n: Rc::new(RefCell::new(Some(3))), ..Default::default() }]))), nums: Rc::new(RefCell::new(Some(vec![10i64, 20i64, 30i64]))), grid: Rc::new(RefCell::new(Some([1i64, 2i64, 3i64]))), next: Rc::new(RefCell::new(Some(r#box { n: Rc::new(RefCell::new(Some(7))), nums: Rc::new(RefCell::new(Some(vec![70i64]))), ..Default::default() }))).clone(), count: Rc::new(RefCell::new(Some(BTreeMap::<String, Rc<RefCell<Option<i64>>>>::from([("k".to_string(), Rc::new(RefCell::new(Some(1i64))))])))), n: Rc::new(RefCell::new(Some(1))), ..Default::default() }))).clone(); *b_1.borrow_mut() = Some(new_val); };
}

pub fn bump() -> i64 {
    { let __target = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.clone(); let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1); }
    { let __idx = (0) as usize; let __rhs = 100; let __seq_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.clone(); let mut __seq_guard = __seq_holder.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    { let __idx = (1) as usize; let __rhs = 100; let __seq_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).grid.clone(); let mut __seq_guard = __seq_holder.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    { let __map_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).count.clone(); let __key = "k".to_string(); let __rhs = 100; let mut __map_guard = __map_holder.borrow_mut(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Rc::new(RefCell::new(Some(0)))); let mut __value = __entry.borrow_mut(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    { let __target = (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).items.borrow().as_ref().unwrap())[(0) as usize].clone().n.clone(); let __rhs = 100; let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    return (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap());
}

pub fn swap() -> i64 {
    { let new_val = Rc::new(RefCell::new(Some(vec![(-1i64), (-2i64), (-3i64)]))); (*(*b_1.borrow().as_ref().unwrap()).borrow_mut().as_mut().unwrap()).nums = new_val; };
    { let new_val = Rc::new(RefCell::new(Some(vec![item { name: Rc::new(RefCell::new(Some("new".to_string()))), n: Rc::new(RefCell::new(Some(-1))), ..Default::default() }, item { name: Rc::new(RefCell::new(Some("newer".to_string()))), n: Rc::new(RefCell::new(Some(-2))), ..Default::default() }, item { name: Rc::new(RefCell::new(Some("newest".to_string()))), n: Rc::new(RefCell::new(Some(-3))), ..Default::default() }]))); (*(*b_1.borrow().as_ref().unwrap()).borrow_mut().as_mut().unwrap()).items = new_val; };
    { let new_val = Rc::new(RefCell::new(Some(r#box { n: Rc::new(RefCell::new(Some(-7))), nums: Rc::new(RefCell::new(Some(vec![(-70i64)]))), ..Default::default() }))).clone(); (*(*b_1.borrow().as_ref().unwrap()).borrow_mut().as_mut().unwrap()).next = new_val; };
    { let new_val = 2; *(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow_mut() = Some(new_val); };
    5
}

pub fn three(a: Rc<RefCell<Option<i64>>>, c: Rc<RefCell<Option<i64>>>, d: Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some(format!("{}{}{}{}{}", format!("{}", { let __v = (*a.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", { let __v = (*c.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()), format!("{}", { let __v = (*d.borrow().as_ref().unwrap()).clone(); __v })))))
}

pub fn show(name: Rc<RefCell<Option<String>>>) {
    println!("{} {} {} {} {} {} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __slice_field = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).items.clone(); if __slice_field.borrow().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).items.borrow().as_ref().unwrap()).clone())) } }), format!("{}", { let __slice_field = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.clone(); if __slice_field.borrow().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap()).clone())) } }), format!("{}", format_slice_values(&(*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).grid.borrow().as_ref().unwrap()).clone())), format!("{}", (*(*{ let __base = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).next.clone(); __base }.borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())), format!("{}", { let __slice_field = (*{ let __base = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).next.clone(); __base }.borrow().as_ref().unwrap()).nums.clone(); if __slice_field.borrow().is_none() { "[]".to_string() } else { format!("{}", format_slice_values(&(*(*{ let __base = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).next.clone(); __base }.borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap()).clone())) } }), format!("{}", { let __map_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).count.clone(); let __map_guard = __map_holder.borrow(); __map_guard.as_ref().and_then(|__map| __map.get(&"k".to_string())).map(|__v| __v.borrow().as_ref().unwrap().clone()).unwrap_or_else(|| 0) }), format!("{}", (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())));
    reset();
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    reset();
    { let __go_print_arg_1 = bump(); let __go_print_value = println!("{} {} {}", format!("{}", (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())), format!("{}", __go_print_arg_1), format!("{}", (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap()))); __go_print_value };
    show(Rc::new(RefCell::new(Some("print".to_string()))));
    println!("{}", format!("{}", (*{ let __call_arg1 = Rc::new(RefCell::new(Some(bump()))); three(Rc::new(RefCell::new(Some({ let __arg_value = (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value }))), __call_arg1, Rc::new(RefCell::new(Some({ let __arg_value = (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap())[(0) as usize].clone(); __arg_value })))) }.borrow().as_ref().unwrap())));
    show(Rc::new(RefCell::new(Some("arguments".to_string()))));
    println!("{}", format!("{}", { let __go_rhs_1 = Rc::new(RefCell::new(Some(swap()))); let __go_binary_value = (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap())[(0) as usize].clone() + (*__go_rhs_1.borrow().as_ref().unwrap()); __go_binary_value } + (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap())[(0) as usize].clone()));
    show(Rc::new(RefCell::new(Some("operands".to_string()))));
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.clone(); let __append_values = vec![(*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap())[(0) as usize].clone(), bump(), (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow().as_ref().unwrap())[(0) as usize].clone()]; let mut __appended: Vec<i64> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); Rc::new(RefCell::new(Some(__appended))) })); *(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow_mut() = __slice_header; };
    show(Rc::new(RefCell::new(Some("append".to_string()))));
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.clone(); let __append_value = swap(); let mut __appended: Vec<i64> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push(__append_value); Rc::new(RefCell::new(Some(__appended))) })); *(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow_mut() = __slice_header; };
    show(Rc::new(RefCell::new(Some("append to a replaced slice".to_string()))));
    { let __idx = ((*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())) as usize; let __rhs = swap(); (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    show(Rc::new(RefCell::new(Some("element".to_string()))));
    { let __idx = (1) as usize; let __rhs = swap(); let __seq_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.clone(); let mut __seq_guard = __seq_holder.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    show(Rc::new(RefCell::new(Some("element op".to_string()))));
    { let new_val = bump(); *(*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).items.borrow().as_ref().unwrap())[((*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())) as usize].clone().n.borrow_mut() = Some(new_val); };
    show(Rc::new(RefCell::new(Some("element field".to_string()))));
    { let __target = (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).items.borrow().as_ref().unwrap())[(0) as usize].clone().n.clone(); let __rhs = swap(); let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    show(Rc::new(RefCell::new(Some("element field op".to_string()))));
    { let new_val = swap(); *(*{ let __base = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).next.clone(); __base }.borrow().as_ref().unwrap()).n.borrow_mut() = Some(new_val); };
    show(Rc::new(RefCell::new(Some("pointer field".to_string()))));
    { let __target = (*{ let __base = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).next.clone(); __base }.borrow().as_ref().unwrap()).n.clone(); let __rhs = swap(); let mut guard = __target.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    show(Rc::new(RefCell::new(Some("pointer field op".to_string()))));
    { let __idx = (0) as usize; let __rhs = swap(); (*(*{ let __base = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).next.clone(); __base }.borrow().as_ref().unwrap()).nums.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    show(Rc::new(RefCell::new(Some("pointer field element".to_string()))));
    { let __map_key = "k".to_string(); let __map_value = Rc::new(RefCell::new(Some({ let __go_rhs_2 = Rc::new(RefCell::new(Some(bump()))); let __go_binary_value = { let __map_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).count.clone(); let __map_guard = __map_holder.borrow(); __map_guard.as_ref().and_then(|__map| __map.get(&"k".to_string())).map(|__v| __v.borrow().as_ref().unwrap().clone()).unwrap_or_else(|| 0) } + (*__go_rhs_2.borrow().as_ref().unwrap()); __go_binary_value }))); (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).count.borrow_mut().as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map"))).insert(__map_key, __map_value); };
    show(Rc::new(RefCell::new(Some("map element".to_string()))));
    { let __map_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).count.clone(); let __key = "k".to_string(); let __rhs = bump(); let mut __map_guard = __map_holder.borrow_mut(); let __map = __map_guard.as_mut().unwrap_or_else(|| panic!("assignment to entry in nil map")); let __entry = __map.entry(__key).or_insert_with(|| Rc::new(RefCell::new(Some(0)))); let mut __value = __entry.borrow_mut(); * __value = Some((*__value.as_ref().unwrap()).clone() + __rhs); };
    show(Rc::new(RefCell::new(Some("map element op".to_string()))));
    { let __idx = ((*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())) as usize; let __rhs = bump(); (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).grid.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    show(Rc::new(RefCell::new(Some("array element".to_string()))));
    {
        let __go_lhs_sequence_1 = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).nums.clone();
        let __go_lhs_index_1 = ((*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow().as_ref().unwrap())) as usize;
        let __tmp_0 = 2;
        let __tmp_1 = 99;
        *(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.borrow_mut() = Some(__tmp_0);
        (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    show(Rc::new(RefCell::new(Some("pair".to_string()))));
    {
        let __tmp_0 = Rc::new(RefCell::new(Some(r#box { n: Rc::new(RefCell::new(Some(8))), ..Default::default() })));
        let __tmp_1 = 42;
        (*(*b_1.borrow().as_ref().unwrap()).borrow_mut().as_mut().unwrap()).next = __tmp_0.clone();
        *(*{ let __base = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).next.clone(); __base }.borrow().as_ref().unwrap()).n.borrow_mut() = Some(__tmp_1);
    };
    show(Rc::new(RefCell::new(Some("pair through a replaced pointer".to_string()))));
    let (mut x, mut y) = ({ let __tuple_value = Rc::new(RefCell::new(Some({ let __selector_holder = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).n.clone(); let __selector_guard = __selector_holder.borrow(); let __cloned = (*__selector_guard.as_ref().unwrap()).clone(); std::mem::drop(__selector_guard); __cloned }))); __tuple_value }, bump());
    println!("{} {}", format!("{}", { let __v = (*x.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", y));
    show(Rc::new(RefCell::new(Some("define".to_string()))));
    println!("{}", format!("{}", { let __recv = (*b_1.borrow().as_ref().unwrap()).clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.sum(Rc::new(RefCell::new(Some(bump())))); __result }));
    show(Rc::new(RefCell::new(Some("value receiver".to_string()))));
    println!("{}", format!("{}", { let __recv = (*b_1.borrow().as_ref().unwrap()).clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.add(Rc::new(RefCell::new(Some(bump())))); __result }));
    show(Rc::new(RefCell::new(Some("pointer receiver".to_string()))));
    println!("{}", format!("{}", { let __recv = (*b_1.borrow().as_ref().unwrap()).clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.sum(Rc::new(RefCell::new(Some(swap())))); __result }));
    show(Rc::new(RefCell::new(Some("replaced value receiver".to_string()))));
    println!("{} {}", format!("{}", (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).items.borrow().as_ref().unwrap())[(0) as usize].clone().times(Rc::new(RefCell::new(Some(bump()))))), format!("{}", (*(*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).items.borrow().as_ref().unwrap())[(0) as usize].clone().times(Rc::new(RefCell::new(Some(swap()))))));
    show(Rc::new(RefCell::new(Some("element receiver".to_string()))));
    let mut o = Rc::new(RefCell::new(Some(outer { r#box: { let __global_ptr = (*b_1.borrow().as_ref().unwrap()).clone(); __global_ptr }, name: Rc::new(RefCell::new(Some("outer".to_string()))), ..Default::default() })));
    println!("{} {} {}", format!("{}", { let __method_args = (Rc::new(RefCell::new(Some(bump()))),); { let __recv = o.clone(); let __recv_ptr: *const outer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const outer }; let __result = unsafe { &*__recv_ptr }.sum(__method_args.0); __result } }), format!("{}", { let __method_args = (Rc::new(RefCell::new(Some(bump()))),); { let __recv = o.clone(); let __recv_ptr: *const outer = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const outer }; let __result = unsafe { &*__recv_ptr }.add(__method_args.0); __result } }), format!("{}", { let __method_args = (Rc::new(RefCell::new(Some(swap()))),); { let __recv = (*(*o.borrow_mut().as_mut().unwrap()).r#box.borrow_mut().as_mut().unwrap()).next.clone(); let __recv_ptr: *const r#box = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const r#box }; let __result = unsafe { &*__recv_ptr }.sum(__method_args.0); __result } }));
    show(Rc::new(RefCell::new(Some("promoted receiver".to_string()))));
    let (mut sum, mut add) = (Rc::new(RefCell::new(Some({ let mut __recv = (*(*b_1.borrow().as_ref().unwrap()).borrow().as_ref().unwrap()).__go_value_clone(); Rc::new(move |__arg0: Rc<RefCell<Option<i64>>>| -> i64 { let mut __recv = __recv.clone(); __recv.sum(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64> }))), { let __tuple_value = Rc::new(RefCell::new(Some({ let __recv = { let __global_ptr = (*b_1.borrow().as_ref().unwrap()).clone(); __global_ptr }; Rc::new(move |__arg0: Rc<RefCell<Option<i64>>>| -> i64 { let __recv_ptr: *mut r#box = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut r#box }; unsafe { &mut *__recv_ptr }.add(__arg0) }) as Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64> }))); __tuple_value });
    println!("{} {}", format!("{}", { let __f: Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64> = sum.borrow().as_ref().unwrap().clone(); (__f)(Rc::new(RefCell::new(Some(bump())))) }), format!("{}", { let __f: Rc<dyn Fn(Rc<RefCell<Option<i64>>>) -> i64> = add.borrow().as_ref().unwrap().clone(); (__f)(Rc::new(RefCell::new(Some(bump())))) }));
    show(Rc::new(RefCell::new(Some("method values".to_string()))));
    let mut n = Rc::new(RefCell::new(Some(0i64)));
    let mut n_closure_clone = n.clone(); let mut inc = Rc::new(RefCell::new(Some(Rc::new(move || -> i64 {
        let mut n_closure_clone = n_closure_clone.clone();
        { let mut guard = n_closure_clone.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + 1); }
        return (*n_closure_clone.borrow().as_ref().unwrap());
    }) as Rc<dyn Fn() -> i64>)));
    { let __go_print_arg_2 = { let __f: Rc<dyn Fn() -> i64> = inc.borrow().as_ref().unwrap().clone(); (__f)() }; let __go_print_arg_3 = { let __f: Rc<dyn Fn() -> i64> = inc.borrow().as_ref().unwrap().clone(); (__f)() }; let __go_print_value = println!("{} {} {} {} {}", format!("{}", { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_2), format!("{}", { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", __go_print_arg_3), format!("{}", { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v })); __go_print_value };
    { let __rhs = { let __f: Rc<dyn Fn() -> i64> = inc.borrow().as_ref().unwrap().clone(); (__f)() } * 10; let mut guard = n.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    println!("{}", format!("{}", { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v }));
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut i = Rc::new(RefCell::new(Some(0i64)));
    {
        let __go_lhs_sequence_1 = s.clone();
        let __go_lhs_index_1 = ((*i.borrow().as_ref().unwrap())) as usize;
        let __tmp_0 = 2;
        let __tmp_1 = 50;
        *i.borrow_mut() = Some(__tmp_0);
        (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
    };
    println!("{} {}", format!("{}", { let __v = (*i.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", format_slice(&s)));
    {
        let __tmp_0 = (*i.borrow().as_ref().unwrap()).clone();
        let __tmp_1 = (*n.borrow().as_ref().unwrap()).clone();
        *n.borrow_mut() = Some(__tmp_0);
        *i.borrow_mut() = Some(__tmp_1);
    };
    println!("{} {}", format!("{}", { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*i.borrow().as_ref().unwrap()).clone(); __v }));
    let (__tmp_0, mut m) = ({ let __owned = i.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }, { let __owned = n.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }); let __moved_tmp_0 = { let mut __guard = __tmp_0.borrow_mut(); __guard.take() }; *n.borrow_mut() = __moved_tmp_0;;
    println!("{} {}", format!("{}", { let __v = (*n.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", { let __v = (*m.borrow().as_ref().unwrap()).clone(); __v }));
    let (mut __go_mv_1_0, mut __go_mv_1_1) = deferred(Rc::new(RefCell::new(Some(3))));
    println!("{} {}", format!("{}", __go_mv_1_0), format!("{}", __go_mv_1_1));
    let (mut __go_mv_2_0, mut __go_mv_2_1) = results();
    println!("{} {}", format!("{}", __go_mv_2_0), format!("{}", { let __v = (*__go_mv_2_1.borrow().as_ref().unwrap()).clone(); __v }));
}

pub fn deferred(n: Rc<RefCell<Option<i64>>>) -> (i64, i64) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut a: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut c: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut a_defer_captured = a.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        let mut a_defer_captured = a_defer_captured.clone();
        { let __rhs = 100; let mut guard = a_defer_captured.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        {
            let __tmp_0 = 1;
            let __tmp_1 = 2;
            *a.borrow_mut() = Some(__tmp_0);
            *c.borrow_mut() = Some(__tmp_1);
        };
        if (*n.borrow().as_ref().unwrap()) > 2 {
        {
        { let new_val = c.borrow().as_ref().unwrap().clone(); *a.borrow_mut() = Some(new_val); };;
        { let new_val = a.borrow().as_ref().unwrap().clone(); *c.borrow_mut() = Some(new_val); };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*a.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()));
    }
    }
        {
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*a.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()));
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
            ((*a.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))
        }
    }
}

pub fn results() -> (i64, Rc<RefCell<Option<String>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let mut a: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(Some(0)));
    let mut s: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(Some(String::new())));

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut s_defer_captured = s.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        let mut s_defer_captured = s_defer_captured.clone();
        { let __rhs = ("!".to_string()); (*s_defer_captured.borrow_mut().as_mut().unwrap()).push_str(&__rhs); };
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        { let new_val = 5; *a.borrow_mut() = Some(new_val); };
        {
        { let new_val = (*a.borrow().as_ref().unwrap()) + 1; *a.borrow_mut() = Some(new_val); };;
        { let new_val = Rc::new(RefCell::new(Some(format!("{}", format!("{}", { let __v = (*a.borrow().as_ref().unwrap()).clone(); __v }))))); let __moved_val = { let mut __guard = new_val.borrow_mut(); __guard.take() }; *s.borrow_mut() = __moved_val; };;
        // Execute deferred functions
        while let Some(f) = __defer_stack.pop() {
            f();
        }
        return ((*a.borrow().as_ref().unwrap()), s.clone());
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
            ((*a.borrow().as_ref().unwrap()), s.clone())
        }
    }
}

pub(crate) fn __go_init_all() {
    static __GO_INIT_ONCE: std::sync::Once = std::sync::Once::new();
    __GO_INIT_ONCE.call_once(|| {
        self::__go_init_globals();
    });
}
