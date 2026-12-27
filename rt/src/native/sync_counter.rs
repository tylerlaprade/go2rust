use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

use super::sync::Mutex;
use super::sync_atomic as atomic;
use crate::go::GoNumber;
use crate::mem::{Ptr, Zero};
use crate::place::Place;
use crate::string::GoString;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct stripe {
    pub mu: Mutex,
    pub stripeCap: atomic::Uint32,
    pub block: atomic::Pointer<Ptr<u64>>,
}

crate::go_metadata!(struct stripe ("sync.stripe", "sync", std::mem::size_of::<Self>(), comparable) {
    private mu: Mutex,
    private stripeCap: atomic::Uint32,
    private block: atomic::Pointer<Ptr<u64>>,
});

#[repr(C)]
pub struct Counter<T> {
    pub cache: stripe,
    pub _types_: std::marker::PhantomData<fn() -> (T,)>,
}

impl<T> Copy for Counter<T> {}
impl<T> Clone for Counter<T> {
    fn clone(&self) -> Self {
        *self
    }
}

crate::go_metadata!(struct Counter<T: [crate::go::GoValue + GoNumber]> (|| format!("sync.Counter[{}]", crate::go::link_name::<T>()), "sync", std::mem::size_of::<Self>(), comparable) [marker _types_: std::marker::PhantomData<fn() -> (T,)>] {
    private cache: stripe,
}
    runtime
);

impl<T: GoNumber> Counter<T> {
    const FITS: () = assert!(std::mem::size_of::<T>() == std::mem::size_of::<u64>());

    fn number(bits: u64) -> T {
        let () = Self::FITS;
        unsafe { std::mem::transmute_copy(&bits) }
    }

    fn bits(number: T) -> u64 {
        let () = Self::FITS;
        unsafe { std::mem::transmute_copy(&number) }
    }

    fn sum(c: Ptr<Self>) -> Option<&'static AtomicU64> {
        let shards = atomic::Pointer::Load(crate::addr!(c.cache.block));
        (!shards.is_nil()).then(|| unsafe { AtomicU64::from_ptr((*shards.raw()).raw()) })
    }

    pub fn Add(c: Ptr<Self>, delta: T) {
        if c.is_nil() {
            super::fatal(&GoString::lit("unexpected signal during runtime execution"));
        }
        let sum = Self::sum(c).unwrap_or_else(|| {
            atomic::Pointer::CompareAndSwap(crate::addr!(c.cache.block), Zero::zero(), Ptr::new(Ptr::new(0)));
            atomic::Uint32::Store(crate::addr!(c.cache.stripeCap), 1);
            Self::sum(c).expect("go2rust: a sync.Counter lost its sum")
        });
        let mut old = sum.load(SeqCst);
        while let Err(now) = sum.compare_exchange_weak(old, Self::bits(Self::number(old) + delta), SeqCst, SeqCst) {
            old = now;
        }
    }

    pub fn Value(c: Ptr<Self>) -> T {
        Self::number(Self::sum(c).map_or(0, |sum| sum.load(SeqCst)))
    }
}
