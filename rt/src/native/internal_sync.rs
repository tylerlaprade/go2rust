//! internal/sync: the types sync's hold, and its runtime hooks, the
//! semaphores sync.Mutex sleeps on.

use super::sync_atomic as atomic;
use crate::func::Func;
use std::marker::PhantomData;
use std::mem::offset_of;

use crate::go::{describe, GoType, Parts};
use crate::iface::{Field, GoHash, Iface, Kind, Method, Type};
use crate::mem::{Ptr, UPtr, Zero};
use crate::place::Place;
use crate::string::GoString;
use crate::Uintptr;

/// What sync.Mutex holds. Its algorithm is sync's (sync.rs).
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Mutex {
    pub state: i32,
    pub sema: u32,
}

crate::go_metadata!(struct Mutex ("sync.Mutex", "internal/sync", std::mem::size_of::<Self>(), comparable) {
    private state: i32,
    private sema: u32,
}
    pointer Lock() -> () = "Lock()";
    pointer TryLock() -> bool = "TryLock() bool";
    pointer Unlock() -> () = "Unlock()";
);

impl Mutex {
    pub fn Lock(m: Ptr<Mutex>) {
        super::sync::Mutex::Lock(m.cast())
    }
    pub fn TryLock(m: Ptr<Mutex>) -> bool {
        super::sync::Mutex::TryLock(m.cast())
    }
    pub fn Unlock(m: Ptr<Mutex>) {
        super::sync::Mutex::Unlock(m.cast())
    }
}

/// A node of gc's trie, which `root` points to as reflect sees it.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct indirect {}

crate::go_metadata!(struct indirect ("sync.indirect[interface {},interface {}]", "internal/sync", 0, comparable) {});

/// What sync.Map holds: gc's trie, whose place a Go map takes here.
#[repr(C)]
pub struct HashTrieMap<K, V> {
    pub inited: atomic::Uint32,
    pub initMu: Mutex,
    /// The map, a Map<Iface, Iface>.
    pub root: atomic::Pointer<indirect>,
    pub keyHash: hashFunc,
    pub valEqual: equalFunc,
    pub seed: Uintptr,
    _types_: PhantomData<fn() -> (K, V)>,
}

impl<K, V> Copy for HashTrieMap<K, V> {}
impl<K, V> Clone for HashTrieMap<K, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K, V> Zero for HashTrieMap<K, V> {
    fn zero() -> Self {
        HashTrieMap {
            inited: Zero::zero(),
            initMu: Zero::zero(),
            root: Zero::zero(),
            keyHash: Zero::zero(),
            valEqual: Zero::zero(),
            seed: Zero::zero(),
            _types_: PhantomData,
        }
    }
}

impl<K: GoType, V: GoType> GoType for HashTrieMap<K, V> {
    fn go_type() -> &'static Type {
        let name = || format!("sync.HashTrieMap[{},{}]", crate::go::link_name::<K>(), crate::go::link_name::<V>());
        describe::<Self>(name, "internal/sync", Kind::Struct, std::mem::size_of::<Self>(), <Self as super::RuntimeMethods>::value_methods, Parts::Struct(|| {
            vec![
                Field::new::<atomic::Uint32>("inited", offset_of!(Self, inited), "internal/sync", false, ""),
                Field::new::<Mutex>("initMu", offset_of!(Self, initMu), "internal/sync", false, ""),
                Field::new::<atomic::Pointer<indirect>>("root", offset_of!(Self, root), "internal/sync", false, ""),
                Field::new::<hashFunc>("keyHash", offset_of!(Self, keyHash), "internal/sync", false, ""),
                Field::new::<equalFunc>("valEqual", offset_of!(Self, valEqual), "internal/sync", false, ""),
                Field::new::<Uintptr>("seed", offset_of!(Self, seed), "internal/sync", false, ""),
            ]
        }))
    }
    fn ptr_methods() -> Vec<Method> {
        <Self as super::RuntimeMethods>::pointer_methods()
    }
}

