//! sync/atomic, over the real memory a Go pointer addresses.
//!
//! Every Go pointer is a raw address, so an atomic operation is the
//! processor's atomic instruction on that address, as in Go.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicPtr, AtomicU32, AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

use crate::go::{describe_comparable, GoType, Parts};
use crate::iface::{GoHash, Iface, Kind, Type};
use crate::mem::{Ptr, UPtr, Zero};

macro_rules! at {
    ($a:ty, $p:expr) => {
        unsafe { <$a>::from_ptr($p.raw() as *mut _) }
    };
}

// ---- Functions on plain integers and pointers.

macro_rules! int_funcs {
    ($t:ty, $a:ty, pub fn $add:ident, pub fn $cas:ident, pub fn $load:ident, pub fn $store:ident, pub fn $swap:ident, pub fn $and:ident, pub fn $or:ident) => {
        pub fn $add(p: Ptr<$t>, d: $t) -> $t {
            at!($a, p).fetch_add(d, SeqCst).wrapping_add(d)
        }
        pub fn $cas(p: Ptr<$t>, old: $t, new: $t) -> bool {
            at!($a, p).compare_exchange(old, new, SeqCst, SeqCst).is_ok()
        }
        pub fn $load(p: Ptr<$t>) -> $t {
            at!($a, p).load(SeqCst)
        }
        pub fn $store(p: Ptr<$t>, v: $t) {
            at!($a, p).store(v, SeqCst)
        }
        pub fn $swap(p: Ptr<$t>, v: $t) -> $t {
            at!($a, p).swap(v, SeqCst)
        }
        pub fn $and(p: Ptr<$t>, m: $t) -> $t {
            at!($a, p).fetch_and(m, SeqCst)
        }
        pub fn $or(p: Ptr<$t>, m: $t) -> $t {
            at!($a, p).fetch_or(m, SeqCst)
        }
    };
}

int_funcs!(i32, AtomicI32, pub fn AddInt32, pub fn CompareAndSwapInt32, pub fn LoadInt32, pub fn StoreInt32, pub fn SwapInt32, pub fn AndInt32, pub fn OrInt32);
int_funcs!(i64, AtomicI64, pub fn AddInt64, pub fn CompareAndSwapInt64, pub fn LoadInt64, pub fn StoreInt64, pub fn SwapInt64, pub fn AndInt64, pub fn OrInt64);
int_funcs!(u32, AtomicU32, pub fn AddUint32, pub fn CompareAndSwapUint32, pub fn LoadUint32, pub fn StoreUint32, pub fn SwapUint32, pub fn AndUint32, pub fn OrUint32);
int_funcs!(u64, AtomicU64, pub fn AddUint64, pub fn CompareAndSwapUint64, pub fn LoadUint64, pub fn StoreUint64, pub fn SwapUint64, pub fn AndUint64, pub fn OrUint64);
int_funcs!(usize, AtomicUsize, pub fn AddUintptr, pub fn CompareAndSwapUintptr, pub fn LoadUintptr, pub fn StoreUintptr, pub fn SwapUintptr, pub fn AndUintptr, pub fn OrUintptr);

// unsafe.Pointer: the address changes atomically; the keepalive that goes
// with it is kept beside it under a lock, so a load never sees an address
// whose object was freed.

static KEEPS: Mutex<Option<std::collections::HashMap<usize, Option<crate::mem::Keep>>>> = Mutex::new(None);

fn keep_of(slot: usize) -> Option<crate::mem::Keep> {
    let g = KEEPS.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().and_then(|m| m.get(&slot).cloned()).flatten()
}

fn set_keep(slot: usize, k: Option<crate::mem::Keep>) {
    let mut g = KEEPS.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(Default::default).insert(slot, k);
}

/// The slot an unsafe.Pointer lives in, as a raw address word.
fn uptr_word(p: &Ptr<UPtr>) -> &'static AtomicPtr<u8> {
    // UPtr's first field is the address.
    unsafe { AtomicPtr::from_ptr(p.raw() as *mut *mut u8) }
}

