//! Go maps: shared hash tables with Go's key equality.

use std::collections::HashMap;
use std::hash::Hasher;

use crate::iface::GoHash;
use crate::mem::{Gc, GoBox, Zero};

fn hash_of<K: GoHash>(k: &K) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    k.go_hash(&mut h);
    h.finish()
}

/// A map's object. Its first word is its length, which reflect's
/// maplen reads whatever the map's types (len_of_object).
#[repr(C)]
pub struct MapImpl<K, V> {
    live: usize,
    entries: Vec<Option<(K, V)>>,
    index: HashMap<u64, Vec<usize>>,
    /// Iterations in progress, which hold slots of `entries`: the map is
    /// not compacted under them.
    iters: usize,
}

impl<K: GoHash + PartialEq + Clone, V: Clone> MapImpl<K, V> {
    fn find(&self, h: u64, k: &K) -> Option<usize> {
        let ix = self.index.get(&h)?;
        ix.iter().copied().find(|&i| matches!(&self.entries[i], Some((ek, _)) if ek == k))
    }

    fn compact(&mut self) {
        let old = std::mem::take(&mut self.entries);
        self.index.clear();
        for (k, v) in old.into_iter().flatten() {
            let h = hash_of(&k);
            self.index.entry(h).or_default().push(self.entries.len());
            self.entries.push(Some((k, v)));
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
        Map { m: Some(Gc::new(GoBox(std::cell::UnsafeCell::new(MapImpl { entries: Vec::with_capacity(cap), index: HashMap::with_capacity(cap), live: 0, iters: 0 })))) }
    }

    #[inline]
    fn inner(&self) -> Option<&mut MapImpl<K, V>> {
        self.m.as_ref().map(|b| unsafe { &mut *b.0.get() })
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
            Some(i) => (m.entries[i].as_ref().unwrap().1.clone(), true),
            None => (V::zero(), false),
        }
    }

    /// `m[k] = v`. A nil map panics.
    pub fn set(&self, k: K, v: V) {
        let Some(m) = self.inner() else { crate::panic::nil_map_write() };
        let h = hash_of(&k);
        if let Some(i) = m.find(h, &k) {
            m.entries[i].as_mut().unwrap().1 = v;
            return;
        }
        m.index.entry(h).or_default().push(m.entries.len());
        m.entries.push(Some((k, v)));
        m.live += 1;
    }

    /// `delete(m, k)`.
    pub fn delete(&self, k: &K) {
        let h = hash_of(k);
        let Some(m) = self.inner() else { return };
        if let Some(i) = m.find(h, k) {
            m.entries[i] = None;
            if let Some(ix) = m.index.get_mut(&h) {
                ix.retain(|&j| j != i);
                if ix.is_empty() {
                    m.index.remove(&h);
                }
            }
            m.live -= 1;
            if m.entries.len() > 32 && m.live * 2 < m.entries.len() && m.iters == 0 {
                m.compact();
            }
        }
    }

    /// `clear(m)`.
    pub fn clear(&self) {
        if let Some(m) = self.inner() {
            m.entries.clear();
            m.index.clear();
            m.live = 0;
        }
    }

    /// The keys, in the order the map keeps them.
    pub fn keys(&self) -> Vec<K> {
        match self.inner() {
            Some(m) => m.entries.iter().flatten().map(|(k, _)| k.clone()).collect(),
            None => Vec::new(),
        }
    }

    /// Begins an iteration that reads slots by position (slot), as
    /// reflect's MapIter does: the map keeps its slots where they are
    /// until end_range. The number of slots.
    pub fn begin_range(&self) -> usize {
        match self.inner() {
            Some(m) => {
                m.iters += 1;
                m.entries.len()
            }
            None => 0,
        }
    }

    /// The entry in slot `i`, if it is still in the map.
    pub fn slot(&self, i: usize) -> Option<(K, V)>
    where
        V: Clone,
    {
        match self.inner()?.entries.get(i) {
            Some(Some((k, v))) => Some((k.clone(), v.clone())),
            _ => None,
        }
    }

    /// Ends an iteration begin_range began.
    pub fn end_range(&self) {
        if let Some(m) = self.inner() {
            m.iters -= 1;
        }
    }

    /// `for k, v := range m`: iterates over the keys present when the loop
    /// starts, skipping one deleted meanwhile, as Go allows.
    pub fn iter(&self) -> MapIter<K, V> {
        let slots = match self.inner() {
            Some(m) => {
                m.iters += 1;
                m.entries.len()
            }
            None => 0,
        };
        MapIter { m: self.clone(), slots, pos: 0 }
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
        if let Some(b) = &self.m.m {
            unsafe { (*b.0.get()).iters -= 1 }
        }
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
                if let Some(Some((k, v))) = m.entries.get(i) {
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
