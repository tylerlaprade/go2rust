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
pub struct Bits(pub Rc<RefCell<Option<u8>>>);

impl Clone for Bits {
    fn clone(&self) -> Self {
        let __value = (*self.0.borrow()).clone();
        Bits(Rc::new(RefCell::new(__value)))
    }
}

impl Default for Bits {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Some(Default::default()))))
    }
}

impl Display for Bits {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow().as_ref().unwrap())
    }
}

impl PartialEq for Bits {
    fn eq(&self, other: &Self) -> bool {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left == __right
    }
}

impl PartialEq<u8> for Bits {
    fn eq(&self, other: &u8) -> bool {
        *self.0.borrow().as_ref().unwrap() == *other
    }
}

impl PartialOrd for Bits {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.partial_cmp(&__right)
    }
}

impl PartialOrd<u8> for Bits {
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        self.0.borrow().as_ref().unwrap().partial_cmp(other)
    }
}

impl PartialEq<Bits> for u8 {
    fn eq(&self, other: &Bits) -> bool {
        *self == *other.0.borrow().as_ref().unwrap()
    }
}

impl PartialOrd<Bits> for u8 {
    fn partial_cmp(&self, other: &Bits) -> Option<std::cmp::Ordering> {
        self.partial_cmp(other.0.borrow().as_ref().unwrap())
    }
}

impl std::ops::Add for Bits {
    type Output = Bits;
    fn add(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Add<u8> for Bits {
    type Output = Bits;
    fn add(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() + other))))
    }
}

impl std::ops::Add<Bits> for u8 {
    type Output = Bits;
    fn add(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self + *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub for Bits {
    type Output = Bits;
    fn sub(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Sub<u8> for Bits {
    type Output = Bits;
    fn sub(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() - other))))
    }
}

impl std::ops::Sub<Bits> for u8 {
    type Output = Bits;
    fn sub(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self - *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul for Bits {
    type Output = Bits;
    fn mul(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Mul<u8> for Bits {
    type Output = Bits;
    fn mul(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() * other))))
    }
}

impl std::ops::Mul<Bits> for u8 {
    type Output = Bits;
    fn mul(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self * *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div for Bits {
    type Output = Bits;
    fn div(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() / *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Div<u8> for Bits {
    type Output = Bits;
    fn div(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() / other))))
    }
}

impl std::ops::Div<Bits> for u8 {
    type Output = Bits;
    fn div(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self / *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem for Bits {
    type Output = Bits;
    fn rem(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() % *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Rem<u8> for Bits {
    type Output = Bits;
    fn rem(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() % other))))
    }
}

impl std::ops::Rem<Bits> for u8 {
    type Output = Bits;
    fn rem(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self % *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd for Bits {
    type Output = Bits;
    fn bitand(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitAnd<u8> for Bits {
    type Output = Bits;
    fn bitand(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() & other))))
    }
}

impl std::ops::BitAnd<Bits> for u8 {
    type Output = Bits;
    fn bitand(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self & *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr for Bits {
    type Output = Bits;
    fn bitor(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitOr<u8> for Bits {
    type Output = Bits;
    fn bitor(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() | other))))
    }
}

