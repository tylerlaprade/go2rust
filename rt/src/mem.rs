//! Go's memory: heap objects that live as long as something points into
//! them, and pointers that may point into the middle of one.
//!
//! An object is an `Arc` holding an `UnsafeCell`. A pointer is the raw
//! address of a value inside an object, with a clone of the object's `Arc`
//! that keeps it alive. Reads clone the value out and writes replace it;
//! no reference to the value outlives the access, so a Go program without
//! data races never makes two overlapping Rust references.

use std::any::Any;
use std::cell::UnsafeCell;
use std::sync::Arc;

use crate::panic::nil_deref;

/// What keeps a heap object alive.
pub type Keep = Arc<dyn Any + Send + Sync>;

/// A heap object: one value that pointers can point into.
#[repr(transparent)]
pub struct GoBox<T>(pub UnsafeCell<T>);

// Go's memory is shared between goroutines. Synchronizing access is the
// program's job, as it is in Go.
unsafe impl<T> Sync for GoBox<T> {}
unsafe impl<T> Send for GoBox<T> {}

/// Allocates `v` as a heap object and returns its address and keeper.
pub fn alloc<T: 'static>(v: T) -> (*mut T, Keep) {
    let b: Arc<GoBox<T>> = Arc::new(GoBox(UnsafeCell::new(v)));
    let p = b.0.get();
    (p, b as Keep)
}

/// Every Go type's zero value.
pub trait Zero {
    fn zero() -> Self;
    /// Whether the zero value is all zero bytes, so that a new variable
    /// of it can be made zeroed on the heap (Ptr::new_zero).
    const ZEROED: bool = false;
}

/// The marker a generic struct holds for type parameters no field uses.
impl<T: ?Sized> Zero for std::marker::PhantomData<T> {
    fn zero() -> Self {
        std::marker::PhantomData
    }
}

