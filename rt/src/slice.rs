//! Go slices: a window onto a backing array that other slices and
//! pointers may share.

use crate::go::{go_convert, GoNum};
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
    backing_zeroed_from(cap, 0)
}

fn backing_zeroed_from<T: Zero + 'static>(cap: usize, first_zero: usize) -> *mut T {
    if std::mem::size_of::<T>() == 0 {
        // Elements of size zero take no memory, however many: any
        // address that is not nil holds them, as gc's zerobase does.
        return std::ptr::NonNull::dangling().as_ptr();
    }
    if T::NO_POINTERS && cap > 0 {
        // Zero bytes are the zero value of a type without pointers.
        return crate::gc::alloc_no_pointers_zeroed_from::<T>(cap, first_zero);
    }
    if T::ZEROED && cap > 0 {
        return Box::into_raw(Box::<[T]>::new_zeroed_slice(cap)) as *mut T;
    }
    let mut v: Vec<T> = Vec::with_capacity(cap);
    for i in 0..cap {
        unsafe {
            T::zero_at(v.as_mut_ptr().add(i));
            v.set_len(i + 1);
        }
    }
    // A zero-capacity slice that is not nil still has an address, which
    // an empty Vec gives.
    v.leak().as_mut_ptr()
}

/// Go's sizes of the small allocation classes.
pub(crate) const CLASS_TO_SIZE: [usize; 68] = [
    0, 8, 16, 24, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 288, 320, 352, 384, 416,
    448, 480, 512, 576, 640, 704, 768, 896, 1024, 1152, 1280, 1408, 1536, 1792, 2048, 2304, 2688, 3072, 3200, 3456,
    4096, 4864, 5376, 6144, 6528, 6784, 6912, 8192, 9472, 9728, 10240, 10880, 12288, 13568, 14336, 16384, 18432,
    19072, 20480, 21760, 24576, 27264, 28672, 32768,
];

static CLASS_BY_8: [u8; 129] = classes_of_steps(0, 8);
static CLASS_BY_128: [u8; 249] = classes_of_steps(1024, 128);

const fn classes_of_steps<const N: usize>(from: usize, step: usize) -> [u8; N] {
    let mut classes = [0; N];
    let mut class = 0;
    let mut i = 0;
    while i < N {
        while CLASS_TO_SIZE[class] < from + i * step {
            class += 1;
        }
        classes[i] = class as u8;
        i += 1;
    }
    classes
}

/// runtime.roundupsize: the size Go's allocator gives a request of `size`
/// bytes, which is what decides the capacity `append` grows a slice to.
fn roundupsize(size: usize, noscan: bool) -> usize {
    let mut req = size;
    if req <= 32768 - 8 {
        if !noscan && req > 512 {
            req += 8;
        }
        let class = if req <= 1024 { CLASS_BY_8[req.div_ceil(8)] } else { CLASS_BY_128[(req - 1024).div_ceil(128)] };
        return CLASS_TO_SIZE[class as usize] - (req - size);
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
    if size == 0 {
        return new_len;
    }
    let newcap = nextslicecap(new_len, old_cap);
    let mem = roundupsize(newcap.saturating_mul(size), noscan);
    mem / size
}

#[test]
fn every_step_has_the_least_class_that_holds_it() {
    let by_8 = CLASS_BY_8.iter().enumerate().map(|(i, &class)| (i * 8, class as usize));
    let by_128 = CLASS_BY_128.iter().enumerate().map(|(i, &class)| (1024 + i * 128, class as usize));
    for (size, class) in by_8.chain(by_128) {
        assert!(CLASS_TO_SIZE[class] >= size && (class == 0 || CLASS_TO_SIZE[class - 1] < size), "{size} bytes in class {class}");
    }
}

#[test]
fn sizes_beside_a_step_round_up_to_go_s_sizes() {
    for (size, without_pointers, with_pointers) in [
        (0, 0, 0),
        (1, 8, 8),
        (8, 8, 8),
        (9, 16, 16),
        (512, 512, 512),
        (513, 576, 568),
        (568, 576, 568),
        (569, 576, 632),
        (1016, 1024, 1016),
        (1017, 1024, 1144),
        (1024, 1024, 1144),
        (1025, 1152, 1144),
        (1152, 1152, 1272),
        (1153, 1280, 1272),
        (28672, 28672, 32760),
        (28673, 32768, 32760),
        (32760, 32768, 32760),
        (32761, 32768, 32768),
        (32769, 40960, 40960),
    ] {
        assert_eq!((roundupsize(size, true), roundupsize(size, false)), (without_pointers, with_pointers), "{size} bytes");
    }
}

impl<T> PartialEq for Slice<T> {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.is_nil() && o.is_nil()
    }
}

