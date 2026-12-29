//! Go maps: shared hash tables with Go's key equality.

use std::hash::Hasher;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

use crate::abi::MapType;
use crate::go::GoType;
use crate::iface::GoHash;
use crate::mem::{Ptr, Zero};

/// The hasher of map keys and of values hashed for them: a multiply and
/// rotate over the words written, from a seed chosen once per process,
/// as gc's map hash is seeded, finished with murmur's mixer so that every
/// bit of the result depends on every bit written.
pub struct FastHasher(u64);

const MUL: u64 = 0x9e37_79b9_7f4a_7c15;

fn seed() -> u64 {
    static SEED: AtomicU64 = AtomicU64::new(0);
    let s = SEED.load(Ordering::Relaxed);
    if s != 0 {
        return s;
    }
    let local = 0u8;
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let s = (t ^ (&local as *const u8 as u64).rotate_left(32)) | 1;
    match SEED.compare_exchange(0, s, Ordering::Relaxed, Ordering::Relaxed) {
        Ok(_) => s,
        Err(old) => old,
    }
}

impl FastHasher {
    #[inline]
    pub fn new() -> FastHasher {
        FastHasher(seed())
    }

    #[inline]
    pub(crate) fn with_seed(seed: usize) -> FastHasher {
        FastHasher(seed as u64)
    }

    #[inline]
    fn word(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(23) ^ w).wrapping_mul(MUL);
    }
}

impl Default for FastHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher for FastHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(8);
        for c in &mut chunks {
            self.word(u64::from_le_bytes(c.try_into().unwrap()));
        }
        let rest = chunks.remainder();
        if !rest.is_empty() {
            let tail = if let Some(last) = bytes.last_chunk::<8>() {
                u64::from_le_bytes(*last) >> (8 * (8 - rest.len()))
            } else {
                let mut w = [0u8; 8];
                w[..rest.len()].copy_from_slice(rest);
                u64::from_le_bytes(w)
            };
            self.word(tail ^ ((rest.len() as u64) << 56));
        }
    }
    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.word(n as u64)
    }
    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.word(n as u64)
    }
    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.word(n)
    }
    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.word(n as u64)
    }
    #[inline]
    fn finish(&self) -> u64 {
        let mut h = self.0;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    }
}

pub struct MapRuntime {
    pub map_size: usize,
    pub iter_size: usize,
    pub init: unsafe fn(typ: *const MapType, hint: usize, m: *mut u8),
    pub get: unsafe fn(typ: *const MapType, m: *mut u8, key: *const u8) -> *const u8,
    pub assign: unsafe fn(typ: *const MapType, m: *mut u8, key: *const u8) -> *mut u8,
    pub delete: unsafe fn(typ: *const MapType, m: *mut u8, key: *const u8),
    pub clear: unsafe fn(typ: *const MapType, m: *mut u8),
    pub iter_init: unsafe fn(iter: *mut u8, typ: *const MapType, m: *mut u8),
    pub iter_next: unsafe fn(iter: *mut u8) -> (*const u8, *const u8),
    pub memhash: unsafe fn(p: *const u8, seed: usize, len: usize) -> usize,
}

static RUNTIME: OnceLock<&'static MapRuntime> = OnceLock::new();

const ITER_WORDS: usize = 16;
const TYPE_WORD: usize = std::mem::size_of::<*const MapType>();

pub fn install(runtime: &'static MapRuntime) {
    assert!(runtime.iter_size <= ITER_WORDS * std::mem::size_of::<usize>(), "go2rust: internal/runtime/maps.Iter is {} bytes, more than a range's {} words hold", runtime.iter_size, ITER_WORDS);
    let installed = *RUNTIME.get_or_init(|| runtime);
    assert!(std::ptr::eq(installed, runtime), "go2rust: a second implementation of maps was installed");
}

#[inline]
pub(crate) fn runtime() -> &'static MapRuntime {
    match RUNTIME.get() {
        Some(installed) => installed,
        None => map_before_its_package(),
    }
}

