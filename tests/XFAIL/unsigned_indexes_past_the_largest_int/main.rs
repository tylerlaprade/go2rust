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

fn format_any(value: &dyn Any) -> String {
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
    } else if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Rc<dyn StdError>>>>>() {
        match (*v.borrow()).as_ref() { Some(__err) => format!("{}", __err), None => "<nil>".to_string() }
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
    slice: Rc<RefCell<Option<Vec<T>>>>,
    index: usize,
    /// The element's identity when the pointer was made with the slice
    /// free to borrow; otherwise identity reads it from the slice.
    id: Option<(usize, usize)>,
}

pub struct GoSliceElemRef<T: Clone> {
    value: Option<T>,
}

pub struct GoSliceElemMutRef<T: Clone> {
    slice: Rc<RefCell<Option<Vec<T>>>>,
    index: usize,
    value: Option<T>,
    // Whether the element was written through the guard, which then
    // writes it back when it ends. A read leaves the element alone.
    dirty: bool,
}

pub trait GoArrayElemBacking<T: Clone + 'static, const N: usize> {
    fn borrow_at(&self, index: usize) -> Option<T>;
    fn assign_at(&self, index: usize, value: Option<T>);
    fn identity_at(&self, index: usize) -> (*const (), usize);
}

#[derive(Clone)]
pub struct GoDirectArrayElemBacking<T: Clone + 'static, const N: usize> {
    array: Rc<RefCell<Option<[T; N]>>>,
}

impl<T: Clone + 'static, const N: usize> GoArrayElemBacking<T, N> for GoDirectArrayElemBacking<T, N> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let guard = self.array.borrow();
        guard.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            if let Some(values) = self.array.borrow_mut().as_mut() {
                values[index] = value;
            }
        }
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (Rc::as_ptr(&self.array) as *const (), index)
    }
}

#[derive(Clone)]
pub struct GoNestedArrayElemBacking<T: Clone + 'static, const N: usize, const OUT: usize> {
    outer: Rc<RefCell<Option<[[T; N]; OUT]>>>,
    outer_index: usize,
}

impl<T: Clone + 'static, const N: usize, const OUT: usize> GoArrayElemBacking<T, N> for GoNestedArrayElemBacking<T, N, OUT> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let guard = self.outer.borrow();
        guard.as_ref().and_then(|values| values.get(self.outer_index)).and_then(|inner| inner.get(index)).cloned()
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            if let Some(values) = self.outer.borrow_mut().as_mut() {
                values[self.outer_index][index] = value;
            }
        }
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (Rc::as_ptr(&self.outer) as *const (), self.outer_index.wrapping_mul(N).wrapping_add(index))
    }
}

#[derive(Clone)]
pub struct GoArrayElemFromElemBacking<T: Clone + 'static, const N: usize, const OUT: usize> {
    parent: GoArrayElemPtr<[T; N], OUT>,
}

impl<T: Clone + 'static, const N: usize, const OUT: usize> GoArrayElemBacking<T, N> for GoArrayElemFromElemBacking<T, N, OUT> {
    fn borrow_at(&self, index: usize) -> Option<T> {
        let inner = self.parent.borrow();
        inner.as_ref().and_then(|values| values.get(index).cloned())
    }

    fn assign_at(&self, index: usize, value: Option<T>) {
        if let Some(value) = value {
            let mut inner = self.parent.borrow_mut();
            if let Some(values) = inner.as_mut() {
                values[index] = value;
            }
        }
    }

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        let (base, outer_index) = self.parent.identity();
        (base, outer_index.wrapping_mul(N).wrapping_add(index))
    }
}

#[derive(Clone)]
pub struct GoArrayElemFromGoPtrBacking<T: Clone + 'static, const N: usize> {
    parent: GoPtr<[T; N]>,
}

impl<T: Clone + 'static, const N: usize> GoArrayElemBacking<T, N> for GoArrayElemFromGoPtrBacking<T, N> {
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

    fn identity_at(&self, index: usize) -> (*const (), usize) {
        (self.parent.addr() as *const (), index)
    }
}

#[derive(Clone)]
pub struct GoArrayElemPtr<T: Clone + 'static, const N: usize> {
    backing: Rc<dyn GoArrayElemBacking<T, N>>,
    index: usize,
}

pub struct GoArrayElemRef<T: Clone> {
    value: Option<T>,
}

pub struct GoArrayElemMutRef<T: Clone + 'static, const N: usize> {
    backing: Rc<dyn GoArrayElemBacking<T, N>>,
    index: usize,
    value: Option<T>,
    // Whether the element was written through the guard, which then
    // writes it back when it ends. A read leaves the element alone.
    dirty: bool,
}

impl<T> GoSliceElemPtr<T> {
    pub fn new(slice: Rc<RefCell<Option<Vec<T>>>>, index: usize) -> Self {
        // &s[i] panics, as indexing does, when i is not below len(s). A
        // slice already borrowed for the expression is not checked.
        if let Ok(__guard) = slice.try_borrow() {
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
            return GoSliceElemPtr { slice: std::rc::Rc::new(std::cell::RefCell::new(__header)), index, id: __id };
        }
        GoSliceElemPtr { slice, index, id: None }
    }

