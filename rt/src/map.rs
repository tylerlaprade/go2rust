//! Go maps: shared hash tables with Go's key equality.

use std::hash::Hasher;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use crate::iface::GoHash;
use crate::mem::{Gc, GoBox, Zero};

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

fn hash_of<K: GoHash>(k: &K) -> u64 {
    let mut h = FastHasher::new();
    k.go_hash(&mut h);
    h.finish()
}

/// A map's object. Its first word is its length, which reflect's
/// maplen reads whatever the map's types (len_of_object).
///
/// The entries are kept in the order they were added, each with its
/// key's hash. A map of up to SMALL slots finds an entry by looking at
/// each; a larger one through an open-addressed table of their slots.
#[repr(C)]
pub struct MapImpl<K, V> {
    live: usize,
    entries: Vec<(u64, Option<(K, V)>)>,
    first_live: usize,
    /// Slots plus one, by their keys' hashes, probed in turn; EMPTY ends
    /// a probe, and TOMB is a deleted entry's cell, which a probe passes.
    /// Empty while the map has SMALL slots or fewer.
    index: Vec<u32>,
    tombs: usize,
    /// Iterations in progress, which hold slots of `entries`: the map is
    /// not compacted under them.
    iters: AtomicUsize,
}

const EMPTY: u32 = 0;
const TOMB: u32 = u32::MAX;
/// The slots a map has before it has an index.
const SMALL: usize = 8;

impl<K: GoHash + PartialEq + Clone, V: Clone> MapImpl<K, V> {
    fn new(cap: usize) -> Self {
        let mut m = MapImpl { live: 0, entries: Vec::with_capacity(cap), first_live: 0, index: Vec::new(), tombs: 0, iters: AtomicUsize::new(0) };
        if cap > SMALL {
            m.index = vec![EMPTY; (cap * 2).next_power_of_two()];
        }
        m
    }

    /// The cell of the entry with key `k` (none without an index), and
    /// its slot.
    #[inline]
    fn find_cell(&self, h: u64, k: &K) -> Option<(usize, usize)> {
        if self.index.is_empty() {
            let i = self.entries.iter().position(|(eh, e)| *eh == h && matches!(e, Some((ek, _)) if ek == k))?;
            return Some((usize::MAX, i));
        }
        let mask = self.index.len() - 1;
        let mut pos = h as usize & mask;
        loop {
            match self.index[pos] {
                EMPTY => return None,
                TOMB => {}
                c => {
                    let i = c as usize - 1;
                    if self.entries[i].0 == h && matches!(&self.entries[i].1, Some((ek, _)) if ek == k) {
                        return Some((pos, i));
                    }
                }
            }
            pos = (pos + 1) & mask;
        }
    }

    #[inline]
    fn find(&self, h: u64, k: &K) -> Option<usize> {
        self.find_cell(h, k).map(|(_, i)| i)
    }

    /// Puts slot `i`, of hash `h`, in the table, which has room.
    fn place(&mut self, h: u64, i: usize) {
        let mask = self.index.len() - 1;
        let mut pos = h as usize & mask;
        loop {
            match self.index[pos] {
                EMPTY => break,
                TOMB => {
                    self.tombs -= 1;
                    break;
                }
                _ => pos = (pos + 1) & mask,
            }
        }
        self.index[pos] = i as u32 + 1;
    }

    /// Makes room for one more entry: a map past SMALL slots gets an
    /// index, kept under three quarters full, deleted entries' cells
    /// counted.
    fn reserve(&mut self) {
        if self.index.is_empty() {
            if self.entries.len() < SMALL {
                return;
            }
        } else if (self.live + 1 + self.tombs) * 4 <= self.index.len() * 3 {
            return;
        }
        self.reindex((self.live + 1) * 2);
    }

    /// Builds the index afresh, for at least `n` cells.
    fn reindex(&mut self, n: usize) {
        self.index = vec![EMPTY; n.next_power_of_two().max(2 * SMALL)];
        self.tombs = 0;
        for i in 0..self.entries.len() {
            if self.entries[i].1.is_some() {
                let h = self.entries[i].0;
                self.place(h, i);
            }
        }
    }

    /// Adds an entry the map does not have.
    fn push(&mut self, h: u64, k: K, v: V) {
        self.tidy();
        self.reserve();
        let i = self.entries.len();
        self.entries.push((h, Some((k, v))));
        if !self.index.is_empty() {
            self.place(h, i);
        }
        self.live += 1;
    }

    fn tidy(&mut self) {
        if self.entries.len() > 32 && self.live * 2 < self.entries.len() && *self.iters.get_mut() == 0 {
            self.compact();
        }
    }

    fn skip_deleted_front(&mut self) {
        while matches!(self.entries.get(self.first_live), Some((_, None))) {
            self.first_live += 1;
        }
    }

    fn compact(&mut self) {
        self.entries.retain(|(_, e)| e.is_some());
        self.first_live = 0;
        if self.entries.len() > SMALL {
            self.reindex(self.live * 2);
        } else {
            self.index = Vec::new();
            self.tombs = 0;
        }
    }
}

/// `map[K]V`. The zero value is the nil map: a null first word.
#[repr(transparent)]
pub struct Map<K, V> {
    m: Option<Gc<GoBox<MapImpl<K, V>>>>,
}

unsafe impl<K, V> Send for Map<K, V> {}
unsafe impl<K, V> Sync for Map<K, V> {}

impl<K, V> Map<K, V> {
    #[inline]
    fn inner(&self) -> Option<&MapImpl<K, V>> {
        self.m.as_ref().map(|b| unsafe { &*b.0.get() })
    }

