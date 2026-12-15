//! Go slices: a window onto a backing array that other slices and
//! pointers may share.

use crate::mem::{read_any, write_any, Ptr, Zero};
use crate::panic::{self as gp, Bounds};

/// `[]T`: the address of the first element, the length and the capacity,
/// laid out as Go lays them out. A nil slice has a null pointer.
#[repr(C)]
pub struct Slice<T> {
    p: *mut T,
    len: usize,
    cap: usize,
}

unsafe impl<T> Send for Slice<T> {}
unsafe impl<T> Sync for Slice<T> {}

impl<T> Clone for Slice<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Slice<T> {}

impl<T> Zero for Slice<T> {
    #[inline]
    fn zero() -> Self {
        Slice { p: std::ptr::null_mut(), len: 0, cap: 0 }
    }
    const ZEROED: bool = true;
}

impl<T> Default for Slice<T> {
    fn default() -> Self {
        Self::zero()
    }
}

/// A backing array of `cap` zero values, on the collector's heap.
fn backing<T: Zero + 'static>(cap: usize) -> *mut T {
    if std::mem::size_of::<T>() == 0 {
        // Elements of size zero take no memory, however many: any
        // address that is not nil holds them, as gc's zerobase does.
        return std::ptr::NonNull::dangling().as_ptr();
    }
    if T::NO_POINTERS && cap > 0 {
        // Zero bytes are the zero value of a type without pointers.
        return crate::gc::alloc_no_pointers::<T>(cap);
    }
    let mut v: Vec<T> = Vec::with_capacity(cap);
    for _ in 0..cap {
        v.push(T::zero());
    }
    // A zero-capacity slice that is not nil still has an address, which
    // an empty Vec gives.
    v.leak().as_mut_ptr()
}

/// Go's sizes of the small allocation classes.
const CLASS_TO_SIZE: [usize; 68] = [
    0, 8, 16, 24, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 288, 320, 352, 384, 416,
    448, 480, 512, 576, 640, 704, 768, 896, 1024, 1152, 1280, 1408, 1536, 1792, 2048, 2304, 2688, 3072, 3200, 3456,
    4096, 4864, 5376, 6144, 6528, 6784, 6912, 8192, 9472, 9728, 10240, 10880, 12288, 13568, 14336, 16384, 18432,
    19072, 20480, 21760, 24576, 27264, 28672, 32768,
];

/// runtime.roundupsize: the size Go's allocator gives a request of `size`
/// bytes, which is what decides the capacity `append` grows a slice to.
fn roundupsize(size: usize, noscan: bool) -> usize {
    let mut req = size;
    if req <= 32768 - 8 {
        if !noscan && req > 512 {
            req += 8;
        }
        let class = CLASS_TO_SIZE.iter().copied().find(|&c| c >= req).unwrap_or(32768);
        return class - (req - size);
    }
    let page = 8192;
    let r = req + page - 1;
    if r < size {
        return size;
    }
    r & !(page - 1)
}

/// runtime.nextslicecap.
fn nextslicecap(new_len: usize, old_cap: usize) -> usize {
    let mut newcap = old_cap as isize;
    let doublecap = newcap + newcap;
    if new_len as isize > doublecap {
        return new_len;
    }
    const THRESHOLD: isize = 256;
    if (old_cap as isize) < THRESHOLD {
        return doublecap as usize;
    }
    loop {
        newcap += (newcap + 3 * THRESHOLD) >> 2;
        if newcap as u64 >= new_len as u64 {
            break;
        }
    }
    if newcap <= 0 {
        return new_len;
    }
    newcap as usize
}

/// The capacity Go gives a slice grown to hold `new_len` elements of
/// `size` bytes each, from `old_cap`.
pub fn grow_cap(new_len: usize, old_cap: usize, size: usize, noscan: bool) -> usize {
    let newcap = nextslicecap(new_len, old_cap);
    if size == 0 {
        return newcap;
    }
    let mem = roundupsize(newcap.saturating_mul(size), noscan);
    mem / size
}

impl<T> Slice<T> {
    #[inline]
    pub fn len(&self) -> isize {
        self.len as isize
    }

    #[inline]
    pub fn cap(&self) -> isize {
        self.cap as isize
    }

    #[inline]
    pub fn is_nil(&self) -> bool {
        self.p.is_null()
    }

    /// The address of the first element, for unsafe.SliceData.
    pub fn data(&self) -> Ptr<T> {
        Ptr::from_raw(self.p)
    }