    /// The array and element the pointer names, for == between pointers.
    pub fn identity(&self) -> (usize, usize) {
        if let Some(__id) = self.id {
            return __id;
        }
        if let Ok(__guard) = self.slice.try_borrow() {
            if let Some(__slice) = __guard.as_ref() {
                let __base = __slice.as_slice().as_ptr() as usize;
                return (__base.wrapping_add(self.index.wrapping_mul(std::mem::size_of::<T>())), 0);
            }
        }
        (Rc::as_ptr(&self.slice) as *const () as usize, self.index)
    }

    pub fn slice_handle(&self) -> Rc<RefCell<Option<Vec<T>>>> {
        self.slice.clone()
    }

    pub fn index(&self) -> usize {
        self.index
    }
}

impl<T: Clone> GoSliceElemPtr<T> {
    pub fn borrow(&self) -> GoSliceElemRef<T> {
        let guard = self.slice.borrow();
        GoSliceElemRef {
            value: guard.as_ref().and_then(|values| values.get(self.index).cloned()),
        }
    }

    pub fn borrow_mut(&self) -> GoSliceElemMutRef<T> {
        let guard = self.slice.borrow();
        GoSliceElemMutRef {
            slice: self.slice.clone(),
            index: self.index,
            value: guard.as_ref().and_then(|values| values.get(self.index).cloned()),
            dirty: false,
        }
    }
}

impl<T: Clone + 'static, const N: usize> GoArrayElemPtr<T, N> {
    pub fn new(array: Rc<RefCell<Option<[T; N]>>>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Rc::new(GoDirectArrayElemBacking { array }),
            index,
        }
    }

    pub fn nested<const OUT: usize>(outer: Rc<RefCell<Option<[[T; N]; OUT]>>>, outer_index: usize, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Rc::new(GoNestedArrayElemBacking { outer, outer_index }),
            index,
        }
    }

    pub fn from_array_elem<const OUT: usize>(parent: GoArrayElemPtr<[T; N], OUT>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Rc::new(GoArrayElemFromElemBacking { parent }),
            index,
        }
    }

    pub fn from_go_ptr(parent: GoPtr<[T; N]>, index: usize) -> Self {
        GoArrayElemPtr {
            backing: Rc::new(GoArrayElemFromGoPtrBacking { parent }),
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
            if let Some(values) = self.slice.borrow_mut().as_mut() {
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

impl<T: Clone + 'static, const N: usize> std::ops::Deref for GoArrayElemMutRef<T, N> {
    type Target = Option<T>;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T: Clone + 'static, const N: usize> std::ops::DerefMut for GoArrayElemMutRef<T, N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dirty = true;
        &mut self.value
    }
}

impl<T: Clone + 'static, const N: usize> Drop for GoArrayElemMutRef<T, N> {
    fn drop(&mut self) {
        if !self.dirty {
            return;
        }
        self.backing.assign_at(self.index, self.value.clone());
    }
}

pub trait GoArrayElemPtrDyn<T: 'static> {
    fn borrow_dyn(&self) -> Option<T>;
    fn assign_dyn(&self, value: Option<T>);
    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T));
    fn identity_dyn(&self) -> (*const (), usize);
}

pub struct GoForeignArrayElemPtrDyn<T: 'static> {
    borrow: Rc<dyn Fn() -> Option<T>>,
    assign: Rc<dyn Fn(Option<T>)>,
    with_mut: Rc<dyn Fn(&mut dyn FnMut(&mut T))>,
    identity: Rc<dyn Fn() -> (*const (), usize)>,
}

impl<T: 'static> GoArrayElemPtrDyn<T> for GoForeignArrayElemPtrDyn<T> {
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

impl<T: Clone + 'static, const N: usize> GoArrayElemPtrDyn<T> for GoArrayElemPtr<T, N> {
    fn borrow_dyn(&self) -> Option<T> {
        (*self.borrow()).clone()
    }

    fn assign_dyn(&self, value: Option<T>) {
        *self.borrow_mut() = value;
    }

    fn with_mut_dyn(&self, f: &mut dyn FnMut(&mut T)) {
        self.with_mut(|value| f(value));
    }

    fn identity_dyn(&self) -> (*const (), usize) {
        self.identity()
    }
}

pub enum GoPtr<T: 'static> {
    Nil,
    Raw(usize),
    Local(Rc<RefCell<Option<T>>>),
    SliceElem(GoSliceElemPtr<T>),
    ArrayElem(Rc<dyn GoArrayElemPtrDyn<T>>),
}

impl<T: 'static> Clone for GoPtr<T> {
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