#[cold]
fn map_before_its_package() -> ! {
    panic!("go2rust: a map was used before go_internal_runtime_maps::init(). If you added the map to a program that had none, go2rust's README says how to add that crate")
}

#[repr(transparent)]
pub struct Map<K, V> {
    m: *mut u8,
    types: std::marker::PhantomData<(K, V)>,
}

unsafe impl<K, V> Send for Map<K, V> {}
unsafe impl<K, V> Sync for Map<K, V> {}

impl<K, V> Map<K, V> {
    pub fn addr(&self) -> usize {
        self.m as usize
    }

    pub fn nil() -> Self {
        Self::zero()
    }

    pub fn is_nil(&self) -> bool {
        self.m.is_null()
    }

    pub fn len(&self) -> isize {
        len_of_object(self.m)
    }

    #[inline]
    fn map_type(&self) -> *const MapType {
        unsafe { *(self.m.sub(TYPE_WORD) as *const *const MapType) }
    }
}

impl<K, V> Clone for Map<K, V> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K, V> Copy for Map<K, V> {}

impl<K, V> Zero for Map<K, V> {
    fn zero() -> Self {
        Map { m: std::ptr::null_mut(), types: std::marker::PhantomData }
    }
}

impl<K, V> Default for Map<K, V> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<K, V> PartialEq for Map<K, V> {
    #[inline]
    fn eq(&self, o: &Self) -> bool {
        self.m == o.m
    }
}

impl<K: GoType + Zero + PartialEq + GoHash, V: GoType + Zero> Map<K, V> {
    fn declared_type() -> *const MapType {
        <Self as GoType>::go_type().abi() as *const crate::abi::AbiType as *const MapType
    }

    pub fn make(hint: isize) -> Self {
        Map { m: new_object(Self::declared_type(), hint.max(0) as usize), types: std::marker::PhantomData }
    }
}

pub fn new_object(typ: *const MapType, hint: usize) -> *mut u8 {
    let runtime = runtime();
    let layout = std::alloc::Layout::from_size_align(TYPE_WORD + runtime.map_size, 16).expect("go2rust: a map object's layout");
    unsafe {
        let block = std::alloc::alloc_zeroed(layout);
        if block.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        *(block as *mut *const MapType) = typ;
        let m = block.add(TYPE_WORD);
        (runtime.init)(typ, hint, m);
        m
    }
}

impl<K: GoType + Zero + PartialEq + GoHash + Clone, V: GoType + Clone + Zero> Map<K, V> {
    pub fn get(&self, k: &K) -> V {
        self.get2(k).0
    }

    pub fn get2(&self, k: &K) -> (V, bool) {
        if self.m.is_null() {
            unsafe { (runtime().get)(Self::declared_type(), self.m, k as *const K as *const u8) };
            return (V::zero(), false);
        }
        unsafe {
            let elem = (runtime().get)(self.map_type(), self.m, k as *const K as *const u8);
            if elem.is_null() {
                (V::zero(), false)
            } else {
                (crate::mem::read_any(elem as *const V), true)
            }
        }
    }

    pub fn set(&self, k: K, v: V) {
        if self.m.is_null() {
            crate::panic::nil_map_write()
        }
        unsafe {
            let elem = (runtime().assign)(self.map_type(), self.m, &k as *const K as *const u8);
            crate::mem::write_any(elem as *mut V, v)
        }
    }

    /// Puts k in the map, with zero unless it is there, and returns where
    /// its value is.
    pub fn entry(&self, k: K) -> Ptr<V> {
        if self.m.is_null() {
            crate::panic::nil_map_write()
        }
        unsafe { Ptr::from_raw((runtime().assign)(self.map_type(), self.m, &k as *const K as *const u8) as *mut V) }
    }