    /// The elements, borrowed. The caller must not reach the same memory
    /// again meanwhile.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        if self.len == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.p, self.len) }
    }

    #[inline]
    pub fn as_mut_slice(&self) -> &mut [T] {
        if self.len == 0 {
            return &mut [];
        }
        unsafe { std::slice::from_raw_parts_mut(self.p, self.len) }
    }

    #[inline]
    fn check(&self, i: isize) -> usize {
        if i < 0 || i as u64 >= self.len as u64 {
            gp::bounds(Bounds::Index, i, self.len as isize)
        }
        i as usize
    }

    /// `&s[i]`.
    #[inline]
    pub fn index_addr(&self, i: isize) -> Ptr<T> {
        let i = self.check(i);
        Ptr::from_raw(unsafe { self.p.add(i) })
    }

    /// `s[i]`.
    #[inline]
    pub fn get(&self, i: isize) -> T
    where
        T: Clone,
    {
        let i = self.check(i);
        unsafe { read_any(self.p.add(i)) }
    }

    /// `s[i] = v`.
    #[inline]
    pub fn set(&self, i: isize, v: T) {
        let i = self.check(i);
        unsafe { write_any(self.p.add(i), v) }
    }

    /// `s[lo:hi:max]`.
    pub fn slice(&self, lo: Option<isize>, hi: Option<isize>, max: Option<isize>) -> Slice<T> {
        let (lo, hi, max) = slice_bounds(lo, hi, max, self.len as isize, self.cap as isize, false);
        self.reslice(lo, hi, max)
    }

    fn reslice(&self, lo: usize, hi: usize, max: usize) -> Slice<T> {
        if self.p.is_null() {
            return Slice::zero();
        }
        Slice { p: advance(self.p, lo, max - lo), len: hi - lo, cap: max - lo }
    }

    /// A slice of `len` elements at `p`, as unsafe.Slice makes.
    pub fn from_raw(p: *mut T, len: usize, cap: usize) -> Slice<T> {
        Slice { p, len, cap }
    }
}

/// The address of element `lo`, for a result with capacity `cap`: a
/// result with none keeps the base address, as gc's slicing does, so it
/// never points past the backing array to the next object.
#[inline]
pub(crate) fn advance<T>(p: *mut T, lo: usize, cap: usize) -> *mut T {
    if cap == 0 {
        p
    } else {
        unsafe { p.add(lo) }
    }
}

/// Checks `[lo:hi:max]` against a length and capacity as Go does, in Go's
/// order, and panics with its message.
pub fn slice_bounds(lo: Option<isize>, hi: Option<isize>, max: Option<isize>, len: isize, cap: isize, array: bool) -> (usize, usize, usize) {
    let lo_v = lo.unwrap_or(0);
    if let Some(m) = max {
        if m < 0 || m > cap {
            gp::bounds(if array { Bounds::Slice3Alen } else { Bounds::Slice3Acap }, m, cap)
        }
        let h = hi.unwrap_or(len);
        if h < 0 || h > m {
            gp::bounds(Bounds::Slice3B, h, m)
        }
        if lo_v < 0 || lo_v > h {
            gp::bounds(Bounds::Slice3C, lo_v, h)
        }
        return (lo_v as usize, h as usize, m as usize);
    }
    let h = match hi {
        Some(h) => {
            if h < 0 || h > cap {
                gp::bounds(if array { Bounds::SliceAlen } else { Bounds::SliceAcap }, h, cap)
            }
            h
        }
        None => len,
    };
    if lo_v < 0 || lo_v > h {
        gp::bounds(Bounds::SliceB, lo_v, h)
    }
    (lo_v as usize, h as usize, cap as usize)
}

impl<T: Zero + 'static> Slice<T> {
    /// `make([]T, len)`: as long as it is large.
    pub fn make_len(len: isize) -> Slice<T> {
        Slice::make(len, len)
    }

    /// `make([]T, len, cap)`.
    pub fn make(len: isize, cap: isize) -> Slice<T> {
        // As makeslice: more than the heap can hold (maxAlloc is 1<<48 on
        // amd64) is out of range too.
        let too_big = |n: isize| (n.max(0) as u128) * (std::mem::size_of::<T>() as u128) > 1u128 << 48;
        if len < 0 || too_big(len) {
            gp::runtime_error("makeslice: len out of range")
        }
        if cap < len || too_big(cap) {
            gp::runtime_error("makeslice: cap out of range")
        }
        let p = backing::<T>(cap as usize);
        Slice { p, len: len as usize, cap: cap as usize }
    }
}

