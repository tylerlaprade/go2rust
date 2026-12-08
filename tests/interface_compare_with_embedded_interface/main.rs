#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use std::any::Any;
use std::cell::{RefCell};
use std::collections::BTreeMap;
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

pub trait Inner: std::fmt::Display + Any {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_adapted(&self) -> Option<&dyn Any> { None }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool;
    fn a(&self) -> Rc<RefCell<Option<String>>>;
}

impl Clone for Box<dyn Inner> {
    fn clone(&self) -> Self {
        Inner::__go_clone_box_inner(self.as_ref())
    }
}

/// Outer embeds Inner.
pub trait Outer: Inner + std::fmt::Display + Any {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer>;
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool;
    fn b(&self) -> Rc<RefCell<Option<String>>>;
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
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        (**self).a()
    }
}

/// Deep embeds Inner through Outer.
pub trait Deep: Outer + std::fmt::Display + Any {
    fn __go_clone_box_deep(&self) -> Box<dyn Deep>;
    fn __go_eq_deep(&self, other: &dyn Deep) -> bool;
    fn c(&self) -> Rc<RefCell<Option<String>>>;
}

impl Clone for Box<dyn Deep> {
    fn clone(&self) -> Self {
        Deep::__go_clone_box_deep(self.as_ref())
    }
}

impl Outer for Box<dyn Deep> {
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new((*self).clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        Outer::__go_eq_outer(&(**self), other)
    }
    fn b(&self) -> Rc<RefCell<Option<String>>> {
        (**self).b()
    }
}

impl Inner for Box<dyn Deep> {
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new((*self).clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        (**self).__go_as_any()
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        Inner::__go_eq_inner(&(**self), other)
    }
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        (**self).a()
    }
}

/// Wide has Inner's method without embedding it.
pub trait Wide: std::fmt::Display + Any {
    fn __go_clone_box_wide(&self) -> Box<dyn Wide>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_wide(&self, other: &dyn Wide) -> bool;
    fn a(&self) -> Rc<RefCell<Option<String>>>;
    fn w(&self) -> Rc<RefCell<Option<String>>>;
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
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        (*self.0).a()
    }
}

/// Narrow, too, has Inner's method without embedding it.
pub trait Narrow: std::fmt::Display + Any {
    fn __go_clone_box_narrow(&self) -> Box<dyn Narrow>;
    fn __go_as_any(&self) -> &dyn Any;
    fn __go_print(&self, plus: bool) -> String { if plus { format!("{:#}", self) } else { format!("{}", self) } }
    fn __go_eq_narrow(&self, other: &dyn Narrow) -> bool;
    fn a(&self) -> Rc<RefCell<Option<String>>>;
    fn n(&self) -> Rc<RefCell<Option<String>>>;
}

impl Clone for Box<dyn Narrow> {
    fn clone(&self) -> Self {
        Narrow::__go_clone_box_narrow(self.as_ref())
    }
}

#[derive(Clone)]
pub struct NarrowAsInner(pub Box<dyn Narrow>);

impl std::fmt::Display for NarrowAsInner {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl Inner for NarrowAsInner {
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
        if let Some(__other) = other.__go_adapted().and_then(|__adapted| __adapted.downcast_ref::<Box<dyn Narrow>>()) {
            return (*self.0).__go_eq_narrow(__other.as_ref());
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
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        (*self.0).a()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct n {
}

impl n {
    pub fn __go_value_clone(&self) -> Self {
        Self {
        }
    }
}

impl std::fmt::Display for n {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{{}}")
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


#[derive(Debug, Clone, PartialEq)]
pub struct p {
    pub n: Rc<RefCell<Option<i64>>>,
}

impl p {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.n.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            n: __go_clone_0_0,
        }
    }
}


impl Default for p {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        Self {
            n: __go_default_0_0,
        }
    }
}

impl std::fmt::Display for p {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.n.borrow().as_ref().unwrap()));
        write!(f, "{{{}}}", __go_fmt_0)
    }
}


impl n {
    pub fn a(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("na".to_string())))
    }

    pub fn n(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("nn".to_string())))
    }
}

