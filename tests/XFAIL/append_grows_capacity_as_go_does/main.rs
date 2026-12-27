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


/// A nil interface value in a slot that holds a Box<dyn Any>, such as a
/// []any element: it copies, prints and compares as nil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GoNilAny;

/// Runs an append, __store, for elements whose Go copy is not their Clone,
/// such as a struct of cells. When the append moves the slice to a new
/// backing array, the elements it carried over are replaced with __copy of
/// them, so the old array and the new one share nothing.
trait GoSliceAppendCopying<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T);
}

impl<T: Clone> GoSliceAppendCopying<T> for GoSlice<T> {
    fn go_append_copying(&mut self, __store: impl FnOnce(&mut Self), __copy: impl Fn(&T) -> T) {
        let __before = self.clone();
        let __len = self.len();
        __store(self);
        if !self.shares_backing_with(&__before) {
            for __i in 0..__len.min(self.len()) {
                let __value = __copy(&self.as_slice()[__i]);
                self.as_mut_slice()[__i] = __value;
            }
        }
    }
}

/// Go's append for a []any, whose elements have no Clone: in place while
/// the slice has room, else into a new backing array holding __copy of the
/// elements, so a full slice that shares its array with another one leaves
/// that array as it was. An element __copy has no copy for, such as a
/// channel or a function, leaves the append to GoSliceAppendBoxed.
trait GoSliceAppendInterfaces<T> {
    fn push_copying_with(&mut self, __value: T, __copy: impl Fn(&T) -> Option<T>);
    fn extend_copying_with<I: GoSliceBoxedValues<T>>(&mut self, __values: I, __copy: impl Fn(&T) -> Option<T>);
}

impl<T> GoSliceAppendInterfaces<T> for GoSlice<T>
where
    GoSlice<T>: GoSliceAppendBoxed<T>,
{
    fn push_copying_with(&mut self, __value: T, __copy: impl Fn(&T) -> Option<T>) {
        if self.len() == self.capacity() {
            go_slice_copy_into_own_array(self, &__copy);
        }
        GoSliceAppendBoxed::push(self, __value);
    }
    fn extend_copying_with<I: GoSliceBoxedValues<T>>(&mut self, __values: I, __copy: impl Fn(&T) -> Option<T>) {
        let __values = __values.into_boxed_values();
        if self.len() + __values.len() > self.capacity() {
            go_slice_copy_into_own_array(self, &__copy);
        }
        GoSliceAppendBoxed::extend(self, __values);
    }
}

fn go_slice_copy_into_own_array<T>(__slice: &mut GoSlice<T>, __copy: &impl Fn(&T) -> Option<T>)
where
    GoSlice<T>: GoSliceAppendBoxed<T>,
{
    let mut __own = GoSlice::with_capacity(__slice.capacity());
    for __elem in __slice.as_slice() {
        match __copy(__elem) {
            Some(__elem_copy) => GoSliceAppendBoxed::push(&mut __own, __elem_copy),
            None => return,
        }
    }
    *__slice = __own;
}

fn go_any_try_clone(value: &dyn Any) -> Option<Box<dyn Any>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<GoNilAny>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Vec<AnonymousStruct1>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Vec<Rc<RefCell<Option<point>>>>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Vec<String>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Vec<i32>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Vec<i64>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Vec<point>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    if let Some(v) = value.downcast_ref::<Rc<RefCell<Option<Vec<u8>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any>); }
    None
}

fn go_any_clone(value: &dyn Any) -> Box<dyn Any> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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

#[derive(Debug, Clone)]
pub struct point {
    pub x: Rc<RefCell<Option<i64>>>,
    pub y: Rc<RefCell<Option<i64>>>,
    pub z: Rc<RefCell<Option<i64>>>,
}

impl point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_0_2 = { let __guard = self.z.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
            z: __go_clone_0_2,
        }
    }
}