impl std::ops::BitOr<Bits> for u8 {
    type Output = Bits;
    fn bitor(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self | *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor for Bits {
    type Output = Bits;
    fn bitxor(self, other: Self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::BitXor<u8> for Bits {
    type Output = Bits;
    fn bitxor(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some(*self.0.borrow().as_ref().unwrap() ^ other))))
    }
}

impl std::ops::BitXor<Bits> for u8 {
    type Output = Bits;
    fn bitxor(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some(self ^ *other.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Not for Bits {
    type Output = Bits;
    fn not(self) -> Bits {
        Bits(Rc::new(RefCell::new(Some(!*self.0.borrow().as_ref().unwrap()))))
    }
}

impl std::ops::Shl for Bits {
    type Output = Bits;
    fn shl(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i32> for Bits {
    type Output = Bits;
    fn shl(self, other: i32) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i8> for Bits {
    type Output = Bits;
    fn shl(self, other: i8) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i16> for Bits {
    type Output = Bits;
    fn shl(self, other: i16) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<i64> for Bits {
    type Output = Bits;
    fn shl(self, other: i64) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u32> for Bits {
    type Output = Bits;
    fn shl(self, other: u32) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u8> for Bits {
    type Output = Bits;
    fn shl(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u16> for Bits {
    type Output = Bits;
    fn shl(self, other: u16) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<u64> for Bits {
    type Output = Bits;
    fn shl(self, other: u64) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shl<usize> for Bits {
    type Output = Bits;
    fn shl(self, other: usize) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr for Bits {
    type Output = Bits;
    fn shr(self, other: Bits) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (*other.0.borrow().as_ref().unwrap()) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i32> for Bits {
    type Output = Bits;
    fn shr(self, other: i32) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i8> for Bits {
    type Output = Bits;
    fn shr(self, other: i8) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i16> for Bits {
    type Output = Bits;
    fn shr(self, other: i16) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<i64> for Bits {
    type Output = Bits;
    fn shr(self, other: i64) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u32> for Bits {
    type Output = Bits;
    fn shr(self, other: u32) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u8> for Bits {
    type Output = Bits;
    fn shr(self, other: u8) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u16> for Bits {
    type Output = Bits;
    fn shr(self, other: u16) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<u64> for Bits {
    type Output = Bits;
    fn shr(self, other: u64) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl std::ops::Shr<usize> for Bits {
    type Output = Bits;
    fn shr(self, other: usize) -> Bits {
        Bits(Rc::new(RefCell::new(Some({ let __shift_x = *self.0.borrow().as_ref().unwrap(); let __shift_c = (other) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))
    }
}

impl Eq for Bits {}

impl Ord for Bits {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let __left = { self.0.borrow().as_ref().cloned() };
        let __right = { other.0.borrow().as_ref().cloned() };
        __left.cmp(&__right)
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct point {
    pub x: Rc<RefCell<Option<i64>>>,
    pub y: Rc<RefCell<Option<i64>>>,
}

impl point {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.x.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        let __go_clone_0_1 = { let __guard = self.y.borrow(); Rc::new(RefCell::new((*__guard).clone())) };
        Self {
            x: __go_clone_0_0,
            y: __go_clone_0_1,
        }
    }
}


impl Default for point {
    fn default() -> Self {
        let __go_default_0_0 = Rc::new(RefCell::new(Some(0)));
        let __go_default_0_1 = Rc::new(RefCell::new(Some(0)));
        Self {
            x: __go_default_0_0,
            y: __go_default_0_1,
        }
    }
}

impl std::fmt::Display for point {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.x.borrow().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.y.borrow().as_ref().unwrap()));
        write!(f, "{{{} {}}}", __go_fmt_0, __go_fmt_1)
    }
}


pub fn bits(a: Rc<RefCell<Option<i64>>>, b: Rc<RefCell<Option<i64>>>, c: Rc<RefCell<Option<i64>>>) {
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a + b with c".to_string()), format!("{}", ((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) + i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) + i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) + ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) + ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) + ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) + ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) + ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a - b with c".to_string()), format!("{}", ((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) - i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) - i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) - ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) - ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) - ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) - ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a * b with c".to_string()), format!("{}", ((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) * ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", { let __shift_x = (((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) * ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })), format!("{}", { let __shift_x = (((*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a / b with c".to_string()), format!("{}", (i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) + (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) - (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))), format!("{}", i64::wrapping_div(i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem((i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))), format!("{}", i64::wrapping_rem(i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) & (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) | (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) ^ (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) & ! (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = (((i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))), format!("{}", { let __shift_x = ((i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = (((i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()), ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))), format!("{}", { let __shift_x = ((i64::wrapping_div((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a % b with c".to_string()), format!("{}", (i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) + (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) - (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div((i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))), format!("{}", i64::wrapping_div(i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem((i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))), format!("{}", i64::wrapping_rem(i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) & (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) | (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) ^ (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))) & ! (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = (((i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))), format!("{}", { let __shift_x = ((i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = (((i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap()))))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()), ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))), format!("{}", { let __shift_x = ((i64::wrapping_rem((*a.borrow().as_ref().unwrap()), (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a & b with c".to_string()), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) & ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", { let __shift_x = (((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) & ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })), format!("{}", { let __shift_x = (((*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a | b with c".to_string()), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) | (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) | i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) | (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) | i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) | ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) | { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) | ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) | { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a ^ b with c".to_string()), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) ^ { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) ^ ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })), format!("{}", (*a.borrow().as_ref().unwrap()) ^ { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a &^ b with c".to_string()), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) + (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) - (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_div((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())), (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap())))), format!("{}", i64::wrapping_rem((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", ((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())) & ! (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })), format!("{}", { let __shift_x = (((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap())))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", (*a.borrow().as_ref().unwrap()) & ! ({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })), format!("{}", { let __shift_x = (((*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a << b with c".to_string()), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) + (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) + (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) - (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) - (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) * (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), (*c.borrow().as_ref().unwrap()))), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = (((i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", i64::wrapping_div({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }, (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), (*c.borrow().as_ref().unwrap()))), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = (((i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", i64::wrapping_rem({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }, (*c.borrow().as_ref().unwrap()))), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) & (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } & (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) | (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } | (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) ^ (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } ^ (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = (({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = (({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a >> b with c".to_string()), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) + (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) + (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) - (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) - (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) * (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) * (*c.borrow().as_ref().unwrap())), format!("{}", i64::wrapping_div(({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), (*c.borrow().as_ref().unwrap()))), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = (((i64::wrapping_div((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", i64::wrapping_div({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }, (*c.borrow().as_ref().unwrap()))), format!("{}", i64::wrapping_rem(({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), (*c.borrow().as_ref().unwrap()))), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = (((i64::wrapping_rem((*b.borrow().as_ref().unwrap()), (*c.borrow().as_ref().unwrap()))))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", i64::wrapping_rem({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }, (*c.borrow().as_ref().unwrap()))), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) & (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } & (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) | (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } | (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) ^ (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } ^ (*c.borrow().as_ref().unwrap())), format!("{}", ({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((((*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = (({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", { let __shift_x = ((({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((({ let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }), format!("{}", { let __shift_x = (({ let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }));
}

pub fn named(a: Rc<RefCell<Option<Bits>>>, b: Rc<RefCell<Option<Bits>>>, c: Rc<RefCell<Option<Bits>>>) {
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a + b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })))))));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a - b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })))))));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a * b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))));
    println!("{}", format!("{}", "a / b with c, wrapping".to_string()));
    println!("{}", format!("{}", "a % b with c, wrapping".to_string()));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a & b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a | b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })))))));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a ^ b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ { let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })))))));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a &^ b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! ({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a << b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = (({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = (({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "a >> b with c, wrapping".to_string()), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } + (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } - (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } * (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } & (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } | (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } ^ (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some((({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()) & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())))) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some(({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } } & ! (*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap()))))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = (({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = (({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = (({ let __shift_x = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } })) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))), format!("{}", Bits(Rc::new(RefCell::new(Some({ let __shift_x = ({ let __shift_x = ((*(*a.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as u8; let __shift_c = ((*(*b.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }) as u8; let __shift_c = ((*(*c.borrow().as_ref().unwrap()).0.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { (__shift_x >> (__shift_bits - 1)) >> 1 } else { __shift_x >> (__shift_c as u32) } }))))));
}

pub fn compared(a: Rc<RefCell<Option<i64>>>, b: Rc<RefCell<Option<i64>>>, c: Rc<RefCell<Option<i64>>>, p: Rc<RefCell<Option<bool>>>, q: Rc<RefCell<Option<bool>>>) {
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "compared by ==".to_string()), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } == (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*p.borrow().as_ref().unwrap()) == ((*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap())) != (*q.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap())), format!("{}", !((*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap())) || (*q.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "compared by !=".to_string()), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } != (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*p.borrow().as_ref().unwrap()) == ((*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap())) != (*q.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap())), format!("{}", !((*a.borrow().as_ref().unwrap()) != (*b.borrow().as_ref().unwrap())) || (*q.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "compared by <".to_string()), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } < (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*p.borrow().as_ref().unwrap()) == ((*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap())) != (*q.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap())), format!("{}", !((*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap())) || (*q.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "compared by <=".to_string()), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } <= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*p.borrow().as_ref().unwrap()) == ((*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap())) != (*q.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap())), format!("{}", !((*a.borrow().as_ref().unwrap()) <= (*b.borrow().as_ref().unwrap())) || (*q.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "compared by >".to_string()), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } > (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*p.borrow().as_ref().unwrap()) == ((*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap())) != (*q.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap())), format!("{}", !((*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap())) || (*q.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())));
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", format!("{}", "compared by >=".to_string()), format!("{}", (*a.borrow().as_ref().unwrap()) + (*b.borrow().as_ref().unwrap()) >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) + (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) - (*b.borrow().as_ref().unwrap()) >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) - (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * (*b.borrow().as_ref().unwrap()) >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) * (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & (*b.borrow().as_ref().unwrap()) >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) & (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) | (*b.borrow().as_ref().unwrap()) >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) | (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) ^ (*b.borrow().as_ref().unwrap()) >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) ^ (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) & ! (*b.borrow().as_ref().unwrap()) >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) & ! (*c.borrow().as_ref().unwrap())), format!("{}", { let __shift_x = ((*a.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*b.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } } >= (*c.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= { let __shift_x = ((*b.borrow().as_ref().unwrap())) as i64; let __shift_c = ((*c.borrow().as_ref().unwrap())) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }), format!("{}", (*p.borrow().as_ref().unwrap()) == ((*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()))), format!("{}", ((*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap())) != (*q.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap())), format!("{}", !((*a.borrow().as_ref().unwrap()) >= (*b.borrow().as_ref().unwrap())) || (*q.borrow().as_ref().unwrap()) && (*p.borrow().as_ref().unwrap())));
    println!("{} {} {} {} {} {} {} {} {} {}", format!("{}", "both".to_string()), format!("{}", (*p.borrow().as_ref().unwrap()) && (*q.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) && ((*q.borrow().as_ref().unwrap()) || (*a.borrow().as_ref().unwrap()) < (*b.borrow().as_ref().unwrap()))), format!("{}", ((*p.borrow().as_ref().unwrap()) || (*q.borrow().as_ref().unwrap())) && (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap())), format!("{}", (*p.borrow().as_ref().unwrap()) || (*q.borrow().as_ref().unwrap()) && (*a.borrow().as_ref().unwrap()) > (*b.borrow().as_ref().unwrap())), format!("{}", ((*p.borrow().as_ref().unwrap()) == (*q.borrow().as_ref().unwrap())) == ((*a.borrow().as_ref().unwrap()) == (*b.borrow().as_ref().unwrap()))), format!("{}", ((*p.borrow().as_ref().unwrap()) == (*q.borrow().as_ref().unwrap())) == (*p.borrow().as_ref().unwrap())), format!("{}", !(*p.borrow().as_ref().unwrap()) && !(*q.borrow().as_ref().unwrap())), format!("{}", !((*p.borrow().as_ref().unwrap()) && (*q.borrow().as_ref().unwrap()))), format!("{}", (*p.borrow().as_ref().unwrap()) && !((*q.borrow().as_ref().unwrap()) || (*p.borrow().as_ref().unwrap()))));
}

pub fn casts(a: Rc<RefCell<Option<i64>>>, b: Rc<RefCell<Option<i32>>>, c: Rc<RefCell<Option<u8>>>, s: Rc<RefCell<Option<String>>>) {
    println!("{} {} {} {} {} {}", format!("{}", (*Rc::new(RefCell::new(Some((*b.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap()) < (*a.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) < (*Rc::new(RefCell::new(Some((*b.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) + (*Rc::new(RefCell::new(Some((*b.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap()) < (*a.borrow().as_ref().unwrap())), format!("{}", (*a.borrow().as_ref().unwrap()) * (*Rc::new(RefCell::new(Some((*c.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap()) < (*a.borrow().as_ref().unwrap()) + (*Rc::new(RefCell::new(Some((*b.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some((*c.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap()) << 1 < (*a.borrow().as_ref().unwrap())), format!("{}", (*Rc::new(RefCell::new(Some((*a.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap()) < (*Rc::new(RefCell::new(Some((*b.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap()) + 1 as i64));
    println!("{} {} {} {} {} {} {}", format!("{}", { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(0) as usize] } < ('z' as u8)), format!("{}", ('a' as u8) < { let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(0) as usize] }), format!("{}", (*Rc::new(RefCell::new(Some({ let __s = &((*s.borrow().as_ref().unwrap()).clone()); __s.as_bytes()[(0) as usize] } as i32))).borrow().as_ref().unwrap()) < ('z' as i32)), format!("{}", ('a' as i32) + (*b.borrow().as_ref().unwrap()) < ('z' as i32)), format!("{}", (*b.borrow().as_ref().unwrap()) + ('a' as i32) < ('z' as i32)), format!("{}", (*b.borrow().as_ref().unwrap()) - ('a' as i32) > ('z' as i32)), format!("{}", ('a' as i32) < (*b.borrow().as_ref().unwrap()) + 1 as i32));
    println!("{} {} {} {} {} {} {} {}", format!("{}", -((*a.borrow().as_ref().unwrap())) + (*Rc::new(RefCell::new(Some((*b.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap())), format!("{}", -((((*a.borrow().as_ref().unwrap()) + (*Rc::new(RefCell::new(Some((*b.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap()))))), format!("{}", (*a.borrow().as_ref().unwrap()) - -((*a.borrow().as_ref().unwrap()))), format!("{}", (*a.borrow().as_ref().unwrap()) - (-((*a.borrow().as_ref().unwrap())))), format!("{}", !(*a.borrow().as_ref().unwrap()) & (*Rc::new(RefCell::new(Some((*c.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap())), format!("{}", !(((*a.borrow().as_ref().unwrap()) & (*Rc::new(RefCell::new(Some((*c.borrow().as_ref().unwrap()) as i64))).borrow().as_ref().unwrap())))), format!("{}", 5 - (3 - (*a.borrow().as_ref().unwrap()))), format!("{}", 10 - (*a.borrow().as_ref().unwrap()) - 2));
}

pub fn floats(x: Rc<RefCell<Option<f64>>>, y: Rc<RefCell<Option<f64>>>, z: Rc<RefCell<Option<f64>>>, s: Rc<RefCell<Option<String>>>, t: Rc<RefCell<Option<String>>>) {
    println!("{} {} {} {} {} {} {} {} {} {}", { let __text = go_float_string((((*x.borrow().as_ref().unwrap()) + (*y.borrow().as_ref().unwrap())) + (*z.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) + ((*y.borrow().as_ref().unwrap()) + (*z.borrow().as_ref().unwrap()))) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) + (*y.borrow().as_ref().unwrap()) + (*z.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) - ((*y.borrow().as_ref().unwrap()) - (*z.borrow().as_ref().unwrap()))) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) * (*y.borrow().as_ref().unwrap()) + (*z.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) * ((*y.borrow().as_ref().unwrap()) + (*z.borrow().as_ref().unwrap()))) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) / (*y.borrow().as_ref().unwrap()) * (*z.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) / ((*y.borrow().as_ref().unwrap()) * (*z.borrow().as_ref().unwrap()))) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) * (*y.borrow().as_ref().unwrap()) / (*z.borrow().as_ref().unwrap())) as f64, false); __text }, { let __text = go_float_string(((*x.borrow().as_ref().unwrap()) * ((*y.borrow().as_ref().unwrap()) / (*z.borrow().as_ref().unwrap()))) as f64, false); __text });
    println!("{} {} {} {} {} {} {}", format!("{}", format!("{}{}", (format!("{}{}", (*s.borrow().as_ref().unwrap()), (*t.borrow().as_ref().unwrap()))), (*s.borrow().as_ref().unwrap()))), format!("{}", format!("{}{}", (*s.borrow().as_ref().unwrap()), (format!("{}{}", (*t.borrow().as_ref().unwrap()), (*s.borrow().as_ref().unwrap()))))), format!("{}", format!("{}{}", (*s.borrow().as_ref().unwrap()), (*t.borrow().as_ref().unwrap())) == format!("{}{}", (*t.borrow().as_ref().unwrap()), (*s.borrow().as_ref().unwrap()))), format!("{}", format!("{}{}", (*s.borrow().as_ref().unwrap()), (*t.borrow().as_ref().unwrap())) < format!("{}{}", (*t.borrow().as_ref().unwrap()), (*s.borrow().as_ref().unwrap()))), format!("{}", ((format!("{}{}", (*s.borrow().as_ref().unwrap()), (*t.borrow().as_ref().unwrap()))).len() as i64) + (1 as i64)), format!("{}", { let __s = &((format!("{}{}", (*s.borrow().as_ref().unwrap()), (*t.borrow().as_ref().unwrap())))); __s.as_bytes()[(1) as usize] }), format!("{}", format!("{}{}", (*Rc::new(RefCell::new(Some({ let __s = &((format!("{}{}", (*s.borrow().as_ref().unwrap()), (*t.borrow().as_ref().unwrap())))); let __low = (1) as usize; __s[__low..].to_string() }))).borrow().as_ref().unwrap()), (*s.borrow().as_ref().unwrap()))));
}

pub fn conditions(p: Rc<RefCell<Option<point>>>, list: Rc<RefCell<Option<Vec<i64>>>>, n: Rc<RefCell<Option<i64>>>) -> Rc<RefCell<Option<String>>> {
    let mut list = Rc::new(RefCell::new((*list.borrow()).clone()));
    if ((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }) && (*n.borrow().as_ref().unwrap()) > 1 {
        return Rc::new(RefCell::new(Some("both".to_string())));
    }
    if (*n.borrow().as_ref().unwrap()) > 1 && ((*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(3))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() } || (*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(4))), y: Rc::new(RefCell::new(Some(3))), ..Default::default() }) {
        return Rc::new(RefCell::new(Some("either".to_string())));
    }
    if (*p.borrow().as_ref().unwrap()) == point { x: Rc::new(RefCell::new(Some(5))), y: Rc::new(RefCell::new(Some(6))), ..Default::default() } || (*n.borrow().as_ref().unwrap()) == 7 && (*(*p.borrow().as_ref().unwrap()).x.borrow().as_ref().unwrap()) > 0 as i64 || (*n.borrow().as_ref().unwrap()) == 8 {
            return Rc::new(RefCell::new(Some("listed".to_string())));
        } else if ((*n.borrow().as_ref().unwrap()) + 1) * 2 == 20 {
            return Rc::new(RefCell::new(Some("computed".to_string())));
        } else if (({ let __len = (*list.borrow()).as_ref().map(|__v| __v.len()).unwrap_or(0); __len }) as i64) > (0 as i64) && (*list.borrow().as_ref().unwrap())[(0) as usize].clone() * 2 + 1 == (*n.borrow().as_ref().unwrap()) {
            return Rc::new(RefCell::new(Some("indexed".to_string())));
        } else if { let __f_holder = Rc::new(RefCell::new(Some({ let n_closure_clone = n.clone(); Rc::new(move || -> i64 {
        (*n_closure_clone.borrow().as_ref().unwrap())
    }) as Rc<dyn Fn() -> i64> }))); let __f: Rc<dyn Fn() -> i64> = __f_holder.borrow().as_ref().unwrap().clone(); (__f)() } - 1 == 40 || (*n.borrow().as_ref().unwrap()) < 0 {
            return Rc::new(RefCell::new(Some("called".to_string())));
        }
    Rc::new(RefCell::new(Some("none".to_string())))
}

fn main() {
    go_install_panic_exit();
    for v in vec![[9i64, 7i64, 2i64], [(-100i64), 13i64, 3i64], [4099i64, 11i64, 2i64]].iter().copied() {
        bits(Rc::new(RefCell::new(Some(v[(0) as usize].clone()))), Rc::new(RefCell::new(Some(v[(1) as usize].clone()))), Rc::new(RefCell::new(Some(v[(2) as usize].clone()))));
        compared(Rc::new(RefCell::new(Some(v[(0) as usize].clone()))), Rc::new(RefCell::new(Some(v[(1) as usize].clone()))), Rc::new(RefCell::new(Some(v[(2) as usize].clone()))), Rc::new(RefCell::new(Some(v[(0) as usize].clone() > 0))), Rc::new(RefCell::new(Some(v[(1) as usize].clone() > 3))));
    }
    named(Rc::new(RefCell::new(Some(Bits(Rc::new(RefCell::new(Some(250 as u8))))))), Rc::new(RefCell::new(Some(Bits(Rc::new(RefCell::new(Some(7 as u8))))))), Rc::new(RefCell::new(Some(Bits(Rc::new(RefCell::new(Some(3 as u8))))))));
    named(Rc::new(RefCell::new(Some(Bits(Rc::new(RefCell::new(Some(1 as u8))))))), Rc::new(RefCell::new(Some(Bits(Rc::new(RefCell::new(Some(2 as u8))))))), Rc::new(RefCell::new(Some(Bits(Rc::new(RefCell::new(Some(5 as u8))))))));
    casts(Rc::new(RefCell::new(Some(300))), Rc::new(RefCell::new(Some(-7 as i32))), Rc::new(RefCell::new(Some(200 as u8))), Rc::new(RefCell::new(Some("hello".to_string()))));
    floats(Rc::new(RefCell::new(Some(0.1))), Rc::new(RefCell::new(Some(0.2))), Rc::new(RefCell::new(Some(0.3))), Rc::new(RefCell::new(Some("ab".to_string()))), Rc::new(RefCell::new(Some("ba".to_string()))));
    println!("{} {} {} {} {} {} {} {}", format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(2)))).borrow().as_ref().unwrap())), format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(3))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(2)))).borrow().as_ref().unwrap())), format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(5))), y: Rc::new(RefCell::new(Some(6))), ..Default::default() }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(0)))).borrow().as_ref().unwrap())), format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(0))), ..Default::default() }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(7)))).borrow().as_ref().unwrap())), format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(9)))).borrow().as_ref().unwrap())), format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(Some(vec![3i64]))), Rc::new(RefCell::new(Some(7)))).borrow().as_ref().unwrap())), format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(41)))).borrow().as_ref().unwrap())), format!("{}", (*conditions(Rc::new(RefCell::new(Some(point { x: Rc::new(RefCell::new(Some(0))), y: Rc::new(RefCell::new(Some(0))) }))), Rc::new(RefCell::new(None)), Rc::new(RefCell::new(Some(4)))).borrow().as_ref().unwrap())));
    let (mut sum, mut i) = (Rc::new(RefCell::new(Some(1i64))), Rc::new(RefCell::new(Some(3i64))));
    { let __rhs = (*i.borrow().as_ref().unwrap()) * 2 - ((*i.borrow().as_ref().unwrap()) - 1); let mut guard = sum.borrow_mut(); *guard = Some(guard.as_ref().unwrap() + __rhs); };
    { let new_val = { let __shift_x = ((*sum.borrow().as_ref().unwrap())) as i64; let __shift_c = (((*i.borrow().as_ref().unwrap()) - 1)) as i128; if __shift_c < 0 { panic!("runtime error: negative shift amount") } let __shift_bits = (std::mem::size_of_val(&__shift_x) * 8) as u32; if __shift_c >= __shift_bits as i128 { 0 } else { __shift_x << (__shift_c as u32) } }; *sum.borrow_mut() = Some(new_val); };
    { let __rhs = i64::wrapping_rem((*sum.borrow().as_ref().unwrap()), ((*i.borrow().as_ref().unwrap()) + 2)); let mut guard = sum.borrow_mut(); *guard = Some(guard.as_ref().unwrap() - __rhs); };
    { let __rhs = 1 | (*i.borrow().as_ref().unwrap()); let mut guard = sum.borrow_mut(); *guard = Some(guard.as_ref().unwrap() & ! __rhs); };
    println!("{} {} {} {}", format!("{}", { let __v = (*sum.borrow().as_ref().unwrap()).clone(); __v }), format!("{}", -((-((*i.borrow().as_ref().unwrap()))))), format!("{}", std::cmp::min(((*i.borrow().as_ref().unwrap()) + 1 as i64), (((*sum.borrow().as_ref().unwrap()) - 1) * 2 as i64))), format!("{}", (*Rc::new(RefCell::new(Some([1i64, 2i64, 3i64]))).borrow().as_ref().unwrap())[((*i.borrow().as_ref().unwrap()) - 2) as usize].clone()));
}