impl<T: 'static> GoPtr<T> {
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

    pub fn local(value: Rc<RefCell<Option<T>>>) -> Self {
        if value.borrow().is_none() {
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
        GoPtr::ArrayElem(Rc::new(value))
    }

    pub fn array_elem_opt<const N: usize>(value: Option<GoArrayElemPtr<T, N>>) -> Self
    where
        T: Clone,
    {
        match value {
            Some(value) => GoPtr::ArrayElem(Rc::new(value)),
            None => GoPtr::Nil,
        }
    }

    pub fn array_elem_foreign(
        borrow: Rc<dyn Fn() -> Option<T>>,
        assign: Rc<dyn Fn(Option<T>)>,
        with_mut: Rc<dyn Fn(&mut dyn FnMut(&mut T))>,
        identity: Rc<dyn Fn() -> (*const (), usize)>,
    ) -> Self {
        GoPtr::ArrayElem(Rc::new(GoForeignArrayElemPtrDyn {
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
            GoPtr::Local(value) => value.borrow().is_none(),
            GoPtr::SliceElem(value) => {
                let guard = value.slice.borrow();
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
                let mut guard = slot.borrow_mut();
                f(guard.as_mut().unwrap())
            }
            GoPtr::SliceElem(slot) => {
                let mut guard = slot.slice.borrow_mut();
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
            (GoPtr::Local(left), GoPtr::Local(right)) => Rc::ptr_eq(left, right),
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
            GoPtr::Local(value) => Rc::as_ptr(value) as usize,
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

impl<T: Clone + 'static> GoPtr<T> {
    pub fn borrow(&self) -> Option<T> {
        match self {
            GoPtr::Nil => None,
            GoPtr::Raw(_) => panic!("raw unsafe pointer dereference requires unsafe pointee support"),
            GoPtr::Local(value) => (*value.borrow()).clone(),
            GoPtr::SliceElem(value) => (*value.borrow()).clone(),
            GoPtr::ArrayElem(value) => value.borrow_dyn(),
        }
    }

    pub fn assign(&self, value: Option<T>) {
        match self {
            GoPtr::Nil => panic!("nil pointer dereference"),
            GoPtr::Raw(_) => panic!("raw unsafe pointer assignment requires unsafe pointee support"),
            GoPtr::Local(slot) => *slot.borrow_mut() = value,
            GoPtr::SliceElem(slot) => *slot.borrow_mut() = value,
            GoPtr::ArrayElem(slot) => slot.assign_dyn(value),
        }
    }
}

impl<T: 'static> Default for GoPtr<T> {
    fn default() -> Self {
        GoPtr::Nil
    }
}

impl<T: 'static> std::fmt::Debug for GoPtr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_nil() {
            write!(f, "<nil>")
        } else {
            write!(f, "<ptr>")
        }
    }
}

#[derive(Debug)]
pub struct small(pub Rc<RefCell<Option<u8>>>);

impl Clone for small {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        small(Rc::new(RefCell::new(__value)))
    }
}