impl Default for point {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        let __go_default_0_1 = Rc::new(RefCell::new(Some(0)));
        let __go_default_0_2 = Rc::new(RefCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
            z: __go_default_0_2,
        }
    }
}

impl std::fmt::Display for point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.y.borrow().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", (*self.z.borrow().as_ref().unwrap()));
        write!(f, "{{{} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2)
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

pub(crate) static kept_1: GoGlobal<Vec<Box<dyn Any>>> = GoGlobal::new();


fn __go_init_globals() {
    *kept_1.borrow_mut() = Some(Vec::nil());
}


pub fn grown__struct0(name: Rc<RefCell<Option<String>>>, start: Rc<RefCell<Option<Vec<AnonymousStruct1>>>>, more: Rc<RefCell<Option<Vec<AnonymousStruct1>>>>) {
    let mut start = Rc::new(RefCell::new((*start.borrow()).clone()));
    let mut more = Rc::new(RefCell::new((*more.borrow()).clone()));
    let mut s = { let __append_target = start.clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().map(|__go_elem| __go_elem.__go_value_clone()).collect(); let mut __appended: Vec<AnonymousStruct1> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.extend(__append_values); }, |__go_elem| __go_elem.__go_value_clone()); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*s.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

pub fn grown__string(name: Rc<RefCell<Option<String>>>, start: Rc<RefCell<Option<Vec<String>>>>, more: Rc<RefCell<Option<Vec<String>>>>) {
    let mut start = Rc::new(RefCell::new((*start.borrow()).clone()));
    let mut more = Rc::new(RefCell::new((*more.borrow()).clone()));
    let mut s = { let __append_target = start.clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<String> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*s.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

pub fn grown__point(name: Rc<RefCell<Option<String>>>, start: Rc<RefCell<Option<Vec<point>>>>, more: Rc<RefCell<Option<Vec<point>>>>) {
    let mut start = Rc::new(RefCell::new((*start.borrow()).clone()));
    let mut more = Rc::new(RefCell::new((*more.borrow()).clone()));
    let mut s = { let __append_target = start.clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().map(|__go_elem| __go_elem.__go_value_clone()).collect(); let mut __appended: Vec<point> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.extend(__append_values); }, |__go_elem| __go_elem.__go_value_clone()); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*s.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

pub fn grown__ptr_point(name: Rc<RefCell<Option<String>>>, start: Rc<RefCell<Option<Vec<Rc<RefCell<Option<point>>>>>>>, more: Rc<RefCell<Option<Vec<Rc<RefCell<Option<point>>>>>>>) {
    let mut start = Rc::new(RefCell::new((*start.borrow()).clone()));
    let mut more = Rc::new(RefCell::new((*more.borrow()).clone()));
    let mut s = { let __append_target = start.clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<Rc<RefCell<Option<point>>>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*s.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

pub fn grown__int32(name: Rc<RefCell<Option<String>>>, start: Rc<RefCell<Option<Vec<i32>>>>, more: Rc<RefCell<Option<Vec<i32>>>>) {
    let mut start = Rc::new(RefCell::new((*start.borrow()).clone()));
    let mut more = Rc::new(RefCell::new((*more.borrow()).clone()));
    let mut s = { let __append_target = start.clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<i32> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*s.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

pub fn grown__int(name: Rc<RefCell<Option<String>>>, start: Rc<RefCell<Option<Vec<i64>>>>, more: Rc<RefCell<Option<Vec<i64>>>>) {
    let mut start = Rc::new(RefCell::new((*start.borrow()).clone()));
    let mut more = Rc::new(RefCell::new((*more.borrow()).clone()));
    let mut s = { let __append_target = start.clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<i64> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*s.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

pub fn grown__byte(name: Rc<RefCell<Option<String>>>, start: Rc<RefCell<Option<Vec<u8>>>>, more: Rc<RefCell<Option<Vec<u8>>>>) {
    let mut start = Rc::new(RefCell::new((*start.borrow()).clone()));
    let mut more = Rc::new(RefCell::new((*more.borrow()).clone()));
    let mut s = { let __append_target = start.clone(); let __append_values: Vec<_> = { let __slice_holder = more.clone(); let __slice_guard = __slice_holder.borrow(); __slice_guard.as_ref().map(|__v| __v.clone()).unwrap_or_default() }.iter().cloned().collect(); let mut __appended: Vec<u8> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", ({ let __len = (*s.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));
}

pub fn one_by_one__byte(name: Rc<RefCell<Option<String>>>, n: Rc<RefCell<Option<i64>>>, v: Rc<RefCell<Option<u8>>>) {
    let mut s: Rc<RefCell<Option<Vec<u8>>>> = Rc::new(RefCell::new(None));

    let mut last = Rc::new(RefCell::new(Some((-1i64))));
    print!("{}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }));
    for _ in 0..(({ let __range_len = (*n.borrow().as_ref().unwrap()); __range_len }) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s.clone(); let __append_value = (*v.borrow().as_ref().unwrap()).clone(); let mut __appended: Vec<u8> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push(__append_value); Rc::new(RefCell::new(Some(__appended))) })); *s.borrow_mut() = __slice_header; };
        if ((*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64) != ((*last.borrow().as_ref().unwrap()) as i64) {
        { let new_val = (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64; *last.borrow_mut() = Some(new_val); };
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*last.borrow().as_ref().unwrap()).clone(); __v }));
    }
    }
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!();
}

pub fn one_by_one__int(name: Rc<RefCell<Option<String>>>, n: Rc<RefCell<Option<i64>>>, v: Rc<RefCell<Option<i64>>>) {
    let mut s: Rc<RefCell<Option<Vec<i64>>>> = Rc::new(RefCell::new(None));

    let mut last = Rc::new(RefCell::new(Some((-1i64))));
    print!("{}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }));
    for _ in 0..(({ let __range_len = (*n.borrow().as_ref().unwrap()); __range_len }) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s.clone(); let __append_value = (*v.borrow().as_ref().unwrap()).clone(); let mut __appended: Vec<i64> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push(__append_value); Rc::new(RefCell::new(Some(__appended))) })); *s.borrow_mut() = __slice_header; };
        if ((*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64) != ((*last.borrow().as_ref().unwrap()) as i64) {
        { let new_val = (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64; *last.borrow_mut() = Some(new_val); };
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*last.borrow().as_ref().unwrap()).clone(); __v }));
    }
    }
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!();
}