impl<T: Clone + Zero + 'static> Slice<T> {
    /// A new slice holding `v`, as a composite literal or a conversion
    /// makes.
    pub fn from_vec(v: Vec<T>) -> Slice<T> {
        if T::NO_POINTERS && !v.is_empty() {
            // The vector's memory is scanned: the values move to memory
            // that is not.
            return Slice::copy_of(&v);
        }
        let len = v.len();
        let p = v.into_boxed_slice();
        let p = Box::leak(p).as_mut_ptr();
        Slice { p, len, cap: len }
    }

    /// A new slice holding a copy of `vs`, as `[]byte(s)` makes.
    pub fn copy_of(vs: &[T]) -> Slice<T> {
        let p = backing::<T>(vs.len());
        for (k, v) in vs.iter().enumerate() {
            // SAFETY: the backing array has room for vs.len() values, which
            // are zero values: writing over them drops nothing.
            unsafe { *p.add(k) = v.clone() };
        }
        Slice { p, len: vs.len(), cap: vs.len() }
    }

    /// `append(s, more...)`, growing as Go grows a slice of elements of
    /// `size` bytes, which have no pointers when `noscan`.
    pub fn append_vals(&self, more: &[T], size: usize, noscan: bool) -> Slice<T> {
        // SAFETY: more's elements are readable for its length.
        unsafe { self.append_from(more.as_ptr(), more.len(), size, noscan) }
    }

    /// `append(s, t...)`. `t` may share `s`'s backing array.
    pub fn append_more(&self, t: &Slice<T>, size: usize, noscan: bool) -> Slice<T> {
        // SAFETY: a slice's elements are readable for its length.
        unsafe { self.append_from(t.p, t.len, size, noscan) }
    }

    /// Appends the `n` elements at `src`, which may be in `s`'s backing
    /// array: a copy as if through a buffer, as Go's memmove makes it.
    ///
    /// # Safety
    ///
    /// `src` holds `n` elements to read.
    unsafe fn append_from(&self, src: *const T, n: usize, size: usize, noscan: bool) -> Slice<T> {
        if n == 0 {
            return *self;
        }
        let new_len = self.grown_len(n);
        if std::mem::size_of::<T>() == 0 {
            // Elements of size zero have no memory to copy.
            return Slice { p: backing::<T>(0), len: new_len, cap: new_len.max(self.cap) };
        }
        if new_len <= self.cap {
            let dst = self.p.add(self.len);
            let bytes = n * std::mem::size_of::<T>();
            if (src as usize) < dst as usize + bytes && (dst as usize) < src as usize + bytes {
                // The elements are where they go: take them out first.
                let more: Vec<T> = (0..n).map(|k| read_any(src.add(k))).collect();
                return self.append_from(more.as_ptr(), n, size, noscan);
            }
            for k in 0..n {
                write_any(dst.add(k), read_any(src.add(k)));
            }
            return Slice { p: self.p, len: new_len, cap: self.cap };
        }
        // A new backing array: the elements are read where they are.
        let newcap = grow_cap(new_len, self.cap, size, noscan).max(new_len);
        let p = backing::<T>(newcap);
        for k in 0..self.len {
            *p.add(k) = read_any(self.p.add(k));
        }
        for k in 0..n {
            *p.add(self.len + k) = read_any(src.add(k));
        }
        Slice { p, len: new_len, cap: newcap }
    }

    /// The length after appending `n` elements: past the largest length a
    /// slice can have, growslice's panic.
    fn grown_len(&self, n: usize) -> usize {
        match self.len.checked_add(n) {
            Some(l) if l <= isize::MAX as usize => l,
            _ => gp::runtime_error("growslice: len out of range"),
        }
    }

    /// The elements, copied out.
    pub fn to_vec(&self) -> Vec<T> {
        self.as_slice().to_vec()
    }
}

/// `copy(dst, src)`: the elements may overlap.
pub fn copy<T: Clone>(dst: &Slice<T>, src: &Slice<T>) -> isize {
    let n = dst.len.min(src.len);
    if n == 0 {
        return 0;
    }
    let tmp: Vec<T> = (0..n).map(|k| unsafe { read_any(src.p.add(k)) }).collect();
    for (k, v) in tmp.into_iter().enumerate() {
        unsafe { write_any(dst.p.add(k), v) }
    }
    n as isize
}

/// `copy(dst, s)` of a string into a []byte.
pub fn copy_string(dst: &Slice<u8>, src: &crate::string::GoString) -> isize {
    let b = src.as_bytes();
    let n = dst.len.min(b.len());
    for k in 0..n {
        unsafe { *dst.p.add(k) = b[k] }
    }
    n as isize
}

