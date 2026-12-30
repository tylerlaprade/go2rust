//! Go's memory: heap objects on the collector's heap (gc.rs), and
//! pointers that may point into the middle of one.
//!
//! A pointer is an address and nothing more, copied as Go copies it. The
//! collector keeps an object alive while any pointer into it exists, and
//! frees it after, cycles included; nothing in Rust frees a Go object.
//! Reads copy the value out and writes replace it; no reference to the
//! value outlives the access, so a Go program without data races never
//! makes two overlapping Rust references.

use std::any::Any;
use std::cell::UnsafeCell;
use std::ptr::NonNull;

use crate::panic::{nil_deref, nil_deref_to_write};

/// Whether `p` is aligned for `T`. Go reads and writes a value at any
/// address on amd64, where unsafe.Pointer can put a word over bytes at an
/// odd offset, as crypto's XOR loops do; Rust reads and writes one that is
/// not aligned only by copying it (read_any, write_any).
#[inline(always)]
pub(crate) fn aligned<T>(p: *const T) -> bool {
    (p as usize) & (std::mem::align_of::<T>() - 1) == 0
}

#[repr(C, packed)]
struct AtAnyAddress<T>(T);

/// `*p`, at any address (aligned).
///
/// # Safety
/// `p` points to a live `T`.
#[inline(always)]
pub(crate) unsafe fn read_any<T: Copy>(p: *const T) -> T {
    (*p.cast::<AtAnyAddress<T>>()).0
}

/// The unaligned paths are functions of their own, so that the aligned
/// ones' frames hold no copy of a value, which for a large array would
/// fill a goroutine's stack in a build without optimizations.
#[cold]
#[inline(never)]
unsafe fn with_unaligned<T, R>(p: *mut T, f: impl FnOnce(&T) -> R) -> R {
    let v = std::mem::ManuallyDrop::new(std::ptr::read_unaligned(p));
    f(&v)
}

/// Changes the value in a copy, which then takes its place (the value
/// moved into the copy, so nothing is dropped twice).
#[cold]
#[inline(never)]
unsafe fn with_mut_unaligned<T, R>(p: *mut T, f: impl FnOnce(&mut T) -> R) -> R {
    let mut v = std::mem::ManuallyDrop::new(std::ptr::read_unaligned(p));
    let r = f(&mut v);
    std::ptr::write_unaligned(p, std::mem::ManuallyDrop::into_inner(v));
    r
}

/// `*p = v`, at any address (aligned). Where `p` is not aligned the old
/// value is overwritten without being dropped, as no Go value needs.
///
/// # Safety
/// `p` points to a live `T`.
#[inline(always)]
pub(crate) unsafe fn write_any<T: Copy>(p: *mut T, v: T) {
    (*p.cast::<AtAnyAddress<T>>()).0 = v
}

/// A heap object: one value that pointers can point into.
#[repr(transparent)]
pub struct GoBox<T>(pub UnsafeCell<T>);

// Go's memory is shared between goroutines. Synchronizing access is the
// program's job, as it is in Go.
unsafe impl<T> Sync for GoBox<T> {}
unsafe impl<T> Send for GoBox<T> {}

/// Allocates `v` on the collector's heap and returns its address.
pub fn alloc<T: 'static>(v: T) -> *mut T {
    Box::into_raw(Box::new(v))
}

/// An object on the collector's heap that the runtime holds: a map's
/// table, a channel, a function value's closure, an interface's boxed
/// value. A `Gc` is an address, copied freely, and never frees what it
/// points to.
#[repr(transparent)]
pub struct Gc<T: ?Sized>(NonNull<T>);

impl<T: ?Sized> Clone for Gc<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: ?Sized> Copy for Gc<T> {}
unsafe impl<T: ?Sized> Send for Gc<T> {}
unsafe impl<T: ?Sized> Sync for Gc<T> {}

impl<T> Gc<T> {
    #[inline]
    pub fn new(v: T) -> Gc<T> {
        Gc(NonNull::from(Box::leak(Box::new(v))))
    }
}

impl<T: ?Sized> Gc<T> {
    /// The object a Box holds, which the collector frees from now on.
    #[inline]
    pub fn from_box(b: Box<T>) -> Gc<T> {
        Gc(NonNull::from(Box::leak(b)))
    }

    /// The object at an address another Gc of it gave.
    ///
    /// # Safety
    ///
    /// `p` is not null and is a Gc's address.
    #[inline]
    pub unsafe fn from_raw(p: *mut T) -> Gc<T> {
        Gc(NonNull::new_unchecked(p))
    }