    pub fn update(&self, k: K, new_value: impl FnOnce(V) -> V) {
        if self.m.is_null() {
            crate::panic::nil_map_write()
        }
        unsafe {
            let elem = (runtime().assign)(self.map_type(), self.m, &k as *const K as *const u8) as *mut V;
            let value = new_value(crate::mem::read_any(elem as *const V));
            crate::mem::write_any(elem, value)
        }
    }

    pub fn delete(&self, k: &K) {
        if self.m.is_null() {
            unsafe { (runtime().delete)(Self::declared_type(), self.m, k as *const K as *const u8) };
            return;
        }
        unsafe { (runtime().delete)(self.map_type(), self.m, k as *const K as *const u8) }
    }

    pub fn clear(&self) {
        if !self.m.is_null() {
            unsafe { (runtime().clear)(self.map_type(), self.m) }
        }
    }

    pub fn keys(&self) -> Vec<K>
    where
        K: Zero,
    {
        let mut keys = Vec::with_capacity(self.len() as usize);
        let mut entries = self.iter();
        loop {
            let (found, k, _) = entries.next();
            if !found {
                return keys;
            }
            keys.push(k);
        }
    }
}

impl<K, V> Map<K, V> {
    pub fn iter(&self) -> MapIter<K, V> {
        MapIter { m: *self, go_iter: [0; ITER_WORDS], state: if self.m.is_null() { IterState::Done } else { IterState::New } }
    }
}

#[derive(PartialEq)]
enum IterState {
    New,
    Ranging,
    Done,
}

pub struct MapIter<K, V> {
    m: Map<K, V>,
    go_iter: [usize; ITER_WORDS],
    state: IterState,
}

impl<K: Copy, V: Copy + Zero> MapIter<K, V> {
    pub fn next(&mut self) -> (bool, K, V)
    where
        K: Zero,
    {
        if self.state == IterState::Done {
            return (false, K::zero(), V::zero());
        }
        let runtime = runtime();
        let go_iter = self.go_iter.as_mut_ptr() as *mut u8;
        unsafe {
            if self.state == IterState::New {
                (runtime.iter_init)(go_iter, self.m.map_type(), self.m.m);
                self.state = IterState::Ranging;
            }
            let (key, elem) = (runtime.iter_next)(go_iter);
            if key.is_null() {
                self.state = IterState::Done;
                return (false, K::zero(), V::zero());
            }
            (true, crate::mem::read_any(key as *const K), crate::mem::read_any(elem as *const V))
        }
    }
}

pub(crate) unsafe fn entries(t: &'static crate::iface::Type, m: *mut u8) -> Vec<(*const u8, *const u8)> {
    if m.is_null() {
        return Vec::new();
    }
    let runtime = runtime();
    let mut go_iter = [0usize; ITER_WORDS];
    let go_iter = go_iter.as_mut_ptr() as *mut u8;
    unsafe {
        (runtime.iter_init)(go_iter, t.abi() as *const crate::abi::AbiType as *const MapType, m);
        std::iter::from_fn(|| Some((runtime.iter_next)(go_iter)).filter(|(key, _)| !key.is_null())).collect()
    }
}

/// The state of a range loop over a string: (ok, index, rune).
pub struct StrIter {
    s: crate::string::GoString,
    pos: usize,
}

impl StrIter {
    pub fn new(s: crate::string::GoString) -> Self {
        StrIter { s, pos: 0 }
    }
    pub fn next(&mut self) -> (bool, isize, i32) {
        let b = self.s.as_bytes();
        if self.pos >= b.len() {
            return (false, 0, 0);
        }
        let (r, n) = crate::string::decode_rune(&b[self.pos..]);
        let i = self.pos;
        self.pos += n;
        (true, i as isize, r)
    }
}

/// The length of the map whose object is at `p`; 0 for nil.
pub fn len_of_object(p: *const u8) -> isize {
    if p.is_null() {
        return 0;
    }
    unsafe { *(p as *const usize) as isize }
}
