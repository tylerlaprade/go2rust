//! sync/atomic, over the real memory a Go pointer addresses.
//!
//! Every Go pointer is a raw address, so an atomic operation is the
//! processor's atomic instruction on that address, as in Go.

use std::sync::atomic::{AtomicI32, AtomicI64, AtomicPtr, AtomicU32, AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

use crate::go::{describe_comparable, GoType, GoUnder, Parts};
use crate::iface::{Field, GoHash, Iface, Kind, Type};
use crate::mem::{Ptr, UPtr, Zero};

macro_rules! at {
    ($a:ty, $p:expr) => {
        unsafe { <$a>::from_ptr($p.check() as *mut _) }
    };
}

// ---- Functions on plain integers and pointers.

macro_rules! int_funcs {
    ($t:ty, $a:ty, pub fn $add:ident, pub fn $cas:ident, pub fn $load:ident, pub fn $store:ident, pub fn $swap:ident, pub fn $and:ident, pub fn $or:ident) => {
        pub fn $add(p: Ptr<$t>, d: $t) -> $t {
            <$t>::wrap(at!($a, p).fetch_add(d.under(), SeqCst).wrapping_add(d.under()))
        }
        pub fn $cas(p: Ptr<$t>, old: $t, new: $t) -> bool {
            at!($a, p).compare_exchange(old.under(), new.under(), SeqCst, SeqCst).is_ok()
        }
        pub fn $load(p: Ptr<$t>) -> $t {
            <$t>::wrap(at!($a, p).load(SeqCst))
        }
        pub fn $store(p: Ptr<$t>, v: $t) {
            at!($a, p).store(v.under(), SeqCst)
        }
        pub fn $swap(p: Ptr<$t>, v: $t) -> $t {
            <$t>::wrap(at!($a, p).swap(v.under(), SeqCst))
        }
        pub fn $and(p: Ptr<$t>, m: $t) -> $t {
            <$t>::wrap(at!($a, p).fetch_and(m.under(), SeqCst))
        }
        pub fn $or(p: Ptr<$t>, m: $t) -> $t {
            <$t>::wrap(at!($a, p).fetch_or(m.under(), SeqCst))
        }
    };
}

int_funcs!(i32, AtomicI32, pub fn AddInt32, pub fn CompareAndSwapInt32, pub fn LoadInt32, pub fn StoreInt32, pub fn SwapInt32, pub fn AndInt32, pub fn OrInt32);
int_funcs!(i64, AtomicI64, pub fn AddInt64, pub fn CompareAndSwapInt64, pub fn LoadInt64, pub fn StoreInt64, pub fn SwapInt64, pub fn AndInt64, pub fn OrInt64);
int_funcs!(u32, AtomicU32, pub fn AddUint32, pub fn CompareAndSwapUint32, pub fn LoadUint32, pub fn StoreUint32, pub fn SwapUint32, pub fn AndUint32, pub fn OrUint32);
int_funcs!(u64, AtomicU64, pub fn AddUint64, pub fn CompareAndSwapUint64, pub fn LoadUint64, pub fn StoreUint64, pub fn SwapUint64, pub fn AndUint64, pub fn OrUint64);
int_funcs!(crate::Uintptr, AtomicUsize, pub fn AddUintptr, pub fn CompareAndSwapUintptr, pub fn LoadUintptr, pub fn StoreUintptr, pub fn SwapUintptr, pub fn AndUintptr, pub fn OrUintptr);

// unsafe.Pointer: one word, changed atomically.

/// The slot an unsafe.Pointer lives in, as a raw address word.
fn uptr_word(p: &Ptr<UPtr>) -> &'static AtomicPtr<u8> {
    unsafe { AtomicPtr::from_ptr(p.check() as *mut *mut u8) }
}

pub fn LoadPointer(p: Ptr<UPtr>) -> UPtr {
    UPtr { p: uptr_word(&p).load(SeqCst) }
}

pub fn StorePointer(p: Ptr<UPtr>, v: UPtr) {
    uptr_word(&p).store(v.p, SeqCst)
}

pub fn SwapPointer(p: Ptr<UPtr>, v: UPtr) -> UPtr {
    UPtr { p: uptr_word(&p).swap(v.p, SeqCst) }
}

pub fn CompareAndSwapPointer(p: Ptr<UPtr>, old: UPtr, new: UPtr) -> bool {
    uptr_word(&p).compare_exchange(old.p, new.p, SeqCst, SeqCst).is_ok()
}

// ---- The types.

/// Embedded to make `go vet` complain about copies.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct noCopy {}

crate::go_metadata!(struct noCopy ("atomic.noCopy", "sync/atomic", 0, comparable) {}
    pointer Lock() -> () = "Lock()";
    pointer Unlock() -> () = "Unlock()";
);

impl noCopy {
    pub fn Lock(_: Ptr<noCopy>) {}
    pub fn Unlock(_: Ptr<noCopy>) {}
}

/// Aligns a 64-bit number where the processor's word is smaller.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct align64 {}