impl<T, const N: usize> Ptr<[T; N]> {
    /// `a[lo:hi:max]` of a pointer to an array, sharing it.
    pub fn slice(&self, lo: Option<isize>, hi: Option<isize>, max: Option<isize>) -> Slice<T> {
        if self.is_nil() {
            if lo.unwrap_or(0) == 0 && hi.unwrap_or(0) == 0 && max.unwrap_or(0) == 0 && N == 0 {
                return Slice::zero();
            }
            gp::nil_deref()
        }
        let (lo, hi, max) = slice_bounds(lo, hi, max, N as isize, N as isize, true);
        let base = self.raw() as *mut T;
        Slice { p: advance(base, lo, max - lo), len: hi - lo, cap: max - lo }
    }
}

impl<T: Clone + 'static> Slice<T> {
    /// `(*[N]T)(s)`.
    pub fn to_array_ptr<const N: usize>(&self) -> Ptr<[T; N]> {
        if self.len < N {
            gp::bounds(Bounds::Convert, self.len as isize, N as isize)
        }
        if self.p.is_null() {
            return Ptr::zero();
        }
        Ptr::from_raw(self.p as *mut [T; N])
    }

    /// `[N]T(s)`.
    pub fn to_array<const N: usize>(&self) -> [T; N] {
        if self.len < N {
            gp::bounds(Bounds::Convert, self.len as isize, N as isize)
        }
        std::array::from_fn(|i| unsafe { read_any(self.p.add(i)) })
    }
}

/// An index into a slice, an array or a pointer to an array, as generic
/// code over a union of them writes it: `x[At(i)]`, bounds-checked.
#[derive(Clone, Copy)]
pub struct At(pub isize);

/// A slice, an array or a pointer to an array of `Elem`s, as generic code
/// over a union of them indexes it and takes its length. Writing through
/// a slice or a pointer writes the elements it shares; writing an array
/// writes the variable's own copy, as in Go.
pub trait GoSeq: std::ops::IndexMut<At, Output = <Self as GoSeq>::Elem> {
    type Elem;
    fn len(&self) -> isize;
}

impl<T> std::ops::Index<At> for Slice<T> {
    type Output = T;
    fn index(&self, i: At) -> &T {
        let i = self.check(i.0);
        // SAFETY: in bounds; the elements live as long as the collector
        // finds the slice.
        unsafe { &*self.p.add(i) }
    }
}

impl<T> std::ops::IndexMut<At> for Slice<T> {
    fn index_mut(&mut self, i: At) -> &mut T {
        let i = self.check(i.0);
        // SAFETY: as for index. Go lets every holder of the slice write
        // its elements.
        unsafe { &mut *self.p.add(i) }
    }
}

impl<T> GoSeq for Slice<T> {
    type Elem = T;
    fn len(&self) -> isize {
        Slice::len(self)
    }
}

impl<T, const N: usize> std::ops::Index<At> for [T; N] {
    type Output = T;
    fn index(&self, i: At) -> &T {
        &self[crate::go::go_index(i.0, N)]
    }
}

impl<T, const N: usize> std::ops::IndexMut<At> for [T; N] {
    fn index_mut(&mut self, i: At) -> &mut T {
        &mut self[crate::go::go_index(i.0, N)]
    }
}

impl<T, const N: usize> GoSeq for [T; N] {
    type Elem = T;
    fn len(&self) -> isize {
        N as isize
    }
}

/// The array a pointer points to; a nil pointer panics as Go's does.
fn array_of<T, const N: usize>(p: &Ptr<[T; N]>) -> *mut [T; N] {
    if p.is_nil() {
        crate::panic::nil_deref()
    }
    p.raw()
}

impl<T, const N: usize> std::ops::Index<At> for Ptr<[T; N]> {
    type Output = T;
    fn index(&self, i: At) -> &T {
        // SAFETY: a pointer that is not nil is to a live array.
        unsafe { &(*array_of(self))[crate::go::go_index(i.0, N)] }
    }
}

impl<T, const N: usize> std::ops::IndexMut<At> for Ptr<[T; N]> {
    fn index_mut(&mut self, i: At) -> &mut T {
        // SAFETY: as for index.
        unsafe { &mut (*array_of(self))[crate::go::go_index(i.0, N)] }
    }
}

impl<T, const N: usize> GoSeq for Ptr<[T; N]> {
    type Elem = T;
    fn len(&self) -> isize {
        N as isize
    }
}