    #[inline]
    pub fn as_ptr(this: &Gc<T>) -> *const T {
        this.0.as_ptr()
    }

    /// Whether two handles are the same object.
    #[inline]
    pub fn ptr_eq(a: &Gc<T>, b: &Gc<T>) -> bool {
        std::ptr::addr_eq(a.0.as_ptr(), b.0.as_ptr())
    }
}

impl<T: ?Sized> std::ops::Deref for Gc<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        // SAFETY: the collector keeps the object while this handle exists.
        unsafe { self.0.as_ref() }
    }
}

/// A Go value boxed for an interface.
pub fn boxed<T: Any + Send + Sync>(v: T) -> Gc<dyn Any + Send + Sync> {
    Gc::from_box(Box::new(v))
}

/// Every Go type's zero value.
pub trait Zero: Sized {
    fn zero() -> Self;
    unsafe fn zero_at(p: *mut Self) where Self: Sized {
        unsafe { p.write(Self::zero()) }
    }
    fn boxed_zero() -> Box<Self> where Self: Sized {
        let mut b = Box::<Self>::new_uninit();
        unsafe {
            Self::zero_at(b.as_mut_ptr());
            b.assume_init()
        }
    }

    /// Whether the zero value is all zero bytes, so that a new variable
    /// of it can be made zeroed on the heap (Ptr::new_zero).
    const ZEROED: bool = false;
    /// Whether the value holds no pointers, as a number or an array or
    /// struct of numbers: memory that holds only such values is
    /// allocated for the collector not to scan, as gc's noscan objects
    /// are. Bytes that happen to look like an address then keep nothing
    /// alive. Such a value's zero is all zero bytes.
    const NO_POINTERS: bool = false;
    const COPIED_AS_A_BLOCK: bool = false;
    const ONLY_POINTERS: bool = !Self::NO_POINTERS && size_of::<Self>() == size_of::<usize>();
}

impl<T: Zero> Zero for Box<T> {
    fn zero() -> Self {
        if T::NO_POINTERS && std::mem::size_of::<T>() > 0 {
            return unsafe { Box::from_raw(crate::gc::alloc_known_unaliased::<T>()) };
        }
        if !T::ZEROED {
            return T::boxed_zero();
        }
        unsafe { Box::new_zeroed().assume_init() }
    }
}

/// Whether a struct's field holds no pointers, by the field's type: the
/// structs Go declares say whether they hold pointers with one call for
/// each field (go_struct!).
pub const fn no_pointers_in<S, F: Zero>(_field: for<'a> fn(&'a S) -> &'a F) -> bool {
    F::NO_POINTERS
}

pub const fn more_fields_than_registers(fields: &[&str]) -> bool {
    fields.len() > 4
}

pub const fn copies_a_block_in<S, F: Zero>(_field: for<'a> fn(&'a S) -> &'a F) -> bool {
    F::COPIED_AS_A_BLOCK
}

pub const fn only_pointers_in<S, F: Zero>(_field: for<'a> fn(&'a S) -> &'a F) -> bool {
    F::ONLY_POINTERS || size_of::<F>() == 0
}

/// The marker a generic struct holds for type parameters no field uses.
impl<T: ?Sized> Zero for std::marker::PhantomData<T> {
    fn zero() -> Self {
        std::marker::PhantomData
    }
    const NO_POINTERS: bool = true;
}

pub const LARGEST_FRAME: u64 = 1 << 40;

#[macro_export]
macro_rules! must_fit_a_frame {
    ($t:ty) => {
        if const { std::mem::size_of::<$t>() as u64 > $crate::mem::LARGEST_FRAME } {
            $crate::mem::no_frame_holds_it()
        }
    };
}

#[cold]
pub fn no_frame_holds_it() -> ! {
    crate::native::fatal(&crate::GoString::lit("go2rust: a value of more than a terabyte"))
}

/// struct{}. A type of its own, as () is what a function without results
/// returns.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Empty {}