impl Inner for n {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        n::a(self)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new(self.clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<n>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct nPtr(pub Rc<RefCell<Option<n>>>);

impl std::fmt::Display for nPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Inner for nPtr {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const n = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const n };
        let __recv = unsafe { &*__recv_ptr };
        n::a(__recv)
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<nPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Narrow for n {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        n::a(self)
    }
    fn n(&self) -> Rc<RefCell<Option<String>>> {
        n::n(self)
    }
    fn __go_clone_box_narrow(&self) -> Box<dyn Narrow> {
        Box::new(self.clone()) as Box<dyn Narrow>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_narrow(&self, other: &dyn Narrow) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<n>() {
            self == __other
        } else {
            false
        }
    }
}

impl Narrow for nPtr {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const n = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const n };
        let __recv = unsafe { &*__recv_ptr };
        n::a(__recv)
    }
    fn n(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const n = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const n };
        let __recv = unsafe { &*__recv_ptr };
        n::n(__recv)
    }
    fn __go_clone_box_narrow(&self) -> Box<dyn Narrow> {
        Box::new(self.clone()) as Box<dyn Narrow>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_print(&self, plus: bool) -> String {
        let __pointee = (*self.0.borrow()).clone();
        match __pointee.as_ref() { Some(__v) => if plus { format!("&{:#}", __v) } else { format!("&{}", __v) }, None => "<nil>".to_string() }
    }
    fn __go_eq_narrow(&self, other: &dyn Narrow) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<nPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl v {
    pub fn a(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("a".to_string())))
    }

    pub fn b(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("b".to_string())))
    }

    pub fn c(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("c".to_string())))
    }

    pub fn w(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("w".to_string())))
    }
}

