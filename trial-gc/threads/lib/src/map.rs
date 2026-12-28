use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt::{self, Display};
use std::hash::Hash;

use super::place::Place;

pub struct Map<K, V>(Option<*const Place<HashMap<K, V>>>);

unsafe impl<K: Send, V: Send> Send for Map<K, V> {}
unsafe impl<K: Send, V: Send> Sync for Map<K, V> {}

impl<K, V> Clone for Map<K, V> {
    fn clone(&self) -> Map<K, V> {
        Map(self.0)
    }
}

impl<K, V> Default for Map<K, V> {
    fn default() -> Map<K, V> {
        Map(None)
    }
}

impl<K: Hash + Eq + Clone, V: Clone + Default> Map<K, V> {
    pub fn make() -> Map<K, V> {
        Map::of([])
    }

    pub fn of(entries: impl IntoIterator<Item = (K, V)>) -> Map<K, V> {
        Map(Some(Box::leak(Box::new(Place::new(entries.into_iter().collect())))))
    }

    fn entries(&self) -> Option<&HashMap<K, V>> {
        self.0.map(|m| unsafe { &*(*m).at() })
    }

    pub fn keys(&self) -> Vec<K> {
        self.entries().into_iter().flatten().map(|(k, _)| k.clone()).collect()
    }

    pub fn share(&self) -> Map<K, V> {
        self.clone()
    }

    pub fn is_nil(&self) -> bool {
        self.0.is_none()
    }

    pub fn len(&self) -> isize {
        self.entries().map_or(0, |m| m.len() as isize)
    }

    pub fn get<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> V
    where
        K: Borrow<Q>,
    {
        self.lookup(key).0
    }

    pub fn lookup<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> (V, bool)
    where
        K: Borrow<Q>,
    {
        let found = self.entries().and_then(|m| m.get(key).cloned());
        let ok = found.is_some();
        (found.unwrap_or_default(), ok)
    }

    pub fn set(&self, key: K, value: V) {
        let m = self.0.expect("assignment to entry in nil map");
        drop(unsafe { (*(*m).at()).insert(key, value) });
    }

    pub fn delete<Q: Hash + Eq + ?Sized>(&self, key: &Q)
    where
        K: Borrow<Q>,
    {
        if let Some(m) = self.0 {
            drop(unsafe { (*(*m).at()).remove(key) });
        }
    }

    pub fn clear(&self) {
        if let Some(m) = self.0 {
            unsafe { (*m).set(HashMap::new()) };
        }
    }

    pub fn equal(&self, other: &Map<K, V>) -> bool
    where
        V: PartialEq,
    {
        self.len() == other.len()
            && self
                .entries()
                .is_none_or(|m| m.iter().all(|(k, v)| other.lookup(k) == (v.clone(), true)))
    }
}

impl<K: Hash + Eq + Clone + Ord + Display, V: Clone + Default + Display> Display for Map<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut entries: Vec<_> = self.entries().into_iter().flatten().collect();
        entries.sort_by_key(|(k, _)| *k);
        let entries: Vec<String> = entries.iter().map(|(k, v)| format!("{k}:{v}")).collect();
        write!(f, "map[{}]", entries.join(" "))
    }
}