macro_rules! zero_default {
    ($($t:ty),*) => { $(impl Zero for $t { #[inline] fn zero() -> Self { Default::default() } const ZEROED: bool = true; const NO_POINTERS: bool = true; })* };
}
zero_default!(bool, i8, i16, i32, i64, u8, u16, u32, u64, f32, f64, usize, isize, Empty);

impl<T: Zero, const N: usize> Zero for [T; N] {
    fn zero() -> Self {
        crate::must_fit_a_frame!(Self);
        if T::ZEROED || T::NO_POINTERS {
            return unsafe { std::mem::zeroed() };
        }
        std::array::from_fn(|_| T::zero())
    }
    unsafe fn zero_at(p: *mut Self) {
        if T::ZEROED || T::NO_POINTERS {
            return unsafe { p.write_bytes(0, 1) };
        }
        for i in 0..N {
            unsafe { T::zero_at(p.cast::<T>().add(i)) }
        }
    }
    const ZEROED: bool = T::ZEROED;
    const NO_POINTERS: bool = T::NO_POINTERS;
    const COPIED_AS_A_BLOCK: bool = N > 1 || N == 1 && T::COPIED_AS_A_BLOCK;
    const ONLY_POINTERS: bool = N > 0 && T::ONLY_POINTERS;
}

macro_rules! zero_tuple {
    ($($n:ident),*) => { impl<$($n: Zero),*> Zero for ($($n,)*) { fn zero() -> Self { ($($n::zero(),)*) } } };
}
zero_tuple!(A);
zero_tuple!(A, B);
zero_tuple!(A, B, C);
zero_tuple!(A, B, C, D);
zero_tuple!(A, B, C, D, E);
zero_tuple!(A, B, C, D, E, F);
zero_tuple!(A, B, C, D, E, F, G);
zero_tuple!(A, B, C, D, E, F, G, H);

/// A package variable: a `Ptr<T>`, made on first use.
pub struct Global<T> {
    variable: std::sync::OnceLock<Ptr<T>>,
    first: First<T>,
}

enum First<T> {
    Zero,
    Value(fn() -> T),
    Linked(fn() -> Ptr<T>),
}

impl<T> Global<T> {
    /// One that starts as T's zero value.
    pub const fn new() -> Self {
        Global { variable: std::sync::OnceLock::new(), first: First::Zero }
    }

    /// One that has a value before its package is initialized.
    pub const fn with(first: fn() -> T) -> Self {
        Global { variable: std::sync::OnceLock::new(), first: First::Value(first) }
    }

    /// One that go:linkname gives the address of another package's.
    pub const fn linked(first: fn() -> Ptr<T>) -> Self {
        Global { variable: std::sync::OnceLock::new(), first: First::Linked(first) }
    }
}

impl<T: Zero + Send + Sync + 'static> std::ops::Deref for Global<T> {
    type Target = Ptr<T>;

    #[inline]
    fn deref(&self) -> &Ptr<T> {
        self.variable.get_or_init(|| match self.first {
            First::Zero => Ptr::new_zero(),
            First::Value(first) => Ptr::new(first()),
            First::Linked(first) => first(),
        })
    }
}

/// A Go pointer, `*T`: an address. The zero value is nil. Laid out like
/// UPtr, so the two convert in place.
#[repr(transparent)]
pub struct Ptr<T> {
    p: *mut T,
}

unsafe impl<T> Send for Ptr<T> {}
unsafe impl<T> Sync for Ptr<T> {}

impl<T> Clone for Ptr<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Ptr<T> {}

impl<T> Zero for Ptr<T> {
    #[inline]
    fn zero() -> Self {
        Ptr { p: std::ptr::null_mut() }
    }
    const ZEROED: bool = true;
}

impl<T> Default for Ptr<T> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<T> PartialEq for Ptr<T> {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.p == o.p
    }
}

impl<T> std::hash::Hash for Ptr<T> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (self.p as usize).hash(h)
    }
}

impl<T: 'static> Ptr<T> {
    /// `new(T)` with the value `v`, or the address of a variable that
    /// lives on the heap.
    pub fn new(v: T) -> Self {
        Ptr { p: alloc(v) }
    }
}

impl<T: Zero + Send + Sync + 'static> Ptr<T> {
    /// A new variable of T's zero value. A type whose zero is all zero
    /// bytes (an array of numbers) is made zeroed on the heap, as Go
    /// makes a large variable, not on the stack first: a [256 << 20]byte
    /// would overflow it.
    pub fn new_zero() -> Self {
        if T::NO_POINTERS && std::mem::size_of::<T>() > 0 {
            // Zero bytes are the zero value of a type without pointers.
            return Ptr { p: crate::gc::alloc_no_pointers::<T>(1) };
        }
        Ptr { p: Box::into_raw(Zero::zero()) }
    }
}

impl<T> Ptr<T> {
    /// A pointer to the address `p`.
    #[inline]
    pub fn from_raw(p: *mut T) -> Self {
        Ptr { p }
    }

    #[inline]
    pub fn nil() -> Self {
        Self::zero()
    }