pub fn one_by_one__string(name: Rc<RefCell<Option<String>>>, n: Rc<RefCell<Option<i64>>>, v: Rc<RefCell<Option<String>>>) {
    let mut s: Rc<RefCell<Option<Vec<String>>>> = Rc::new(RefCell::new(None));

    let mut last = Rc::new(RefCell::new(Some((-1i64))));
    print!("{}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }));
    for _ in 0..(({ let __range_len = (*n.borrow().as_ref().unwrap()); __range_len }) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s.clone(); let __append_value = (*v.borrow().as_ref().unwrap()).clone(); let mut __appended: Vec<String> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push(__append_value); Rc::new(RefCell::new(Some(__appended))) })); *s.borrow_mut() = __slice_header; };
        if ((*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64) != ((*last.borrow().as_ref().unwrap()) as i64) {
        { let new_val = (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64; *last.borrow_mut() = Some(new_val); };
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*last.borrow().as_ref().unwrap()).clone(); __v }));
    }
    }
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!();
}

pub fn one_by_one__point(name: Rc<RefCell<Option<String>>>, n: Rc<RefCell<Option<i64>>>, v: Rc<RefCell<Option<point>>>) {
    let mut s: Rc<RefCell<Option<Vec<point>>>> = Rc::new(RefCell::new(None));

    let mut last = Rc::new(RefCell::new(Some((-1i64))));
    print!("{}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }));
    for _ in 0..(({ let __range_len = (*n.borrow().as_ref().unwrap()); __range_len }) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s.clone(); let __append_value = (*v.borrow().as_ref().unwrap()).__go_value_clone(); let mut __appended: Vec<point> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.go_append_copying(|__go_slice| { __go_slice.push(__append_value); }, |__go_elem| __go_elem.__go_value_clone()); Rc::new(RefCell::new(Some(__appended))) })); *s.borrow_mut() = __slice_header; };
        if ((*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64) != ((*last.borrow().as_ref().unwrap()) as i64) {
        { let new_val = (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64; *last.borrow_mut() = Some(new_val); };
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*last.borrow().as_ref().unwrap()).clone(); __v }));
    }
    }
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(s.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!();
}