pub fn LoadPointer(p: Ptr<UPtr>) -> UPtr {
    let _g = KEEPS.lock().unwrap_or_else(|e| e.into_inner());
    let a = uptr_word(&p).load(SeqCst);
    drop(_g);
    UPtr { p: a, keep: if a.is_null() { None } else { keep_of(p.raw() as usize) } }
}

pub fn StorePointer(p: Ptr<UPtr>, v: UPtr) {
    set_keep(p.raw() as usize, v.keep.clone());
    p.store(v);
}

pub fn SwapPointer(p: Ptr<UPtr>, v: UPtr) -> UPtr {
    let old = LoadPointer(p.clone());
    StorePointer(p, v);
    old
}

pub fn CompareAndSwapPointer(p: Ptr<UPtr>, old: UPtr, new: UPtr) -> bool {
    let mut g = KEEPS.lock().unwrap_or_else(|e| e.into_inner());
    let ok = uptr_word(&p).compare_exchange(old.p, new.p, SeqCst, SeqCst).is_ok();
    if ok {
        g.get_or_insert_with(Default::default).insert(p.raw() as usize, new.keep.clone());
        unsafe { (*p.raw()).keep = new.keep };
    }
    ok
}

// ---- The types.

/// Embedded to make `go vet` complain about copies; nothing at run time.
#[derive(Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct noCopy {}
impl Zero for noCopy {
    fn zero() -> Self {
        noCopy {}
    }
}
impl GoHash for noCopy {
    fn go_hash(&self, _h: &mut dyn std::hash::Hasher) {}
}

#[derive(Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct align64 {}
impl Zero for align64 {
    fn zero() -> Self {
        align64 {}
    }
}
impl GoHash for align64 {
    fn go_hash(&self, _h: &mut dyn std::hash::Hasher) {}
}

macro_rules! int_type {
    ($name:ident, $go:expr, $size:expr, $t:ty, $a:ty) => {
        #[derive(Clone, Default, PartialEq)]
        #[repr(C)]
        pub struct $name {
            pub v: $t,
        }
        impl Zero for $name {
            fn zero() -> Self {
                $name { v: 0 }
            }
        }
        impl GoHash for $name {
            fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
                GoHash::go_hash(&self.v, h)
            }
        }
        impl GoType for $name {
            fn go_type() -> &'static Type {
                describe_comparable::<Self>($go, "sync/atomic", Kind::Struct, $size, || vec![], Parts::None)
            }
        }
        impl $name {
            pub fn Load(p: Ptr<$name>) -> $t {
                at!($a, p).load(SeqCst)
            }
            pub fn Store(p: Ptr<$name>, v: $t) {
                at!($a, p).store(v, SeqCst)
            }
            pub fn Swap(p: Ptr<$name>, v: $t) -> $t {
                at!($a, p).swap(v, SeqCst)
            }
            pub fn CompareAndSwap(p: Ptr<$name>, old: $t, new: $t) -> bool {
                at!($a, p).compare_exchange(old, new, SeqCst, SeqCst).is_ok()
            }
            pub fn Add(p: Ptr<$name>, d: $t) -> $t {
                at!($a, p).fetch_add(d, SeqCst).wrapping_add(d)
            }
            pub fn And(p: Ptr<$name>, m: $t) -> $t {
                at!($a, p).fetch_and(m, SeqCst)
            }
            pub fn Or(p: Ptr<$name>, m: $t) -> $t {
                at!($a, p).fetch_or(m, SeqCst)
            }
        }
    };
}

int_type!(Int32, "atomic.Int32", 4, i32, AtomicI32);
int_type!(Int64, "atomic.Int64", 8, i64, AtomicI64);
int_type!(Uint32, "atomic.Uint32", 4, u32, AtomicU32);
int_type!(Uint64, "atomic.Uint64", 8, u64, AtomicU64);
int_type!(Uintptr, "atomic.Uintptr", 8, usize, AtomicUsize);