/// sync.Map's methods, which hold its lock: a sync.Map is its
/// HashTrieMap after a field of no size.
impl<K: GoType, V: GoType> HashTrieMap<K, V> {
    pub fn Load(m: Ptr<Self>, k: K) -> (V, bool) {
        let (v, ok) = super::sync::Map::Load(m.cast(), Iface::new(k));
        (if ok { V::from_arg(v) } else { V::zero() }, ok)
    }
    pub fn LoadOrStore(m: Ptr<Self>, k: K, v: V) -> (V, bool) {
        let (v, loaded) = super::sync::Map::LoadOrStore(m.cast(), Iface::new(k), Iface::new(v));
        (V::from_arg(v), loaded)
    }
    pub fn Store(m: Ptr<Self>, k: K, v: V) {
        super::sync::Map::Store(m.cast(), Iface::new(k), Iface::new(v))
    }
    pub fn Swap(m: Ptr<Self>, k: K, v: V) -> (V, bool) {
        let (v, loaded) = super::sync::Map::Swap(m.cast(), Iface::new(k), Iface::new(v));
        (if loaded { V::from_arg(v) } else { V::zero() }, loaded)
    }
    pub fn CompareAndSwap(m: Ptr<Self>, k: K, old: V, new: V) -> bool {
        super::sync::Map::CompareAndSwap(m.cast(), Iface::new(k), Iface::new(old), Iface::new(new))
    }
    pub fn LoadAndDelete(m: Ptr<Self>, k: K) -> (V, bool) {
        let (v, loaded) = super::sync::Map::LoadAndDelete(m.cast(), Iface::new(k));
        (if loaded { V::from_arg(v) } else { V::zero() }, loaded)
    }
    pub fn Delete(m: Ptr<Self>, k: K) {
        super::sync::Map::Delete(m.cast(), Iface::new(k))
    }
    pub fn CompareAndDelete(m: Ptr<Self>, k: K, old: V) -> bool {
        super::sync::Map::CompareAndDelete(m.cast(), Iface::new(k), Iface::new(old))
    }
    pub fn Range(m: Ptr<Self>, f: Func<dyn Fn(K, V) -> bool + Send + Sync>) {
        super::sync::Map::Range(m.cast(), Func::from(move |k: Iface, v: Iface| f.get()(K::from_arg(k), V::from_arg(v))))
    }
    pub fn All(m: Ptr<Self>) -> Func<dyn Fn(Func<dyn Fn(K, V) -> bool + Send + Sync>) + Send + Sync> {
        Func::from(move |f| Self::Range(m, f))
    }
    pub fn Clear(m: Ptr<Self>) {
        super::sync::Map::Clear(m.cast())
    }
}

type HashFn = dyn Fn(UPtr, Uintptr) -> Uintptr + Send + Sync;
type EqualFn = dyn Fn(UPtr, UPtr) -> bool + Send + Sync;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct hashFunc(pub Func<HashFn>);

crate::go_metadata! {
    newtype hashFunc("sync.hashFunc", "internal/sync", 8, plain, Func)
    Func<HashFn> => crate::go::Parts::func::<Func<HashFn>>();
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct equalFunc(pub Func<EqualFn>);

crate::go_metadata! {
    newtype equalFunc("sync.equalFunc", "internal/sync", 8, plain, Func)
    Func<EqualFn> => crate::go::Parts::func::<Func<EqualFn>>();
}

const _: () = assert!(std::mem::size_of::<crate::Map<Iface, Iface>>() == std::mem::size_of::<atomic::Pointer<indirect>>());

impl HashTrieMap<Iface, Iface> {
    /// The map that holds the entries, made at the first use, with sync's
    /// lock of its Maps held.
    pub(super) fn entries(m: &Ptr<Self>) -> crate::Map<Iface, Iface> {
        let root = crate::addr!(m.root).cast::<crate::Map<Iface, Iface>>();
        if crate::get!(m.inited.v) == 0 {
            root.store(crate::Map::make(0));
            crate::set!(m.keyHash = hashFunc(Func::from(|k: UPtr, seed: Uintptr| {
                let mut h = std::collections::hash_map::DefaultHasher::new();
                GoHash::go_hash(&seed, &mut h);
                GoHash::go_hash(&k.to_ptr::<Iface>().load(), &mut h);
                Uintptr(std::hash::Hasher::finish(&h) as usize)
            })));
            crate::set!(m.valEqual = equalFunc(Func::from(|a: UPtr, b: UPtr| a.to_ptr::<Iface>().load() == b.to_ptr::<Iface>().load())));
            crate::set!(m.seed = Uintptr(super::rand64() as usize));
            crate::set!(m.inited.v = 1);
        }
        root.load()
    }

    /// Drops the entries for an empty map, with sync's lock of its Maps held.
    pub(super) fn replace_entries(m: &Ptr<Self>) {
        Self::entries(m);
        crate::addr!(m.root).cast::<crate::Map<Iface, Iface>>().store(crate::Map::make(0));
    }
}

pub fn runtime_SemacquireMutex(sema: Ptr<u32>, _lifo: bool, _skip: isize) {
    super::sync::semacquire(&sema)
}
pub fn runtime_Semrelease(sema: Ptr<u32>, _handoff: bool, _skip: isize) {
    super::sync::semrelease(&sema)
}
/// Spinning only pays with other processors running goroutines; a waiter
/// here sleeps at once.
pub fn runtime_canSpin(_i: isize) -> bool {
    false
}
pub fn runtime_doSpin() {
    std::hint::spin_loop()
}
pub fn runtime_nanotime() -> i64 {
    super::nanotime()
}
pub fn runtime_rand() -> u64 {
    super::rand64()
}
pub fn fatal(s: GoString) {
    super::fatal(&s)
}
pub fn throw(s: GoString) {
    super::fatal(&s)
}