pub fn one_by_one__any(name: Rc<RefCell<Option<String>>>, n: Rc<RefCell<Option<i64>>>, v: Rc<RefCell<Option<Box<dyn Any>>>>) {
    let mut s: Rc<RefCell<Option<Vec<Box<dyn Any>>>>> = Rc::new(RefCell::new(None));

    let mut last = Rc::new(RefCell::new(Some((-1i64))));
    print!("{}", format!("{}", { let __v = (*name.borrow().as_ref().unwrap()).clone(); __v }));
    for _ in 0..(({ let __range_len = (*n.borrow().as_ref().unwrap()); __range_len }) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = s.clone(); let __append_value = { let __any_holder = v.clone(); let __any_guard = __any_holder.borrow(); match __any_guard.as_ref() { Some(__any) => go_any_clone(__any.as_ref()), None => Box::new(GoNilAny) as Box<dyn Any> } }; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) })); *s.borrow_mut() = __slice_header; };
        if ((*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64) != ((*last.borrow().as_ref().unwrap()) as i64) {
        { let new_val = (*s.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0) as i64; *last.borrow_mut() = Some(new_val); };
        print!("{}{}", format!("{}", " ".to_string()), format!("{}", { let __v = (*last.borrow().as_ref().unwrap()).clone(); __v }));
    }
    }
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new((*s.borrow().as_ref().unwrap()).clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!();
}