#[derive(Clone, Default, PartialEq)]
#[repr(C)]
pub struct Bool {
    pub v: bool,
}
impl Zero for Bool {
    fn zero() -> Self {
        Bool { v: false }
    }
}
impl GoHash for Bool {
    fn go_hash(&self, h: &mut dyn std::hash::Hasher) {
        GoHash::go_hash(&self.v, h)
    }
}
impl GoType for Bool {
    fn go_type() -> &'static Type {
        describe_comparable::<Self>("atomic.Bool", "sync/atomic", Kind::Struct, 4, || vec![], Parts::None)
    }
}
impl Bool {
    pub fn Load(p: Ptr<Bool>) -> bool {
        at!(AtomicBool, p).load(SeqCst)
    }
    pub fn Store(p: Ptr<Bool>, v: bool) {
        at!(AtomicBool, p).store(v, SeqCst)
    }
    pub fn Swap(p: Ptr<Bool>, v: bool) -> bool {
        at!(AtomicBool, p).swap(v, SeqCst)
    }
    pub fn CompareAndSwap(p: Ptr<Bool>, old: bool, new: bool) -> bool {
        at!(AtomicBool, p).compare_exchange(old, new, SeqCst, SeqCst).is_ok()
    }
}

/// atomic.Pointer[T]: a *T read and written atomically.
#[repr(C)]
pub struct Pointer<T> {
    pub v: Ptr<T>,
}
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
        let name = || format!("atomic.Pointer[{}]", T::go_type().name);
        describe_comparable::<Self>(name, "sync/atomic", Kind::Struct, 8, || vec![], Parts::None)
    }
}

/// atomic.Value: an interface value, stored and loaded under a lock.
#[derive(Clone, PartialEq)]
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
        describe_comparable::<Self>("atomic.Value", "sync/atomic", Kind::Struct, 16, || vec![], Parts::None)
    }
}

impl Value {
pub fn Load(p: Ptr<Value>) -> Iface {
    let _g = VALUE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    p.load().v
}

fn check_store(p: &Ptr<Value>, v: &Iface) {
    if v.is_nil() {
        value_panic(b"sync/atomic: store of nil value into Value");
    }
    let cur = p.load().v;
    if let (Some(a), Some(b)) = (cur.t, v.t) {
        if !crate::iface::same(a, b) {
            value_panic(b"sync/atomic: store of inconsistently typed value into Value");
        }
    }
}

pub fn Store(p: Ptr<Value>, v: Iface) {
    let _g = VALUE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    Value::check_store(&p, &v);
    p.store(Value { v });
}

pub fn Swap(p: Ptr<Value>, v: Iface) -> Iface {
    let _g = VALUE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if v.is_nil() {
        value_panic(b"sync/atomic: swap of nil value into Value");
    }
    let cur = p.load().v;
    if let (Some(a), Some(b)) = (cur.t, v.t) {
        if !crate::iface::same(a, b) {
            value_panic(b"sync/atomic: swap of inconsistently typed value into Value");
        }
    }
    p.store(Value { v });
    cur
}

pub fn CompareAndSwap(p: Ptr<Value>, old: Iface, new: Iface) -> bool {
    let _g = VALUE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if new.is_nil() {
        value_panic(b"sync/atomic: compare and swap of nil value into Value");
    }
    if let (Some(a), Some(b)) = (old.t, new.t) {
        if !crate::iface::same(a, b) {
            value_panic(b"sync/atomic: compare and swap of inconsistently typed values");
        }
    }
    let cur = p.load().v;
    if cur.is_nil() {
        if !old.is_nil() {
            return false;
        }
    } else {
        if let (Some(a), Some(b)) = (cur.t, new.t) {
            if !crate::iface::same(a, b) {
                value_panic(b"sync/atomic: compare and swap of inconsistently typed value into Value");
            }
        }
        if cur != old {
            return false;
        }
    }
    p.store(Value { v: new });
    true
}
}