macro_rules! zero_default {
    ($($t:ty),*) => { $(impl Zero for $t { #[inline] fn zero() -> Self { Default::default() } const ZEROED: bool = true; })* };
}
zero_default!(bool, i8, i16, i32, i64, u8, u16, u32, u64, f32, f64, (), usize, isize);

impl<T: Zero, const N: usize> Zero for [T; N] {
    fn zero() -> Self {
        std::array::from_fn(|_| T::zero())
    }
    const ZEROED: bool = T::ZEROED;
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

/// A Go pointer, `*T`: a raw address and the object it points into. The
/// zero value is nil. Laid out like UPtr, so the two convert in place.
#[repr(C)]
pub struct Ptr<T> {
    p: *mut T,
    keep: Option<Keep>,
}

unsafe impl<T> Send for Ptr<T> {}
unsafe impl<T> Sync for Ptr<T> {}

impl<T> Clone for Ptr<T> {
    #[inline]
    fn clone(&self) -> Self {
        Ptr { p: self.p, keep: self.keep.clone() }
    }
}

impl<T> Zero for Ptr<T> {
    #[inline]
    fn zero() -> Self {
        Ptr { p: std::ptr::null_mut(), keep: None }
    }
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
        let (p, keep) = alloc(v);
        Ptr { p, keep: Some(keep) }
    }
}

impl<T: Zero + Send + Sync + 'static> Ptr<T> {
    /// A new variable of T's zero value. A type whose zero is all zero
    /// bytes (an array of numbers) is made zeroed on the heap, as Go
    /// makes a large variable, not on the stack first: a [256 << 20]byte
    /// would overflow it.
    pub fn new_zero() -> Self {
        if !T::ZEROED {
            return Ptr::new(T::zero());
        }
        let b: Arc<std::mem::MaybeUninit<GoBox<T>>> = Arc::new_zeroed();
        // T::ZEROED: all zero bytes are a GoBox<T> of T's zero value.
        let b: Arc<GoBox<T>> = unsafe { b.assume_init() };
        let p = b.0.get();
        Ptr { p, keep: Some(b as Keep) }
    }
}

impl<T> Ptr<T> {
    /// A pointer to `p` inside the object `keep`.
    #[inline]
    pub fn from_raw(p: *mut T, keep: Option<Keep>) -> Self {
        Ptr { p, keep }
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
    pub fn keep(&self) -> &Option<Keep> {
        &self.keep
    }

    #[inline]
    fn check(&self) -> *mut T {
        if self.p.is_null() {
            nil_deref()
        }
        self.p
    }

    /// `*p`.
    #[inline]
    pub fn load(&self) -> T
    where
        T: Clone,
    {
        let p = self.check();
        unsafe { (*p).clone() }
    }

    /// `*p = v`.
    #[inline]
    pub fn store(&self, v: T) {
        let p = self.check();
        unsafe { *p = v }
    }

    /// `&p.f`, given how to find the field in the value: a nil `p` panics,
    /// as Go's field selection does.
    #[inline]
    pub fn field<U>(&self, f: impl FnOnce(*mut T) -> *mut U) -> Ptr<U> {
        let p = self.check();
        Ptr { p: f(p), keep: self.keep.clone() }
    }

    /// Reinterprets the pointer, for unsafe.Pointer conversions and for
    /// views of the same memory as another Rust type of the same layout:
    /// Go's conversion between pointers whose base types have one
    /// underlying type.
    #[inline]
    pub fn cast<U>(&self) -> Ptr<U> {
        Ptr { p: self.p as *mut U, keep: self.keep.clone() }
    }

    /// Runs `f` with the value, without cloning it. `f` must not reach the
    /// same memory again.
    #[inline]
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        let p = self.check();
        unsafe { f(&*p) }
    }

    /// Runs `f` with the value mutably. `f` must not reach the same memory
    /// again.
    #[inline]
    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let p = self.check();
        unsafe { f(&mut *p) }
    }
}

impl<T, const N: usize> Ptr<[T; N]> {
    /// `&a[i]` of a pointer to an array.
    pub fn elem(&self, i: isize) -> Ptr<T> {
        let p = self.check();
        if i < 0 || i as usize >= N {
            crate::panic::index_out_of_range(i, N as isize)
        }
        Ptr { p: unsafe { (p as *mut T).add(i as usize) }, keep: self.keep.clone() }
    }
}

/// unsafe.Pointer: an address with no type, which still keeps its object
/// alive while it is held.
#[derive(Clone)]
#[repr(C)]
pub struct UPtr {
    pub p: *mut u8,
    pub keep: Option<Keep>,
}

unsafe impl Send for UPtr {}
unsafe impl Sync for UPtr {}

impl Zero for UPtr {
    fn zero() -> Self {
        UPtr { p: std::ptr::null_mut(), keep: None }
    }
}

impl PartialEq for UPtr {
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
        UPtr { p: p.raw() as *mut u8, keep: p.keep().clone() }
    }
    /// The pointer as a *T. In Go every pointer-shaped value is one word,
    /// and *(*unsafe.Pointer)(unsafe.Pointer(&ch)) reads a channel as a
    /// pointer; here an unsafe.Pointer is larger than a channel. When the
    /// memory holds a smaller value than T, an unsafe.Pointer is made of
    /// its first word, in a new variable; any other T panics.
    pub fn to_ptr<T: 'static>(&self) -> Ptr<T> {
        if let Some(k) = &self.keep {
            let base = Arc::as_ptr(k) as *const u8 as usize;
            let size = std::mem::size_of_val(&**k);
            let off = (self.p as usize).wrapping_sub(base);
            if off < size && off + std::mem::size_of::<T>() > size {
                if std::any::TypeId::of::<T>() == std::any::TypeId::of::<UPtr>() {
                    let word = unsafe { *(self.p as *const *mut u8) };
                    let p = Ptr::new(UPtr { p: word, keep: Some(k.clone()) });
                    return Ptr { p: p.p as *mut T, keep: p.keep };
                }
                panic!("go2rust: an unsafe.Pointer conversion reads a {} from a smaller value", std::any::type_name::<T>());
            }
        }
        Ptr::from_raw(self.p as *mut T, self.keep.clone())
    }
    pub fn from_addr(a: usize) -> UPtr {
        UPtr { p: a as usize as *mut u8, keep: None }
    }
    pub fn addr(&self) -> usize {
        self.p as usize
    }
}