impl<T> Slice<T> {
    #[inline]
    pub fn cast<U>(&self) -> Slice<U> {
        Slice { p: self.p as *mut U, len: self.len, cap: self.cap }
    }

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
    fn check(&self, i: impl Index) -> usize {
        if i.at() < 0 || i.at() as u64 >= self.len as u64 {
            gp::bounds(Bounds::Index, i, self.len as isize)
        }
        i.at() as usize
    }

    /// `&s[i]`.
    #[inline]
    pub fn index_addr(&self, i: impl Index) -> Ptr<T> {
        let i = self.check(i);
        Ptr::from_raw(unsafe { self.p.add(i) })
    }

    /// `s[i]`.
    #[inline]
    pub fn get(&self, i: impl Index) -> T
    where
        T: Copy,
    {
        let i = self.check(i);
        unsafe { read_any(self.p.add(i)) }
    }

    /// `s[i] = v`.
    #[inline]
    pub fn set(&self, i: impl Index, v: T)
    where
        T: Copy,
    {
        let i = self.check(i);
        unsafe { write_any(self.p.add(i), v) }
    }

    /// `s[lo:hi]`.
    #[inline]
    pub fn part(&self, ends: impl Ends) -> Slice<T> {
        let (lo, hi) = ends.ends();
        self.slice(lo, hi, None)
    }