impl Default for small {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for small {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for small {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u8> for small {
    fn eq(&self, other: &u8) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialOrd for small {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u8> for small {
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.borrow().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<small> for u8 {
    fn eq(&self, other: &small) -> bool {
        *self == *other.0.borrow().as_ref().unwrap()
    }
}

impl PartialOrd<small> for u8 {
    fn partial_cmp(&self, other: &small) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.borrow().as_ref().unwrap())
    }
}

impl std::ops::Add for small {
    type Output = small;
    fn add(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u8> for small {
    type Output = small;
    fn add(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<small> for u8 {
    type Output = small;
    fn add(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for small {
    type Output = small;
    fn sub(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u8> for small {
    type Output = small;
    fn sub(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<small> for u8 {
    type Output = small;
    fn sub(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for small {
    type Output = small;
    fn mul(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u8> for small {
    type Output = small;
    fn mul(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<small> for u8 {
    type Output = small;
    fn mul(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div for small {
    type Output = small;
    fn div(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() / *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u8> for small {
    type Output = small;
    fn div(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<small> for u8 {
    type Output = small;
    fn div(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self / *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for small {
    type Output = small;
    fn rem(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() % *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u8> for small {
    type Output = small;
    fn rem(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<small> for u8 {
    type Output = small;
    fn rem(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self % *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for small {
    type Output = small;
    fn bitand(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u8> for small {
    type Output = small;
    fn bitand(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<small> for u8 {
    type Output = small;
    fn bitand(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for small {
    type Output = small;
    fn bitor(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u8> for small {
    type Output = small;
    fn bitor(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<small> for u8 {
    type Output = small;
    fn bitor(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for small {
    type Output = small;
    fn bitxor(self, other: Self) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u8> for small {
    type Output = small;
    fn bitxor(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<small> for u8 {
    type Output = small;
    fn bitxor(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some(self ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Not for small {
    type Output = small;
    fn not(self) -> small {
        small(Rc::new(RefCell::new(Some(!*self.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for small {
    type Output = small;
    fn shl(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for small {
    type Output = small;
    fn shl(self, other: i32) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for small {
    type Output = small;
    fn shl(self, other: i8) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for small {
    type Output = small;
    fn shl(self, other: i16) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for small {
    type Output = small;
    fn shl(self, other: i64) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for small {
    type Output = small;
    fn shl(self, other: u32) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for small {
    type Output = small;
    fn shl(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for small {
    type Output = small;
    fn shl(self, other: u16) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for small {
    type Output = small;
    fn shl(self, other: u64) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for small {
    type Output = small;
    fn shl(self, other: usize) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for small {
    type Output = small;
    fn shr(self, other: small) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for small {
    type Output = small;
    fn shr(self, other: i32) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for small {
    type Output = small;
    fn shr(self, other: i8) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for small {
    type Output = small;
    fn shr(self, other: i16) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for small {
    type Output = small;
    fn shr(self, other: i64) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for small {
    type Output = small;
    fn shr(self, other: u32) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for small {
    type Output = small;
    fn shr(self, other: u8) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for small {
    type Output = small;
    fn shr(self, other: u16) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for small {
    type Output = small;
    fn shr(self, other: u64) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for small {
    type Output = small;
    fn shr(self, other: usize) -> small {
        small(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for small {}

impl Ord for small {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug)]
pub struct big(pub Rc<RefCell<Option<u64>>>);

impl Clone for big {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        big(Rc::new(RefCell::new(__value)))
    }
}

impl Default for big {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for big {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for big {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u64> for big {
    fn eq(&self, other: &u64) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialOrd for big {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u64> for big {
    fn partial_cmp(&self, other: &u64) -> Option<std::cmp::Ordering> {
        self.0.borrow().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<big> for u64 {
    fn eq(&self, other: &big) -> bool {
        *self == *other.0.borrow().as_ref().unwrap()
    }
}

impl PartialOrd<big> for u64 {
    fn partial_cmp(&self, other: &big) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.borrow().as_ref().unwrap())
    }
}

impl std::ops::Add for big {
    type Output = big;
    fn add(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u64> for big {
    type Output = big;
    fn add(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<big> for u64 {
    type Output = big;
    fn add(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for big {
    type Output = big;
    fn sub(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u64> for big {
    type Output = big;
    fn sub(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<big> for u64 {
    type Output = big;
    fn sub(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for big {
    type Output = big;
    fn mul(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u64> for big {
    type Output = big;
    fn mul(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<big> for u64 {
    type Output = big;
    fn mul(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div for big {
    type Output = big;
    fn div(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() / *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u64> for big {
    type Output = big;
    fn div(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<big> for u64 {
    type Output = big;
    fn div(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self / *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for big {
    type Output = big;
    fn rem(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() % *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u64> for big {
    type Output = big;
    fn rem(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<big> for u64 {
    type Output = big;
    fn rem(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self % *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for big {
    type Output = big;
    fn bitand(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u64> for big {
    type Output = big;
    fn bitand(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<big> for u64 {
    type Output = big;
    fn bitand(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for big {
    type Output = big;
    fn bitor(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u64> for big {
    type Output = big;
    fn bitor(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<big> for u64 {
    type Output = big;
    fn bitor(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for big {
    type Output = big;
    fn bitxor(self, other: Self) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u64> for big {
    type Output = big;
    fn bitxor(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<big> for u64 {
    type Output = big;
    fn bitxor(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some(self ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Not for big {
    type Output = big;
    fn not(self) -> big {
        big(Rc::new(RefCell::new(Some(!*self.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for big {
    type Output = big;
    fn shl(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for big {
    type Output = big;
    fn shl(self, other: i32) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for big {
    type Output = big;
    fn shl(self, other: i8) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for big {
    type Output = big;
    fn shl(self, other: i16) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for big {
    type Output = big;
    fn shl(self, other: i64) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for big {
    type Output = big;
    fn shl(self, other: u32) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for big {
    type Output = big;
    fn shl(self, other: u8) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for big {
    type Output = big;
    fn shl(self, other: u16) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for big {
    type Output = big;
    fn shl(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for big {
    type Output = big;
    fn shl(self, other: usize) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for big {
    type Output = big;
    fn shr(self, other: big) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for big {
    type Output = big;
    fn shr(self, other: i32) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for big {
    type Output = big;
    fn shr(self, other: i8) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for big {
    type Output = big;
    fn shr(self, other: i16) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for big {
    type Output = big;
    fn shr(self, other: i64) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for big {
    type Output = big;
    fn shr(self, other: u32) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for big {
    type Output = big;
    fn shr(self, other: u8) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for big {
    type Output = big;
    fn shr(self, other: u16) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for big {
    type Output = big;
    fn shr(self, other: u64) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for big {
    type Output = big;
    fn shr(self, other: usize) -> big {
        big(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for big {}

impl Ord for big {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone)]
pub struct table_(pub Rc<RefCell<Option<[i64; 4]>>>);

impl Default for table_ {
    fn default() -> Self {
        table_(Rc::new(RefCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl table_ {
    pub fn __go_value_clone(&self) -> Self {
        table_(Rc::new(RefCell::new(self.0.borrow().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for table_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.borrow().clone();
        let __right = other.0.borrow().clone();
        __left == __right
    }
}

impl Display for table_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug, Clone, Default)]
pub struct list_(pub Rc<RefCell<Option<Vec<i64>>>>);

impl Display for list_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


#[derive(Debug)]
pub struct text_(pub Rc<RefCell<Option<String>>>);

impl Clone for text_ {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        text_(Rc::new(RefCell::new(__value)))
    }
}

impl Default for text_ {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for text_ {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for text_ {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialOrd for text_ {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(std::cmp::Ord::cmp(self, other))
    }
}

impl Eq for text_ {}

impl Ord for text_ {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}

impl PartialEq<String> for text_ {
    fn eq(&self, other: &String) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialEq<&str> for text_ {
    fn eq(&self, other: &&str) -> bool {
        self.0.borrow().as_ref().unwrap().as_str() == *other
    }
}

impl std::ops::Add for text_ {
    type Output = text_;
    fn add(self, other: Self) -> text_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other.0.borrow().as_ref().unwrap());
        text_(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<String> for text_ {
    type Output = text_;
    fn add(self, other: String) -> text_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        text_(Rc::new(RefCell::new(Some(__joined))))
    }
}

impl std::ops::Add<&str> for text_ {
    type Output = text_;
    fn add(self, other: &str) -> text_ {
        let __joined = format!("{}{}", self.0.borrow().as_ref().unwrap(), other);
        text_(Rc::new(RefCell::new(Some(__joined))))
    }
}


pub trait unsigned: std::fmt::Display + Any {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool;
}

impl Clone for Box<dyn unsigned> {
    fn clone(&self) -> Self {
        unsigned::__go_clone_box_unsigned(self.as_ref())
    }
}

impl unsigned for i8 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i8>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for i16 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i16>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for i32 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i32>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for i64 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<i64>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for isize {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<isize>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for u8 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u8>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for u16 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u16>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for u32 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u32>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for u64 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<u64>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for usize {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<usize>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for f32 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f32>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for f64 {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<f64>() {
            self == __other
        } else {
            false
        }
    }
}

impl unsigned for String {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<String>() {
            self == __other
        } else {
            false
        }
    }
}

impl big {
}

impl unsigned for big {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<big>() {
            self == __other
        } else {
            false
        }
    }
}

impl small {
}

impl unsigned for small {
    fn __go_clone_box_unsigned(&self) -> Box<dyn unsigned> {
        Box::new(self.clone()) as Box<dyn unsigned>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_unsigned(&self, other: &dyn unsigned) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<small>() {
            self == __other
        } else {
            false
        }
    }
}

pub fn r#try(name: Rc<RefCell<Option<String>>>, f: Rc<RefCell<Option<Rc<dyn Fn() -> ()>>>>) {
    let mut __defer_stack: std::vec::Vec<Box<dyn FnOnce()>> = std::vec::Vec::new();

    let __go_previous_panic_hook = go_silence_panic_hook();
    let __go_panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let name_defer_captured = name.clone(); __defer_stack.push(Box::new(move || {
        { let __f_holder = Rc::new(RefCell::new(Some(Rc::new(move || {
        let mut r = go_recover();
        print!("{}: {}\n", { let __v = (*name_defer_captured.borrow().as_ref().unwrap()).clone(); __v }, match r.borrow().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() });
        print!("\t{:?}\n", match r.borrow().as_ref() { Some(__any_value) => format_any(__any_value.as_ref()), None => "<nil>".to_string() });
    }) as Rc<dyn Fn() -> ()>))); let __f: Rc<dyn Fn() -> ()> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() };
    }));
        { let __f: Rc<dyn Fn() -> ()> = f.borrow().as_ref().unwrap().clone(); (__f)() };
        println!("{} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", "finished".to_string()));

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

///go:noinline
pub fn hide__uint64(v: Rc<RefCell<Option<u64>>>) -> u64 {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__uint(v: Rc<RefCell<Option<u64>>>) -> u64 {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__uintptr(v: Rc<RefCell<Option<usize>>>) -> usize {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__big(v: Rc<RefCell<Option<big>>>) -> Rc<RefCell<Option<big>>> {
    { let __owned = v.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }
}

///go:noinline
pub fn hide__uint8(v: Rc<RefCell<Option<u8>>>) -> u8 {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__small(v: Rc<RefCell<Option<small>>>) -> Rc<RefCell<Option<small>>> {
    { let __owned = v.borrow().as_ref().unwrap().clone(); Rc::new(RefCell::new(Some(__owned))) }
}

///go:noinline
pub fn hide__uint32(v: Rc<RefCell<Option<u32>>>) -> u32 {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__uint16(v: Rc<RefCell<Option<u16>>>) -> u16 {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__int(v: Rc<RefCell<Option<i64>>>) -> i64 {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__int8(v: Rc<RefCell<Option<i8>>>) -> i8 {
    (*v.borrow().as_ref().unwrap())
}

///go:noinline
pub fn hide__int32(v: Rc<RefCell<Option<i32>>>) -> i32 {
    (*v.borrow().as_ref().unwrap())
}

pub fn at__uint64__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u64>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn at__uint__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u64>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn at__uintptr__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<usize>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn at__big__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<big>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[(*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone();
}

pub fn at__uint8__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u8>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn at__small__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<small>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[(*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone();
}

pub fn at__uint32__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u32>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn at__uint16__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u16>>>) -> i64 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn put__uint64__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u64>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = ((*i.borrow().as_ref().unwrap())) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn put__uint__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u64>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = ((*i.borrow().as_ref().unwrap())) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn put__uintptr__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<usize>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = ((*i.borrow().as_ref().unwrap())) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn put__big__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<big>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = (*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn put__uint8__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u8>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = ((*i.borrow().as_ref().unwrap())) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn put__small__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<small>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = (*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn put__uint32__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u32>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = ((*i.borrow().as_ref().unwrap())) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn put__uint16__int(s: Rc<RefCell<Option<Vec<i64>>>>, i: Rc<RefCell<Option<u16>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    { let __idx = ((*i.borrow().as_ref().unwrap())) as usize; let __rhs = (*v.borrow().as_ref().unwrap()); (*s.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
}

pub fn cut__uint64__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u64>>>, hi: Rc<RefCell<Option<u64>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut__uint__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u64>>>, hi: Rc<RefCell<Option<u64>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut__uintptr__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<usize>>>, hi: Rc<RefCell<Option<usize>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut__big__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<big>>>, hi: Rc<RefCell<Option<big>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*lo.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (*(*hi.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut__uint8__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u8>>>, hi: Rc<RefCell<Option<u8>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut__small__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<small>>>, hi: Rc<RefCell<Option<small>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*lo.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (*(*hi.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut__uint32__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u32>>>, hi: Rc<RefCell<Option<u32>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut__uint16__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u16>>>, hi: Rc<RefCell<Option<u16>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__uint64__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u64>>>, hi: Rc<RefCell<Option<u64>>>, max: Rc<RefCell<Option<u64>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = ((*max.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__uint__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u64>>>, hi: Rc<RefCell<Option<u64>>>, max: Rc<RefCell<Option<u64>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = ((*max.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__uintptr__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<usize>>>, hi: Rc<RefCell<Option<usize>>>, max: Rc<RefCell<Option<usize>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = ((*max.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__big__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<big>>>, hi: Rc<RefCell<Option<big>>>, max: Rc<RefCell<Option<big>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = (*(*lo.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (*(*hi.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = (*(*max.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__uint8__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u8>>>, hi: Rc<RefCell<Option<u8>>>, max: Rc<RefCell<Option<u8>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = ((*max.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__small__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<small>>>, hi: Rc<RefCell<Option<small>>>, max: Rc<RefCell<Option<small>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = (*(*lo.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (*(*hi.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = (*(*max.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__uint32__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u32>>>, hi: Rc<RefCell<Option<u32>>>, max: Rc<RefCell<Option<u32>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = ((*max.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn cut_max__uint16__int(s: Rc<RefCell<Option<Vec<i64>>>>, lo: Rc<RefCell<Option<u16>>>, hi: Rc<RefCell<Option<u16>>>, max: Rc<RefCell<Option<u16>>>) -> Rc<RefCell<Option<Vec<i64>>>> {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*lo.borrow().as_ref().unwrap())) as usize; let __high = ((*hi.borrow().as_ref().unwrap())) as usize; let __max = ((*max.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) })));
}

pub fn byte_at__uint64__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u64>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i.borrow().as_ref().unwrap())) as usize] }
}

pub fn byte_at__uint64__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<u64>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn byte_at__uint__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u64>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i.borrow().as_ref().unwrap())) as usize] }
}

pub fn byte_at__uint__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<u64>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn byte_at__uintptr__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<usize>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i.borrow().as_ref().unwrap())) as usize] }
}

pub fn byte_at__uintptr__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<usize>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn byte_at__big__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<big>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize] }
}

pub fn byte_at__big__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<big>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[(*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone();
}

pub fn byte_at__uint8__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u8>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i.borrow().as_ref().unwrap())) as usize] }
}

pub fn byte_at__uint8__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<u8>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn byte_at__small__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<small>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize] }
}

pub fn byte_at__small__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<small>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[(*(*i.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone();
}

pub fn byte_at__uint32__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u32>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i.borrow().as_ref().unwrap())) as usize] }
}

pub fn byte_at__uint32__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<u32>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn byte_at__uint16__string(s: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u16>>>) -> u8 {
    { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i.borrow().as_ref().unwrap())) as usize] }
}

pub fn byte_at__uint16__slice_byte(s: Rc<RefCell<Option<Vec<u8>>>>, i: Rc<RefCell<Option<u16>>>) -> u8 {
    let mut s = Rc::new(RefCell::new((*s.borrow()).clone()));
    return (*s.borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap())) as usize].clone();
}

pub fn every__uint64(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u64>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[({ let __bin_i = (*i_closure_clone.borrow().as_ref().unwrap()).clone(); __bin_i - __bin_i }) as usize].clone()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__uint64__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__uint64__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__uint64__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__uint64__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(0 as u64))), Rc::new(RefCell::new(Some(1 as u64))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__uint64__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__uint64__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

pub fn every__uint(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u64>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[({ let __bin_i = (*i_closure_clone.borrow().as_ref().unwrap()).clone(); __bin_i - __bin_i }) as usize].clone()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__uint__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__uint__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__uint__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__uint__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(0 as u64))), Rc::new(RefCell::new(Some(1 as u64))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__uint__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__uint__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

pub fn every__uintptr(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<usize>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[({ let __bin_i = (*i_closure_clone.borrow().as_ref().unwrap()).clone(); __bin_i - __bin_i }) as usize].clone()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__uintptr__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__uintptr__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__uintptr__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__uintptr__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(0 as usize))), Rc::new(RefCell::new(Some(1 as usize))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__uintptr__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__uintptr__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

pub fn every__big(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<big>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[((*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as usize].clone()[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__big__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__big__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__big__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__big__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(big(Rc::new(RefCell::new(Some(0 as u64))))))), Rc::new(RefCell::new(Some(big(Rc::new(RefCell::new(Some(1 as u64))))))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__big__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__big__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

pub fn every__uint8(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u8>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[({ let __bin_i = (*i_closure_clone.borrow().as_ref().unwrap()).clone(); __bin_i - __bin_i }) as usize].clone()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__uint8__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__uint8__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__uint8__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__uint8__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(0 as u8))), Rc::new(RefCell::new(Some(1 as u8))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__uint8__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__uint8__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

pub fn every__small(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<small>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[((*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as usize].clone()[(*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__small__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__small__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__small__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__small__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(small(Rc::new(RefCell::new(Some(0 as u8))))))), Rc::new(RefCell::new(Some(small(Rc::new(RefCell::new(Some(1 as u8))))))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__small__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__small__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = (*(*i_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

pub fn every__uint32(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u32>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[({ let __bin_i = (*i_closure_clone.borrow().as_ref().unwrap()).clone(); __bin_i - __bin_i }) as usize].clone()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__uint32__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__uint32__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__uint32__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__uint32__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(0 as u32))), Rc::new(RefCell::new(Some(1 as u32))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__uint32__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__uint32__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

pub fn every__uint16(name: Rc<RefCell<Option<String>>>, i: Rc<RefCell<Option<u16>>>) {
    let mut s = Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])));
    let mut a = Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])));
    let mut n = Rc::new(RefCell::new(Some(table_(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64, 4i64])))))));
    let mut p = a.clone();
    let mut t = Rc::new(RefCell::new(Some("h\u{e9}y".to_string())));
    let mut l = Rc::new(RefCell::new(Some(list_(Rc::new(RefCell::new(Some(vec![1i64, 2i64, 3i64])))))));
    let mut x = Rc::new(RefCell::new(Some(text_(Rc::new(RefCell::new(Some("abc".to_string())))))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*a_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let n_closure_clone = n.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named array".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_array = (*n_closure_clone.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array pointer".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*p_closure_clone.borrow().as_ref().unwrap())[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let l_closure_clone = l.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __seq_holder = { let __named_slice = l_closure_clone.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice }; let __seq_index = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let x_closure_clone = x.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " named string".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __s = &((*(*x_closure_clone.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize] }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; (*s_closure_clone.borrow_mut().as_mut().unwrap())[__idx] = __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __rhs = 7; let mut __seq_guard = a_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + __rhs; };
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " pointer store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        { let __idx = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let mut __seq_guard = p_closure_clone.borrow_mut(); let __seq = __seq_guard.as_mut().unwrap(); __seq[__idx] = __seq[__idx] + 1; }
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoSliceElemPtr::new(s_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array address".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", { let __v = (*GoArrayElemPtr::new(a_closure_clone.clone(), ((*i_closure_clone.borrow().as_ref().unwrap())) as usize).borrow().as_ref().unwrap()).clone(); __v }));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " both".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = (1) as usize; let __max = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " high of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = 0; let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " low of max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let mut __seq = { let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __cloned = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); __cloned }; let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; let __max = (2) as usize; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let a_closure_clone = a.clone(); let i_closure_clone = i.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = a_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize, 3) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let p_closure_clone = p.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " array max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __array_cell = p_closure_clone.clone(); GoSlice::from_array_rc_cell(&__array_cell, 0, (1) as usize, ((*i_closure_clone.borrow().as_ref().unwrap())) as usize) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __high = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; __s[..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " string low past high".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*t_closure_clone.borrow().as_ref().unwrap()).clone()); let __low = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize; let __high = (1) as usize; __s[__low..__high].to_string() }))).borrow().as_ref().unwrap())));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " nested".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*Rc::new(RefCell::new(Some(vec![{ let __slice_holder = s_closure_clone.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }]))).borrow().as_ref().unwrap())[({ let __bin_i = (*i_closure_clone.borrow().as_ref().unwrap()).clone(); __bin_i - __bin_i }) as usize].clone()[((*i_closure_clone.borrow().as_ref().unwrap())) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", at__uint16__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic store".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        put__uint16__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some(1))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic slice".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut__uint16__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic max".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&cut_max__uint16__int(s_closure_clone.clone(), Rc::new(RefCell::new(Some(0 as u16))), Rc::new(RefCell::new(Some(1 as u16))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let t_closure_clone = t.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " generic bytes".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{} {}", format!("{}", byte_at__uint16__string(Rc::new(RefCell::new(Some({ let __arg_holder = t_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))), format!("{}", byte_at__uint16__slice_byte(Rc::new(RefCell::new(Some({ let __arg_value = ((*t_closure_clone.borrow().as_ref().unwrap())).as_bytes().to_go_slice(); __arg_value }))), Rc::new(RefCell::new(Some({ let __arg_holder = i_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let i_closure_clone = i.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some({ let __arg_value = format!("{}{}", (*name.borrow().as_ref().unwrap()), " two at once".to_string()); __arg_value }))), Rc::new(RefCell::new(Some(Rc::new(move || {
        {
            let __go_lhs_sequence_0 = s_closure_clone.clone();
            let __go_lhs_index_0 = (0) as usize;
            let __go_lhs_sequence_1 = s_closure_clone.clone();
            let __go_lhs_index_1 = ((*i_closure_clone.borrow().as_ref().unwrap())) as usize;
            let __tmp_0 = 5;
            let __tmp_1 = 6;
            (*__go_lhs_sequence_0.borrow_mut().as_mut().unwrap())[__go_lhs_index_0] = __tmp_0;
            (*__go_lhs_sequence_1.borrow_mut().as_mut().unwrap())[__go_lhs_index_1] = __tmp_1;
        };
    }) as Rc<dyn Fn() -> ()>))));
    println!("{} {} {} {}", format!("{}", format_slice(&s)), format!("{}", format_slice(&a)), format!("{}", (*n.borrow().as_ref().unwrap())), format!("{}", format_slice(&{ let __named_slice = l.borrow().as_ref().map(|__v| __v.0.clone()).unwrap_or_else(|| Rc::new(RefCell::new(None))); __named_slice })));
}

fn main() {
    go_install_panic_exit();
    let mut top = Rc::new(RefCell::new(Some((9223372036854775808u64))));
    every__uint64(Rc::new(RefCell::new(Some("uint64".to_string()))), Rc::new(RefCell::new(Some({ let __arg_value = hide__uint64(Rc::new(RefCell::new(Some({ let __arg_holder = top.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() })))); __arg_value }))));
    every__uint(Rc::new(RefCell::new(Some("uint".to_string()))), Rc::new(RefCell::new(Some({ let __arg_value = hide__uint(Rc::new(RefCell::new(Some({ let __arg_value = (*Rc::new(RefCell::new(Some((*top.borrow().as_ref().unwrap()) as u64))).borrow().as_ref().unwrap()) + 5 as u64; __arg_value })))); __arg_value }))));
    every__uintptr(Rc::new(RefCell::new(Some("uintptr".to_string()))), Rc::new(RefCell::new(Some(hide__uintptr(Rc::new(RefCell::new(Some(!(0 as usize) as usize))))))));
    every__big(Rc::new(RefCell::new(Some("named".to_string()))), hide__big(Rc::new(RefCell::new(Some({ let __arg_value = big(Rc::new(RefCell::new(Some((*top.borrow().as_ref().unwrap()) as u64)))); __arg_value })))));
    every__uint8(Rc::new(RefCell::new(Some("uint8".to_string()))), Rc::new(RefCell::new(Some(hide__uint8(Rc::new(RefCell::new(Some(200 as u8))))))));
    every__small(Rc::new(RefCell::new(Some("named uint8".to_string()))), hide__small(Rc::new(RefCell::new(Some(small(Rc::new(RefCell::new(Some(3 as u8)))))))));
    every__uint32(Rc::new(RefCell::new(Some("uint32".to_string()))), Rc::new(RefCell::new(Some(hide__uint32(Rc::new(RefCell::new(Some(!(0 as u32) as u32))))))));
    every__uint16(Rc::new(RefCell::new(Some("inside".to_string()))), Rc::new(RefCell::new(Some(hide__uint16(Rc::new(RefCell::new(Some(1 as u16))))))));

    let mut s = Rc::new(RefCell::new(Some(vec![0i64; (3) as usize])));
    let mut m = hide__int(Rc::new(RefCell::new(Some(-1))));
    let mut i8 = hide__int8(Rc::new(RefCell::new(Some(-(5) as i8))));
    let mut i32 = hide__int32(Rc::new(RefCell::new(Some(9 as i32))));
    let m_closure_clone = m.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some("int".to_string()))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[(m_closure_clone) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i8_closure_clone = i8.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some("int8".to_string()))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", (*s_closure_clone.borrow().as_ref().unwrap())[(i8_closure_clone) as usize].clone()));
    }) as Rc<dyn Fn() -> ()>))));
    let i32_closure_clone = i32.clone(); let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some("int32".to_string()))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (i32_closure_clone) as usize; let __high = __seq.len(); let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some("mixed".to_string()))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (hide__uint8(Rc::new(RefCell::new(Some(2 as u8))))) as usize; let __high = (hide__int(Rc::new(RefCell::new(Some(1))))) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let s_closure_clone = s.clone(); r#try(Rc::new(RefCell::new(Some("mixed the other way".to_string()))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", format_slice(&Rc::new(RefCell::new(Some({ let __seq_holder = s_closure_clone.clone(); let __seq_guard = __seq_holder.borrow(); let __source_cap = __seq_guard.as_ref().map(|__v| __v.capacity()).unwrap_or(0); let mut __seq = __seq_guard.as_ref().cloned().unwrap_or_default(); std::mem::drop(__seq_guard); let __low = (hide__int(Rc::new(RefCell::new(Some(2))))) as usize; let __high = (hide__uint8(Rc::new(RefCell::new(Some(1 as u8))))) as usize; let __max = __source_cap; __seq.reslice3_zeroed(__low, __high, __max) }))))));
    }) as Rc<dyn Fn() -> ()>))));
    let top_closure_clone = top.clone(); r#try(Rc::new(RefCell::new(Some("make".to_string()))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", ({ let __len = (*Rc::new(RefCell::new(Some(vec![0i64; (hide__uint64(Rc::new(RefCell::new(Some({ let __arg_holder = top_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))) as usize]))).borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    }) as Rc<dyn Fn() -> ()>))));
    let top_closure_clone = top.clone(); r#try(Rc::new(RefCell::new(Some("make with a capacity".to_string()))), Rc::new(RefCell::new(Some(Rc::new(move || {
        println!("{}", format!("{}", ({ let __len = (*Rc::new(RefCell::new(Some({ let mut v: Vec<i64> = (0..(hide__uint64(Rc::new(RefCell::new(Some({ let __arg_holder = top_closure_clone.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).clone() }))))) as usize).map(|_| 0i64).collect(); v.truncate((1) as usize); v }))).borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));
    }) as Rc<dyn Fn() -> ()>))));
}