fn main() {
    go_install_panic_exit();
    __go_init_all();
    let mut ints: Rc<RefCell<Option<Vec<i64>>>> = Rc::new(RefCell::new(None));
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = ints.clone(); let __append_values = vec![1, 2, 3, 4, 5]; let mut __appended: Vec<i64> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); Rc::new(RefCell::new(Some(__appended))) })); *ints.borrow_mut() = __slice_header; };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(ints.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", "five ints".to_string()), format!("{}", ({ let __len = (*ints.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*ints.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));

    let mut bytes: Rc<RefCell<Option<Vec<u8>>>> = Rc::new(RefCell::new(None));
    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = bytes.clone(); let __append_value = ('a' as u8) as u8; let mut __appended: Vec<u8> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push(__append_value); Rc::new(RefCell::new(Some(__appended))) })); *bytes.borrow_mut() = __slice_header; };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(bytes.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", "one byte".to_string()), format!("{}", ({ let __len = (*bytes.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*bytes.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));

    { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = bytes.clone(); let __append_values: Vec<_> = "a string past the first eight".to_string().as_bytes().iter().cloned().collect(); let mut __appended: Vec<u8> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.extend(__append_values); let __append_was_nil = (*__append_target.borrow()).is_none(); Rc::new(RefCell::new(if __append_was_nil && __appended.len() == 0 { None } else { Some(__appended) })) })); *bytes.borrow_mut() = __slice_header; };
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(bytes.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", "bytes of a string".to_string()), format!("{}", ({ let __len = (*bytes.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*bytes.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));

    let mut big: Rc<RefCell<Option<Vec<i64>>>> = Rc::new(RefCell::new(None));
    for i in 0..((600) as i64) {
        { let __slice_header = GoSliceHeader::go_slice_header(&({ let __append_target = big.clone(); let __append_value = i; let mut __appended: Vec<i64> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push(__append_value); Rc::new(RefCell::new(Some(__appended))) })); *big.borrow_mut() = __slice_header; };
    }
    { let new_val = { let __collection_holder = { let __append_target = kept_1.clone(); let __append_value = Box::new(big.clone()) as Box<dyn Any>; let mut __appended: Vec<Box<dyn Any>> = (*__append_target.borrow()).clone().unwrap_or_default(); __appended.push_copying_with(__append_value, |__go_elem| go_any_try_clone(__go_elem.as_ref())); Rc::new(RefCell::new(Some(__appended))) }.clone(); let __collection_guard = __collection_holder.borrow(); (*__collection_guard).clone() }; *kept_1.borrow_mut() = new_val; };
    println!("{} {} {}", format!("{}", "600 ints".to_string()), format!("{}", ({ let __len = (*big.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })), format!("{}", (*big.borrow()).as_ref().map(|__v| __v.capacity()).unwrap_or(0)));

    grown__struct0(Rc::new(RefCell::new(Some("empty structs".to_string()))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(vec![AnonymousStruct1 {  }, AnonymousStruct1 {  }]))));
    grown__string(Rc::new(RefCell::new(Some("three strings".to_string()))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(vec!["a".to_string(), "b".to_string(), "c".to_string()]))));
    grown__point(Rc::new(RefCell::new(Some("three points".to_string()))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(vec![point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))), z: Rc::new(RefCell::new(Some(0))) }, point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))), z: Rc::new(RefCell::new(Some(0))) }, point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))), z: Rc::new(RefCell::new(Some(0))) }]))));
    grown__ptr_point(Rc::new(RefCell::new(Some("three pointers".to_string()))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(vec![Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))), z: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(None))]))));
    grown__int32(Rc::new(RefCell::new(Some("past twice the old".to_string()))), Rc::new(RefCell::new(Some({ let mut v: Vec<i32> = (0..(4) as usize).map(|_| 0i32).collect(); v.truncate((3) as usize); v }))), Rc::new(RefCell::new(Some(vec![1 as i32, 2 as i32, 3 as i32, 4 as i32, 5 as i32, 6 as i32, 7 as i32, 8 as i32]))));
    grown__int(Rc::new(RefCell::new(Some("from 300".to_string()))), Rc::new(RefCell::new(Some(vec![0i64; (300) as usize]))), Rc::new(RefCell::new(Some(vec![1]))));
    grown__byte(Rc::new(RefCell::new(Some("past the size classes".to_string()))), Rc::new(RefCell::new(Some(vec![0u8; (40000) as usize]))), Rc::new(RefCell::new(Some(vec![1 as u8]))));

    one_by_one__byte(Rc::new(RefCell::new(Some("bytes".to_string()))), Rc::new(RefCell::new(Some(3000))), Rc::new(RefCell::new(Some(1 as u8))));
    one_by_one__int(Rc::new(RefCell::new(Some("ints".to_string()))), Rc::new(RefCell::new(Some(3000))), Rc::new(RefCell::new(Some(1))));
    one_by_one__string(Rc::new(RefCell::new(Some("strings".to_string()))), Rc::new(RefCell::new(Some(3000))), Rc::new(RefCell::new(Some("s".to_string()))));
    one_by_one__point(Rc::new(RefCell::new(Some("points".to_string()))), Rc::new(RefCell::new(Some(3000))), Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))), z: Rc::new(RefCell::new(Some(0))) }))));
    one_by_one__any(Rc::new(RefCell::new(Some("interfaces".to_string()))), Rc::new(RefCell::new(Some(3000))), Rc::new(RefCell::new(Some(Box::new(1i64) as Box<dyn Any>))).clone());
}

#[derive(Debug, Clone, Default)]
pub struct AnonymousStruct1 {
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