crate::go_metadata!(struct align64 ("atomic.align64", "sync/atomic", 0, comparable) {});

/// A field of no size, which Go's struct begins with.
fn first<T: GoType>() -> Field {
    Field::new::<T>("_", 0, "sync/atomic", false, "")
}

/// The one field with a value.
fn value<T: GoType>() -> Field {
    Field::new::<T>("v", 0, "sync/atomic", false, "")
}

macro_rules! int_type {
    ($name:ident, $go:expr, $size:expr, $t:ty, $a:ty, [$($align:ty)?]) => {
        #[derive(Clone, Copy, Default, PartialEq)]
        #[repr(C)]
        pub struct $name {
            pub v: $t,
        }
        impl Zero for $name {
            fn zero() -> Self {
                $name { v: Zero::zero() }
            }
        }
        impl GoHash for $name {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                GoHash::go_hash(&self.v, h)
            }
        }
        impl GoType for $name {
            fn go_type() -> &'static Type {
                describe_comparable::<Self>($go, "sync/atomic", Kind::Struct, $size, <Self as crate::native::RuntimeMethods>::value_methods, Parts::Struct(|| vec![first::<noCopy>(), $(first::<$align>(),)? value::<$t>()]))
            }
            fn ptr_methods() -> Vec<crate::iface::Method> {
                <Self as crate::native::RuntimeMethods>::pointer_methods()
            }
        }
        impl $name {
            pub fn Load(p: Ptr<$name>) -> $t {
                <$t>::wrap(at!($a, p).load(SeqCst))
            }
            pub fn Store(p: Ptr<$name>, v: $t) {
                at!($a, p).store(v.under(), SeqCst)
            }
            pub fn Swap(p: Ptr<$name>, v: $t) -> $t {
                <$t>::wrap(at!($a, p).swap(v.under(), SeqCst))
            }
            pub fn CompareAndSwap(p: Ptr<$name>, old: $t, new: $t) -> bool {
                at!($a, p).compare_exchange(old.under(), new.under(), SeqCst, SeqCst).is_ok()
            }
            pub fn Add(p: Ptr<$name>, d: $t) -> $t {
                <$t>::wrap(at!($a, p).fetch_add(d.under(), SeqCst).wrapping_add(d.under()))
            }
            pub fn And(p: Ptr<$name>, m: $t) -> $t {
                <$t>::wrap(at!($a, p).fetch_and(m.under(), SeqCst))
            }
            pub fn Or(p: Ptr<$name>, m: $t) -> $t {
                <$t>::wrap(at!($a, p).fetch_or(m.under(), SeqCst))
            }
        }
    };
}

int_type!(Int32, "atomic.Int32", 4, i32, AtomicI32, []);
int_type!(Int64, "atomic.Int64", 8, i64, AtomicI64, [align64]);
int_type!(Uint32, "atomic.Uint32", 4, u32, AtomicU32, []);
int_type!(Uint64, "atomic.Uint64", 8, u64, AtomicU64, [align64]);
int_type!(Uintptr, "atomic.Uintptr", 8, crate::Uintptr, AtomicUsize, []);

#[derive(Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct Bool {
    pub v: u32,
}
impl Zero for Bool {
    fn zero() -> Self {
        Bool { v: 0 }
    }
}
impl GoHash for Bool {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        GoHash::go_hash(&self.v, h)
    }
}
impl GoType for Bool {
    fn go_type() -> &'static Type {
        describe_comparable::<Self>("atomic.Bool", "sync/atomic", Kind::Struct, 4, <Self as crate::native::RuntimeMethods>::value_methods, Parts::Struct(|| vec![first::<noCopy>(), value::<u32>()]))
    }
    fn ptr_methods() -> Vec<crate::iface::Method> {
        <Self as crate::native::RuntimeMethods>::pointer_methods()
    }
}
impl Bool {
    pub fn Load(p: Ptr<Bool>) -> bool {
        at!(AtomicU32, p).load(SeqCst) != 0
    }
    pub fn Store(p: Ptr<Bool>, v: bool) {
        at!(AtomicU32, p).store(v as u32, SeqCst)
    }
    pub fn Swap(p: Ptr<Bool>, v: bool) -> bool {
        at!(AtomicU32, p).swap(v as u32, SeqCst) != 0
    }
    pub fn CompareAndSwap(p: Ptr<Bool>, old: bool, new: bool) -> bool {
        at!(AtomicU32, p).compare_exchange(old as u32, new as u32, SeqCst, SeqCst).is_ok()
    }
}

/// atomic.Pointer[T]: a *T read and written atomically.
#[repr(C)]
pub struct Pointer<T> {
    pub v: Ptr<T>,
}
impl<T> Copy for Pointer<T> {}
impl<T> Clone for Pointer<T> {
    fn clone(&self) -> Self {
        Pointer { v: self.v.clone() }
    }
}
impl<T> Zero for Pointer<T> {
    fn zero() -> Self {
        Pointer { v: Zero::zero() }
    }
}
impl<T> PartialEq for Pointer<T> {
    fn eq(&self, o: &Self) -> bool {
        self.v == o.v
    }
}
impl<T> GoHash for Pointer<T> {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        h.write_usize(self.v.raw() as usize)
    }
}