    /// `s[lo:hi:max]`.
    pub fn slice(&self, lo: impl Bound, hi: impl Bound, max: impl Bound) -> Slice<T> {
        let (lo, hi, max) = slice_bounds(lo.at(), hi.at(), max.at(), unsigned(lo, hi, max), self.len as isize, self.cap as isize, false);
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

/// An index: an int, or a value of any other integer type as go_index_of
/// gives it.
pub trait Index: Copy {
    const SIGNED: bool;
    /// The index as an int: negative for one past the largest int.
    fn at(self) -> isize;
}

impl Index for isize {
    const SIGNED: bool = true;
    #[inline]
    fn at(self) -> isize {
        self
    }
}

/// Whether an index of type T is an int once widened, as gc widens every
/// type narrower than an int.
const fn widens_to_int<T: GoNum>() -> bool {
    T::IS_SIGNED || std::mem::size_of::<T>() < std::mem::size_of::<isize>()
}

/// An index or bound that may be past the largest int, which a failed
/// check reports as the unsigned number it is.
#[derive(Clone, Copy)]
pub struct IndexOf<T>(T);

#[inline]
pub fn index_of<T: GoNum>(i: T) -> IndexOf<T> {
    IndexOf(i)
}

impl<T: GoNum> Index for IndexOf<T> {
    const SIGNED: bool = widens_to_int::<T>();
    #[inline]
    fn at(self) -> isize {
        go_convert(self.0)
    }
}

/// A bound of a slice expression: Some int, None when it is left out, or
/// a value of another integer type.
pub trait Bound: Copy {
    const SIGNED: bool;
    fn at(self) -> Option<isize>;
}

impl Bound for Option<isize> {
    const SIGNED: bool = true;
    #[inline]
    fn at(self) -> Option<isize> {
        self
    }
}

impl<T: GoNum> Bound for IndexOf<T> {
    const SIGNED: bool = widens_to_int::<T>();
    #[inline]
    fn at(self) -> Option<isize> {
        Some(Index::at(self))
    }
}

/// The bounds of a slice expression whose bounds are ints, as a Rust range.
pub trait Ends {
    fn ends(self) -> (Option<isize>, Option<isize>);
}

impl Ends for std::ops::Range<isize> {
    #[inline]
    fn ends(self) -> (Option<isize>, Option<isize>) {
        (Some(self.start), Some(self.end))
    }
}

impl Ends for std::ops::RangeFrom<isize> {
    #[inline]
    fn ends(self) -> (Option<isize>, Option<isize>) {
        (Some(self.start), None)
    }
}

impl Ends for std::ops::RangeTo<isize> {
    #[inline]
    fn ends(self) -> (Option<isize>, Option<isize>) {
        (None, Some(self.end))
    }
}

impl Ends for std::ops::RangeFull {
    #[inline]
    fn ends(self) -> (Option<isize>, Option<isize>) {
        (None, None)
    }
}

/// Which of a slice expression's bounds are unsigned: 1 for the low one,
/// 2 for the high one, 4 for the capacity.
#[inline]
pub(crate) fn unsigned<L: Bound, H: Bound, M: Bound>(_: L, _: H, _: M) -> u8 {
    const { !L::SIGNED as u8 | (!H::SIGNED as u8) << 1 | (!M::SIGNED as u8) << 2 }
}

/// Checks `[lo:hi:max]` against a length and capacity as Go does.
#[inline]
pub fn slice_bounds(lo: Option<isize>, hi: Option<isize>, max: Option<isize>, unsigned: u8, len: isize, cap: isize, array: bool) -> (usize, usize, usize) {
    let l = lo.unwrap_or(0) as usize;
    let h = hi.unwrap_or(len) as usize;
    let m = max.unwrap_or(cap) as usize;
    if m > cap as usize || h > m || l > h {
        slice_out_of_range(lo, hi, max, unsigned, len, cap, array)
    }
    (l, h, m)
}

/// Panics with Go's message for the first bound that fails, in Go's order.
#[cold]
#[inline(never)]
fn slice_out_of_range(lo: Option<isize>, hi: Option<isize>, max: Option<isize>, unsigned: u8, len: isize, cap: isize, array: bool) -> ! {
    let lo_v = lo.unwrap_or(0);
    let h = hi.unwrap_or(len);
    if let Some(m) = max {
        if m < 0 || m > cap {
            gp::bounds_of(if array { Bounds::Slice3Alen } else { Bounds::Slice3Acap }, m, unsigned & 4 == 0, cap)
        }
        if h < 0 || h > m {
            gp::bounds_of(Bounds::Slice3B, h, unsigned & 2 == 0, m)
        }
        gp::bounds_of(Bounds::Slice3C, lo_v, unsigned & 1 == 0, h)
    }
    if h < 0 || h > cap {
        gp::bounds_of(if array { Bounds::SliceAlen } else { Bounds::SliceAcap }, h, unsigned & 2 == 0, cap)
    }
    gp::bounds_of(Bounds::SliceB, lo_v, unsigned & 1 == 0, h)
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

impl<T: Copy + Zero + 'static> Slice<T> {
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

    pub fn to_vec(&self) -> Vec<T> {
        self.as_slice().to_vec()
    }
}

impl<T: crate::go::GoValue> Slice<T> {
    #[inline]
    pub fn append(&self, more: &[T]) -> Slice<T> {
        unsafe { self.append_from(more.as_ptr(), more.len()) }
    }

    #[inline]
    pub fn append_slice(&self, more: &Slice<T>) -> Slice<T> {
        unsafe { self.append_from(more.p, more.len) }
    }

    #[inline]
    unsafe fn append_from(&self, src: *const T, n: usize) -> Slice<T> {
        if n == 0 {
            return *self;
        }
        if std::mem::size_of::<T>() == 0 {
            let len = self.grown_len(n);
            return Slice { p: backing::<T>(0), len, cap: len.max(self.cap) };
        }
        let len = self.len + n;
        let (p, cap) = if len <= self.cap {
            (self.p, self.cap)
        } else {
            let (p, cap) = Self::larger_backing(self.grown_len(n), self.cap);
            if self.len != 0 {
                std::ptr::copy_nonoverlapping(self.p.cast::<u8>(), p.cast::<u8>(), self.len * std::mem::size_of::<T>());
            }
            (p, cap)
        };
        std::ptr::copy(src.cast::<u8>(), p.add(self.len).cast::<u8>(), n * std::mem::size_of::<T>());
        Slice { p, len, cap }
    }

    #[cold]
    fn larger_backing(len: usize, old_cap: usize) -> (*mut T, usize) {
        let t = T::go_type();
        let cap = grow_cap(len, old_cap, t.size(), !crate::go::has_pointers(t)).max(len);
        (backing_zeroed_from::<T>(cap, len), cap)
    }

    /// The length after appending `n` elements: past the largest length a
    /// slice can have, growslice's panic.
    fn grown_len(&self, n: usize) -> usize {
        match self.len.checked_add(n) {
            Some(l) if l <= isize::MAX as usize => l,
            _ => gp::runtime_error("growslice: len out of range"),
        }
    }
}

/// `copy(dst, src)`: the elements may overlap.
pub fn copy<T: Copy>(dst: &Slice<T>, src: &Slice<T>) -> isize {
    copy_from(dst, src.p, src.len)
}

/// `copy(dst, s)` of a string into a []byte.
pub fn copy_string(dst: &Slice<u8>, src: &crate::string::GoString) -> isize {
    let b = src.as_bytes();
    copy_from(dst, b.as_ptr(), b.len())
}

#[inline]
fn copy_from<T: Copy>(dst: &Slice<T>, src: *const T, len: usize) -> isize {
    let n = dst.len.min(len);
    let bytes = n * std::mem::size_of::<T>();
    if bytes != 0 {
        unsafe { std::ptr::copy(src.cast::<u8>(), dst.p.cast::<u8>(), bytes) }
    }
    n as isize
}

impl<T, const N: usize> Ptr<[T; N]> {
    /// `a[lo:hi]` of a pointer to an array, sharing it.
    #[inline]
    pub fn part(&self, ends: impl Ends) -> Slice<T> {
        let (lo, hi) = ends.ends();
        self.slice(lo, hi, None)
    }

    /// `a[lo:hi:max]` of a pointer to an array, sharing it.
    pub fn slice(&self, lo: impl Bound, hi: impl Bound, max: impl Bound) -> Slice<T> {
        if self.is_nil() {
            if lo.at().unwrap_or(0) == 0 && hi.at().unwrap_or(0) == 0 && max.at().unwrap_or(0) == 0 && N == 0 {
                return Slice::zero();
            }
            gp::nil_deref()
        }
        let (lo, hi, max) = slice_bounds(lo.at(), hi.at(), max.at(), unsigned(lo, hi, max), N as isize, N as isize, true);
        let base = self.raw() as *mut T;
        Slice { p: advance(base, lo, max - lo), len: hi - lo, cap: max - lo }
    }
}

impl<T: Copy + 'static> Slice<T> {
    /// `(*[N]T)(s)`.
    pub fn to_array_ptr<const N: usize>(&self) -> Ptr<[T; N]> {
        if self.len < N {
            gp::bounds(Bounds::Convert, N as isize, self.len as isize)
        }
        if self.p.is_null() {
            return Ptr::zero();
        }
        Ptr::from_raw(self.p as *mut [T; N])
    }

    /// `[N]T(s)`.
    pub fn to_array<const N: usize>(&self) -> [T; N] {
        if self.len < N {
            gp::bounds(Bounds::Convert, N as isize, self.len as isize)
        }
        std::array::from_fn(|i| unsafe { read_any(self.p.add(i)) })
    }
}

pub trait GoSeq: Sized {
    type Elem;
    type Saved: Copy;
    fn len(base: Ptr<Self>) -> isize;
    fn cap(base: Ptr<Self>) -> isize {
        Self::len(base)
    }
    fn save(base: impl FnOnce() -> Ptr<Self>) -> Self::Saved;
    fn element(base: impl FnOnce() -> Ptr<Self>, saved: Self::Saved, i: impl Index) -> Ptr<Self::Elem>;
}

pub trait GoArray: GoSeq<Saved = ()> {
    const LEN: usize;