impl Deep for v {
    fn c(&self) -> Rc<RefCell<Option<String>>> {
        v::c(self)
    }
    fn __go_clone_box_deep(&self) -> Box<dyn Deep> {
        Box::new(self.clone()) as Box<dyn Deep>
    }
    fn __go_eq_deep(&self, other: &dyn Deep) -> bool {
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

impl Deep for vPtr {
    fn c(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::c(__recv)
    }
    fn __go_clone_box_deep(&self) -> Box<dyn Deep> {
        Box::new(self.clone()) as Box<dyn Deep>
    }
    fn __go_eq_deep(&self, other: &dyn Deep) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<vPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Inner for v {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        v::a(self)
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

impl Inner for vPtr {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::a(__recv)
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
    fn b(&self) -> Rc<RefCell<Option<String>>> {
        v::b(self)
    }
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
    fn b(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::b(__recv)
    }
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
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        v::a(self)
    }
    fn w(&self) -> Rc<RefCell<Option<String>>> {
        v::w(self)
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
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::a(__recv)
    }
    fn w(&self) -> Rc<RefCell<Option<String>>> {
        let __recv_ptr: *const v = { let __recv_guard = self.0.borrow(); __recv_guard.as_ref().unwrap() as *const v };
        let __recv = unsafe { &*__recv_ptr };
        v::w(__recv)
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

impl p {
    pub fn a(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("pa".to_string())))
    }

    pub fn b(&self) -> Rc<RefCell<Option<String>>> {
        Rc::new(RefCell::new(Some("pb".to_string())))
    }
}

impl Inner for p {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        p::a(self)
    }
    fn __go_clone_box_inner(&self) -> Box<dyn Inner> {
        Box::new(self.clone()) as Box<dyn Inner>
    }
    fn __go_as_any(&self) -> &dyn Any {
        self
    }
    fn __go_eq_inner(&self, other: &dyn Inner) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<p>() {
            self == __other
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct pPtr(pub Rc<RefCell<Option<p>>>);

impl std::fmt::Display for pPtr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __guard = self.0.borrow();
        match __guard.as_ref() { Some(__v) => write!(f, "{:p}", __v as *const _), None => write!(f, "<nil>") }
    }
}

impl Inner for pPtr {
    fn a(&self) -> Rc<RefCell<Option<String>>> {
        __go_nil_recv_p_a(self.0.clone())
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
        if let Some(__other) = other.__go_as_any().downcast_ref::<pPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

impl Outer for p {
    fn b(&self) -> Rc<RefCell<Option<String>>> {
        p::b(self)
    }
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new(self.clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<p>() {
            self == __other
        } else {
            false
        }
    }
}

impl Outer for pPtr {
    fn b(&self) -> Rc<RefCell<Option<String>>> {
        __go_nil_recv_p_b(self.0.clone())
    }
    fn __go_clone_box_outer(&self) -> Box<dyn Outer> {
        Box::new(self.clone()) as Box<dyn Outer>
    }
    fn __go_eq_outer(&self, other: &dyn Outer) -> bool {
        if let Some(__other) = other.__go_as_any().downcast_ref::<pPtr>() {
            Rc::ptr_eq(&self.0, &__other.0)
        } else {
            false
        }
    }
}

pub fn inner_of(tag: Rc<RefCell<Option<String>>>, value: Rc<RefCell<Option<Box<dyn Inner>>>>) -> Rc<RefCell<Option<Box<dyn Inner>>>> {
    print!("{}{}", format!("{}", { let __v = (*tag.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()));
    { let __iface_value = value.borrow().clone(); Rc::new(RefCell::new(__iface_value)) }
}

pub fn outer_of(tag: Rc<RefCell<Option<String>>>, value: Rc<RefCell<Option<Box<dyn Outer>>>>) -> Rc<RefCell<Option<Box<dyn Outer>>>> {
    print!("{}{}", format!("{}", { let __v = (*tag.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", " ".to_string()));
    { let __iface_value = value.borrow().clone(); Rc::new(RefCell::new(__iface_value)) }
}

fn main() {
    go_install_panic_exit();
    let mut d: Rc<RefCell<Option<Box<dyn Outer>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Outer>)));
    let mut e: Rc<RefCell<Option<Box<dyn Inner>>>> = { let __inner: Option<Box<dyn Inner>> = (*d.borrow()).clone().map(|__v| -> Box<dyn Inner> { __v }); Rc::new(RefCell::new(__inner)) };
    println!("{} {} {}", format!("{}", { let __narrow_holder = d.clone(); let __wide_holder = e.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = e.clone(); let __narrow_holder = d.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = d.clone(); let __wide_holder = e.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; !__eq }));

    let mut f: Rc<RefCell<Option<Box<dyn Inner>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Inner>)));
    println!("{} {} {}", format!("{}", { let __narrow_holder = d.clone(); let __wide_holder = f.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = f.clone(); let __narrow_holder = d.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = d.clone(); let __wide_holder = f.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; !__eq }));

    let mut ptr = Rc::new(RefCell::new(Some(p { n: Rc::new(RefCell::new(Some(1))), ..Default::default() })));
    let mut g: Rc<RefCell<Option<Box<dyn Outer>>>> = Rc::new(RefCell::new(Some(Box::new(pPtr(ptr.clone())) as Box<dyn Outer>)));
    let mut h: Rc<RefCell<Option<Box<dyn Inner>>>> = Rc::new(RefCell::new(Some(Box::new(pPtr(ptr.clone())) as Box<dyn Inner>)));
    let mut i: Rc<RefCell<Option<Box<dyn Inner>>>> = Rc::new(RefCell::new(Some(Box::new(pPtr(Rc::new(RefCell::new(Some(p { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }))).clone())) as Box<dyn Inner>)));
    println!("{} {} {} {}", format!("{}", { let __narrow_holder = g.clone(); let __wide_holder = h.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = h.clone(); let __narrow_holder = g.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = g.clone(); let __wide_holder = i.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = i.clone(); let __narrow_holder = g.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }));

    let mut deep: Rc<RefCell<Option<Box<dyn Deep>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Deep>)));
    let mut outerOfDeep: Rc<RefCell<Option<Box<dyn Outer>>>> = { let __inner: Option<Box<dyn Outer>> = (*deep.borrow()).clone().map(|__v| -> Box<dyn Outer> { __v }); Rc::new(RefCell::new(__inner)) };
    let mut innerOfDeep: Rc<RefCell<Option<Box<dyn Inner>>>> = { let __inner: Option<Box<dyn Inner>> = (*deep.borrow()).clone().map(|__v| -> Box<dyn Inner> { __v }); Rc::new(RefCell::new(__inner)) };
    println!("{} {} {} {}", format!("{}", (*{ let __recv = (*deep.borrow().as_ref().unwrap()).clone(); let __result = __recv.a(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*outerOfDeep.borrow().as_ref().unwrap()).clone(); let __result = __recv.a(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*outerOfDeep.borrow().as_ref().unwrap()).clone(); let __result = __recv.b(); __result }.borrow().as_ref().unwrap())), format!("{}", (*{ let __recv = (*innerOfDeep.borrow().as_ref().unwrap()).clone(); let __result = __recv.a(); __result }.borrow().as_ref().unwrap())));
    println!("{} {} {} {}", format!("{}", { let __narrow_holder = deep.clone(); let __wide_holder = e.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Deep> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = e.clone(); let __narrow_holder = deep.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Deep> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = deep.clone(); let __wide_holder = f.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Deep> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = outerOfDeep.clone(); let __wide_holder = innerOfDeep.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }));

    let mut w: Rc<RefCell<Option<Box<dyn Wide>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Wide>)));
    println!("{} {} {} {}", format!("{}", { let __narrow_holder = w.clone(); let __wide_holder = e.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt = __narrow_guard.as_ref(); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __wide.__go_eq_inner(&WideAsInner((*__narrow).clone()) as &dyn Inner), _ => false }; __eq }), format!("{}", { let __wide_holder = e.clone(); let __narrow_holder = w.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt = __narrow_guard.as_ref(); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __wide.__go_eq_inner(&WideAsInner((*__narrow).clone()) as &dyn Inner), _ => false }; __eq }), format!("{}", { let __narrow_holder = w.clone(); let __wide_holder = f.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt = __narrow_guard.as_ref(); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __wide.__go_eq_inner(&WideAsInner((*__narrow).clone()) as &dyn Inner), _ => false }; __eq }), format!("{}", { let __wide_holder = f.clone(); let __narrow_holder = w.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt = __narrow_guard.as_ref(); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __wide.__go_eq_inner(&WideAsInner((*__narrow).clone()) as &dyn Inner), _ => false }; __eq }));

        // The operands run in source order, whichever is the wider.
    println!("{}", format!("{}", { let __wide_holder = inner_of(Rc::new(RefCell::new(Some("inner first".to_string()))), Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Inner>)))).clone(); let __narrow_holder = outer_of(Rc::new(RefCell::new(Some("then outer".to_string()))), Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Outer>)))).clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }));
    println!("{}", format!("{}", { let __narrow_holder = outer_of(Rc::new(RefCell::new(Some("outer first".to_string()))), Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Outer>)))).clone(); let __wide_holder = inner_of(Rc::new(RefCell::new(Some("then inner".to_string()))), Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(2))), ..Default::default() }) as Box<dyn Inner>)))).clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }));

        // A call that assigns the other operand runs before either is read, and
        // an operand converted from the other reads it.
    let mut cur = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Outer>)));
    let mut cur_closure_clone = cur.clone(); let mut reset = Rc::new(RefCell::new(Some(Rc::new(move || -> Rc<RefCell<Option<Box<dyn Inner>>>> {
        let mut cur_closure_clone = cur_closure_clone.clone();
        *cur_closure_clone.borrow_mut() = None;
        Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Inner>)))
    }) as Rc<dyn Fn() -> Rc<RefCell<Option<Box<dyn Inner>>>>>)));
    println!("{} {}", format!("{}", { let __go_cmp_call_1 = { let __f: Rc<dyn Fn() -> Rc<RefCell<Option<Box<dyn Inner>>>>> = reset.borrow().as_ref().unwrap().clone(); (__f)() }; let __go_binary_value = { let __wide_holder = __go_cmp_call_1.clone(); let __narrow_holder = cur.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }; __go_binary_value }), format!("{}", { let __nil_result = (*cur.borrow()).is_none(); __nil_result }));
    let mut r#in: Rc<RefCell<Option<Box<dyn Inner>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(3))), ..Default::default() }) as Box<dyn Inner>)));
    let mut in_closure_clone = r#in.clone(); let mut flip = Rc::new(RefCell::new(Some(Rc::new(move || -> Rc<RefCell<Option<Box<dyn Outer>>>> {
        let mut in_closure_clone = in_closure_clone.clone();
        { let __iface_handle = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(4))), ..Default::default() }) as Box<dyn Inner>))); let __iface_value = { let __iface_guard = __iface_handle.borrow(); (*__iface_guard).clone() }; *in_closure_clone.borrow_mut() = __iface_value; };
        Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(4))), ..Default::default() }) as Box<dyn Outer>)))
    }) as Rc<dyn Fn() -> Rc<RefCell<Option<Box<dyn Outer>>>>>)));
    println!("{}", format!("{}", { let __go_cmp_call_2 = { let __f: Rc<dyn Fn() -> Rc<RefCell<Option<Box<dyn Outer>>>>> = flip.borrow().as_ref().unwrap().clone(); (__f)() }; let __go_binary_value = { let __narrow_holder = __go_cmp_call_2.clone(); let __wide_holder = r#in.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }; __go_binary_value }));
    let mut again = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(5))), ..Default::default() }) as Box<dyn Outer>)));
    println!("{} {}", format!("{}", { let __narrow_holder = again.clone(); let __wide_holder = { let __inner: Option<Box<dyn Inner>> = (*again.borrow()).clone().map(|__v| -> Box<dyn Inner> { __v }); Rc::new(RefCell::new(__inner)) }.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = { let __inner: Option<Box<dyn Inner>> = (*again.borrow()).clone().map(|__v| -> Box<dyn Inner> { __v }); Rc::new(RefCell::new(__inner)) }.clone(); let __narrow_holder = again.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }));

        // A call in the right operand runs before an element of a map on the
        // left is read, as gc orders them.
    let mut m = Rc::new(RefCell::new(Some(BTreeMap::<i64, Rc<RefCell<Option<Box<dyn Inner>>>>>::from([(0i64, Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(0))) }) as Box<dyn Inner>))))]))));
    let m_closure_clone = m.clone(); let mut drop0 = Rc::new(RefCell::new(Some(Rc::new(move || -> Rc<RefCell<Option<Box<dyn Outer>>>> {
        { let __map_handle = m_closure_clone.clone(); let __delete_key = &0; let mut __map_guard = __map_handle.borrow_mut(); if let Some(__map) = __map_guard.as_mut() { __map.remove(__delete_key); } };
        Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(0))) }) as Box<dyn Outer>)))
    }) as Rc<dyn Fn() -> Rc<RefCell<Option<Box<dyn Outer>>>>>)));
    println!("{} {}", format!("{}", { let __go_cmp_call_3 = { let __f: Rc<dyn Fn() -> Rc<RefCell<Option<Box<dyn Outer>>>>> = drop0.borrow().as_ref().unwrap().clone(); (__f)() }; let __go_binary_value = { let __narrow_holder = __go_cmp_call_3.clone(); let __wide_holder = { let __map_holder = m.clone(); let __map_guard = __map_holder.borrow(); __map_guard.as_ref().and_then(|__map| __map.get(&0)).map(|__v| __v.clone()).unwrap_or_else(|| Default::default()) }.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }; __go_binary_value }), format!("{}", ({ let __len = (*m.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len })));

        // An Inner holding a Wide compares as the Wide it holds, with another
        // Inner and with a Wide (#531).
    let mut wideOne: Rc<RefCell<Option<Box<dyn Wide>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Wide>)));
    let mut innerOfWide: Rc<RefCell<Option<Box<dyn Inner>>>> = { let __inner: Option<Box<dyn Inner>> = (*wideOne.borrow()).clone().map(|__v| -> Box<dyn Inner> { Box::new(WideAsInner(__v)) as Box<dyn Inner> }); Rc::new(RefCell::new(__inner)) };
    let mut innerOfV: Rc<RefCell<Option<Box<dyn Inner>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Inner>)));
    let mut otherWide: Rc<RefCell<Option<Box<dyn Wide>>>> = Rc::new(RefCell::new(Some(Box::new(v { n: Rc::new(RefCell::new(Some(1))), ..Default::default() }) as Box<dyn Wide>)));
    let mut innerOfOther: Rc<RefCell<Option<Box<dyn Inner>>>> = { let __inner: Option<Box<dyn Inner>> = (*otherWide.borrow()).clone().map(|__v| -> Box<dyn Inner> { Box::new(WideAsInner(__v)) as Box<dyn Inner> }); Rc::new(RefCell::new(__inner)) };
    println!("{} {} {} {}", format!("{}", { let __left_value = { let __holder = innerOfWide.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Inner> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = innerOfV.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Inner> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = innerOfV.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Inner> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = innerOfWide.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Inner> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = innerOfWide.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Inner> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = f.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Inner> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = innerOfWide.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Inner> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = innerOfOther.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Inner> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }));
    println!("{} {} {}", format!("{}", { let __narrow_holder = wideOne.clone(); let __wide_holder = innerOfWide.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt = __narrow_guard.as_ref(); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __wide.__go_eq_inner(&WideAsInner((*__narrow).clone()) as &dyn Inner), _ => false }; __eq }), format!("{}", { let __wide_holder = innerOfWide.clone(); let __narrow_holder = wideOne.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt = __narrow_guard.as_ref(); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __wide.__go_eq_inner(&WideAsInner((*__narrow).clone()) as &dyn Inner), _ => false }; __eq }), format!("{}", { let __narrow_holder = w.clone(); let __wide_holder = innerOfWide.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt = __narrow_guard.as_ref(); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __wide.__go_eq_inner(&WideAsInner((*__narrow).clone()) as &dyn Inner), _ => false }; __eq }));

        // Values adapted from two interfaces, of two dynamic types.
    let mut innerOfNarrow: Rc<RefCell<Option<Box<dyn Inner>>>> = { let __inner: Option<Box<dyn Inner>> = (*Rc::new(RefCell::new(Some(Box::new(n {  }) as Box<dyn Narrow>))).borrow()).clone().map(|__v| -> Box<dyn Inner> { Box::new(NarrowAsInner(__v)) as Box<dyn Inner> }); Rc::new(RefCell::new(__inner)) };
    println!("{} {}", format!("{}", { let __left_value = { let __holder = innerOfNarrow.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Inner> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = innerOfWide.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Inner> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }), format!("{}", { let __left_value = { let __holder = innerOfWide.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __left_opt: Option<&dyn Inner> = __left_value.as_ref().map(|__v| __v.as_ref()); let __right_value = { let __holder = innerOfNarrow.clone(); let __value = (*__holder.borrow()).clone(); __value }; let __right_opt: Option<&dyn Inner> = __right_value.as_ref().map(|__v| __v.as_ref()); let __eq = match (__left_opt, __right_opt) { (None, None) => true, (Some(__left), Some(__right)) => __left.__go_eq_inner(__right), _ => false }; __eq }));

    let mut nilOuter: Rc<RefCell<Option<Box<dyn Outer>>>> = Rc::new(RefCell::new(None));
    let mut nilInner: Rc<RefCell<Option<Box<dyn Inner>>>> = Rc::new(RefCell::new(None));
    println!("{} {} {}", format!("{}", { let __narrow_holder = nilOuter.clone(); let __wide_holder = nilInner.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __narrow_holder = nilOuter.clone(); let __wide_holder = e.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }), format!("{}", { let __wide_holder = e.clone(); let __narrow_holder = nilOuter.clone(); let __narrow_guard = __narrow_holder.borrow(); let __narrow_opt: Option<&dyn Outer> = __narrow_guard.as_ref().map(|__v| __v.as_ref()); let __wide_guard = __wide_holder.borrow(); let __wide_opt: Option<&dyn Inner> = __wide_guard.as_ref().map(|__v| __v.as_ref()); let __eq = match (__narrow_opt, __wide_opt) { (None, None) => true, (Some(__narrow), Some(__wide)) => __narrow.__go_eq_inner(__wide), _ => false }; __eq }));
}

pub fn __go_nil_recv_p_a(__recv: Rc<RefCell<Option<p>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some("pa".to_string())))
}

pub fn __go_nil_recv_p_b(__recv: Rc<RefCell<Option<p>>>) -> Rc<RefCell<Option<String>>> {
    Rc::new(RefCell::new(Some("pb".to_string())))
}