/// Pointer[T]'s slot, seen as an unsafe.Pointer slot: Ptr<T> and UPtr
/// have the same layout.
fn as_uptr<T>(p: &Ptr<Pointer<T>>) -> Ptr<UPtr> {
    p.cast::<UPtr>()
}

fn to_ptr<T: 'static>(u: UPtr) -> Ptr<T> {
    u.to_ptr()
}

fn from_ptr<T>(p: &Ptr<T>) -> UPtr {
    UPtr::from_ptr(p)
}

impl<T: 'static> Pointer<T> {
    pub fn Load(p: Ptr<Pointer<T>>) -> Ptr<T> {
        to_ptr(LoadPointer(as_uptr(&p)))
    }
    pub fn Store(p: Ptr<Pointer<T>>, v: Ptr<T>) {
        StorePointer(as_uptr(&p), from_ptr(&v))
    }
    pub fn Swap(p: Ptr<Pointer<T>>, v: Ptr<T>) -> Ptr<T> {
        to_ptr(SwapPointer(as_uptr(&p), from_ptr(&v)))
    }
    pub fn CompareAndSwap(p: Ptr<Pointer<T>>, old: Ptr<T>, new: Ptr<T>) -> bool {
        CompareAndSwapPointer(as_uptr(&p), from_ptr(&old), from_ptr(&new))
    }
}

impl<T: GoType + Zero> GoType for Pointer<T> {
    fn go_type() -> &'static Type {
        let name = || format!("atomic.Pointer[{}]", crate::go::link_name::<T>());
        describe_comparable::<Self>(name, "sync/atomic", Kind::Struct, 8, <Self as crate::native::RuntimeMethods>::value_methods, Parts::Struct(|| vec![first::<[Ptr<T>; 0]>(), first::<noCopy>(), value::<UPtr>()]))
    }
    fn ptr_methods() -> Vec<crate::iface::Method> {
        <Self as crate::native::RuntimeMethods>::pointer_methods()
    }
}

/// atomic.Value: an interface value, stored and loaded under a lock.
#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Value {
    pub v: Iface,
}
impl Zero for Value {
    fn zero() -> Self {
        Value { v: Zero::zero() }
    }
}
impl GoHash for Value {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        GoHash::go_hash(&self.v, h)
    }
}

static VALUE_LOCK: Mutex<()> = Mutex::new(());

fn value_panic(msg: &'static [u8]) -> ! {
    crate::panic::go_panic(Iface::with_type(&crate::types::STRING, crate::string::GoString::lit_bytes(msg)))
}

impl GoType for Value {
    fn go_type() -> &'static Type {
        describe_comparable::<Self>("atomic.Value", "sync/atomic", Kind::Struct, 16, <Self as crate::native::RuntimeMethods>::value_methods, Parts::Struct(|| vec![value::<Iface>()]))
    }
    fn ptr_methods() -> Vec<crate::iface::Method> {
        <Self as crate::native::RuntimeMethods>::pointer_methods()
    }
}

impl Value {
pub fn Load(p: Ptr<Value>) -> Iface {
    p.check();
    let _g = VALUE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    p.load().v
}

fn exchange(p: &Ptr<Value>, v: Iface) -> Option<Iface> {
    p.check();
    let _g = VALUE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let cur = p.load().v;
    if !cur.is_nil() && !cur.has_type_of(&v) {
        return None;
    }
    p.store(Value { v });
    Some(cur)
}

pub fn Store(p: Ptr<Value>, v: Iface) {
    if v.is_nil() {
        value_panic(b"sync/atomic: store of nil value into Value");
    }
    if Value::exchange(&p, v).is_none() {
        value_panic(b"sync/atomic: store of inconsistently typed value into Value");
    }
}

pub fn Swap(p: Ptr<Value>, v: Iface) -> Iface {
    if v.is_nil() {
        value_panic(b"sync/atomic: swap of nil value into Value");
    }
    match Value::exchange(&p, v) {
        Some(old) => old,
        None => value_panic(b"sync/atomic: swap of inconsistently typed value into Value"),
    }
}

pub fn CompareAndSwap(p: Ptr<Value>, old: Iface, new: Iface) -> bool {
    if new.is_nil() {
        value_panic(b"sync/atomic: compare and swap of nil value into Value");
    }
    if !old.is_nil() && !old.has_type_of(&new) {
        value_panic(b"sync/atomic: compare and swap of inconsistently typed values");
    }
    loop {
        let cur = Value::Load(p);
        if !cur.is_nil() && !cur.has_type_of(&new) {
            value_panic(b"sync/atomic: compare and swap of inconsistently typed value into Value");
        }
        if cur.is_nil() != old.is_nil() || cur != old {
            return false;
        }
        let _g = VALUE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if p.load().v.is_the_same_word(&cur) {
            p.store(Value { v: new });
            return true;
        }
    }
}
}