    /// The map's address, for print and %p; 0 for nil.
    pub fn addr(&self) -> usize {
        self.m.as_ref().map(|a| Gc::as_ptr(a) as usize).unwrap_or(0)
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
        Map { m: None }
    }
}

impl<K, V> Default for Map<K, V> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<K, V> PartialEq for Map<K, V> {
    fn eq(&self, o: &Self) -> bool {
        match (&self.m, &o.m) {
            (None, None) => true,
            (Some(a), Some(b)) => Gc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl<K: GoHash + PartialEq + Clone, V: Clone + Zero> Map<K, V> {
    /// `make(map[K]V, hint)`.
    pub fn make(hint: isize) -> Self {
        let cap = if hint > 0 { hint.min(1 << 20) as usize } else { 0 };
        Map { m: Some(Gc::new(GoBox(std::cell::UnsafeCell::new(MapImpl::new(cap))))) }
    }

    pub fn is_nil(&self) -> bool {
        self.m.is_none()
    }

    pub fn len(&self) -> isize {
        self.inner().map(|m| m.live as isize).unwrap_or(0)
    }

    /// `m[k]`, or the zero value.
    pub fn get(&self, k: &K) -> V {
        self.get2(k).0
    }

    /// `v, ok := m[k]`.
    pub fn get2(&self, k: &K) -> (V, bool) {
        // The key is hashed first: a key Go cannot hash panics even in an
        // empty or nil map, as mapaccess's mapKeyError does.
        let h = hash_of(k);
        let Some(m) = self.inner() else { return (V::zero(), false) };
        if m.live == 0 {
            return (V::zero(), false);
        }
        match m.find(h, k) {
            Some(i) => (m.entries[i].1.as_ref().unwrap().1.clone(), true),
            None => (V::zero(), false),
        }
    }

    /// `m[k] = v`. A nil map panics.
    pub fn set(&self, k: K, v: V) {
        let Some(b) = self.m else { crate::panic::nil_map_write() };
        let h = hash_of(&k);
        let m = unsafe { &mut *b.0.get() };
        if let Some(i) = m.find(h, &k) {
            m.entries[i].1.as_mut().unwrap().1 = v;
            return;
        }
        m.push(h, k, v);
    }

    /// `delete(m, k)`.
    pub fn delete(&self, k: &K) {
        let h = hash_of(k);
        let Some(b) = self.m else { return };
        let m = unsafe { &mut *b.0.get() };
        if let Some((cell, i)) = m.find_cell(h, k) {
            m.entries[i].1 = None;
            if cell != usize::MAX {
                m.index[cell] = TOMB;
                m.tombs += 1;
            }
            m.live -= 1;
            m.skip_deleted_front();
            m.tidy();
        }
    }

    /// `clear(m)`.
    pub fn clear(&self) {
        if let Some(b) = self.m {
            let m = unsafe { &mut *b.0.get() };
            m.entries.clear();
            m.first_live = 0;
            m.index = Vec::new();
            m.tombs = 0;
            m.live = 0;
        }
    }

    /// The keys, in the order the map keeps them.
    pub fn keys(&self) -> Vec<K> {
        match self.inner() {
            Some(m) => m.entries.iter().filter_map(|(_, e)| e.as_ref()).map(|(k, _)| k.clone()).collect(),
            None => Vec::new(),
        }
    }
}

impl<K, V> Map<K, V> {
    pub fn begin_range(&self) -> std::ops::Range<usize> {
        match self.inner() {
            Some(m) => {
                m.iters.fetch_add(1, Ordering::Relaxed);
                m.first_live..m.entries.len()
            }
            None => 0..0,
        }
    }

    /// The entry in slot `i`, if it is still in the map.
    pub fn slot(&self, i: usize) -> Option<(K, V)>
    where
        K: Clone,
        V: Clone,
    {
        match self.inner()?.entries.get(i) {
            Some((_, Some((k, v)))) => Some((k.clone(), v.clone())),
            _ => None,
        }
    }

    /// Ends an iteration begin_range began.
    pub fn end_range(&self) {
        if let Some(m) = self.inner() {
            m.iters.fetch_sub(1, Ordering::Relaxed);
        }
    }

    /// `for k, v := range m`: iterates over the keys present when the loop
    /// starts, skipping one deleted meanwhile, as Go allows.
    pub fn iter(&self) -> MapIter<K, V> {
        let range = self.begin_range();
        MapIter { m: self.clone(), slots: range.end, pos: range.start }
    }
}

/// The state of a range loop over a map.
/// A range over a map: the slots its entries had when it began, each
/// produced while its entry is still in the map (an entry deleted before
/// it is reached is not), with its value then. A NaN key, which no
/// lookup finds, is produced too, as Go's range produces it.
pub struct MapIter<K, V> {
    m: Map<K, V>,
    slots: usize,
    pos: usize,
}

impl<K, V> Drop for MapIter<K, V> {
    fn drop(&mut self) {
        self.m.end_range();
    }
}

impl<K: GoHash + PartialEq + Clone, V: Clone + Zero> MapIter<K, V> {
    /// The next entry: (ok, key, value).
    pub fn next(&mut self) -> (bool, K, V)
    where
        K: Zero,
    {
        if let Some(m) = self.m.inner() {
            while self.pos < self.slots {
                let i = self.pos;
                self.pos += 1;
                // clear empties the slots: the rest are past the end.
                if let Some((_, Some((k, v)))) = m.entries.get(i) {
                    return (true, k.clone(), v.clone());
                }
            }
        }
        (false, K::zero(), V::zero())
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
    // SAFETY: a map's object starts with its length (MapImpl).
    unsafe { *(p as *const usize) as isize }
}