    #[inline]
    fn elem_ptr(p: Ptr<Self>, i: impl Index) -> Ptr<Self::Elem> {
        Self::element(|| p, (), i)
    }
}

impl<T> GoSeq for Slice<T> {
    type Elem = T;
    type Saved = Self;

    fn len(base: Ptr<Self>) -> isize {
        base.load().len()
    }

    fn cap(base: Ptr<Self>) -> isize {
        base.load().cap()
    }

    #[inline]
    fn save(base: impl FnOnce() -> Ptr<Self>) -> Self {
        base().load()
    }

    #[inline]
    fn element(_: impl FnOnce() -> Ptr<Self>, saved: Self, i: impl Index) -> Ptr<T> {
        saved.index_addr(i)
    }
}

impl<T, const N: usize> GoArray for [T; N] {
    const LEN: usize = N;
}

impl<T, const N: usize> GoSeq for [T; N] {
    type Elem = T;
    type Saved = ();

    fn len(base: Ptr<Self>) -> isize {
        if base.is_nil() {
            gp::nil_deref()
        }
        N as isize
    }

    #[inline]
    fn save(_: impl FnOnce() -> Ptr<Self>) {}

    #[inline]
    fn element(base: impl FnOnce() -> Ptr<Self>, _: (), i: impl Index) -> Ptr<T> {
        base().elem(i)
    }
}

impl<A: GoArray> GoSeq for Ptr<A> {
    type Elem = A::Elem;
    type Saved = Self;

    fn len(base: Ptr<Self>) -> isize {
        if base.is_nil() {
            gp::nil_deref()
        }
        A::LEN as isize
    }

    #[inline]
    fn save(base: impl FnOnce() -> Ptr<Self>) -> Self {
        base().load()
    }

    #[inline]
    fn element(_: impl FnOnce() -> Ptr<Self>, saved: Self, i: impl Index) -> Ptr<A::Elem> {
        A::elem_ptr(saved, i)
    }
}