    #[inline]
    pub fn is_nil(&self) -> bool {
        self.p.is_null()
    }

    #[inline]
    pub fn raw(&self) -> *mut T {
        self.p
    }

    #[inline]
    pub(crate) fn check(&self) -> *mut T {
        if self.p.is_null() {
            nil_deref()
        }
        self.p
    }

    /// `*p`.
    #[inline]
    pub fn load(&self) -> T
    where
        T: Copy,
    {
        let p = self.check();
        unsafe { read_any(p) }
    }

    /// `_ = *p`: nothing uses the value, but reading it can fault.
    #[inline]
    pub fn probe(&self) {
        let p = self.check();
        if size_of::<T>() != 0 {
            unsafe { p.cast::<u8>().read_volatile() };
        }
    }

    /// The receiver a value method's wrapper takes from the pointer it is
    /// called through: `*p`, or Go's panicwrap for a nil `p`, naming the
    /// method `pkg.T.M`.
    #[inline]
    pub fn load_receiver(&self, method: &str, typ: &str) -> T
    where
        T: Copy,
    {
        if self.p.is_null() {
            crate::panic::value_method_nil(method, typ)
        }
        unsafe { read_any(self.p) }
    }

    /// `*p = v`.
    #[inline]
    pub fn store(&self, v: T)
    where
        T: Copy,
    {
        if self.p.is_null() {
            nil_deref_to_write()
        }
        unsafe { write_any(self.p, v) }
    }

    /// `&p.f`, given how to find the field in the value: a nil `p` panics,
    /// as Go's field selection does.
    #[inline]
    pub fn field<U>(&self, f: impl FnOnce(*mut T) -> *mut U) -> Ptr<U> {
        let p = self.check();
        Ptr { p: f(p) }
    }

    pub fn project<U>(&self, f: impl FnOnce(&mut T) -> &mut U) -> Ptr<U> {
        self.field(|p| unsafe { f(&mut *p) as *mut U })
    }

    /// Reinterprets the pointer, for unsafe.Pointer conversions and for
    /// views of the same memory as another Rust type of the same layout:
    /// Go's conversion between pointers whose base types have one
    /// underlying type.
    #[inline]
    pub fn cast<U>(&self) -> Ptr<U> {
        Ptr { p: self.p as *mut U }
    }

    /// Runs `f` with the value, without cloning it. `f` must not reach the
    /// same memory again.
    #[inline]
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        let p = self.check();
        if aligned(p) {
            return unsafe { f(&*p) };
        }
        // A value at an address not aligned for it: through a copy.
        crate::must_fit_a_frame!(T);
        unsafe { with_unaligned(p, f) }
    }

    /// Runs `f` with the value mutably. `f` must not reach the same memory
    /// again.
    #[inline]
    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let p = self.check();
        if aligned(p) {
            return unsafe { f(&mut *p) };
        }
        // A value at an address not aligned for it: changed in a copy.
        crate::must_fit_a_frame!(T);
        unsafe { with_mut_unaligned(p, f) }
    }
}

impl<T, const N: usize> Ptr<[T; N]> {
    /// `&a[i]` of a pointer to an array.
    pub fn elem(&self, i: impl crate::slice::Index) -> Ptr<T> {
        let p = self.check();
        if i.at() < 0 || i.at() as usize >= N {
            crate::panic::index_out_of_range(i, N as isize)
        }
        Ptr { p: unsafe { (p as *mut T).add(i.at() as usize) } }
    }
}

/// unsafe.Pointer: an address with no type.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct UPtr {
    pub p: *mut u8,
}

unsafe impl Send for UPtr {}
unsafe impl Sync for UPtr {}

impl Zero for UPtr {
    fn zero() -> Self {
        UPtr { p: std::ptr::null_mut() }
    }
    const ZEROED: bool = true;
}

impl PartialEq for UPtr {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.p == o.p
    }
}

impl std::hash::Hash for UPtr {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (self.p as usize).hash(h)
    }
}

impl UPtr {
    pub fn from_ptr<T>(p: &Ptr<T>) -> UPtr {
        UPtr { p: p.raw() as *mut u8 }
    }
    /// The pointer as a *T.
    pub fn to_ptr<T: 'static>(&self) -> Ptr<T> {
        Ptr::from_raw(self.p as *mut T)
    }
    pub fn from_addr(a: usize) -> UPtr {
        UPtr { p: a as *mut u8 }
    }
    pub fn addr(&self) -> usize {
        self.p as usize
    }
}
