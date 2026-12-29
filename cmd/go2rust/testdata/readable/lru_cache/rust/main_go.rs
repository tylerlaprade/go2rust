// Translated from Go by go2rust.

use super::*;
use go_cmp as cmp;
use go_fmt as fmt;
use go_slices as slices;
use gort::{prelude::*, Func, Map, Slice};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct node<K, V> {
    pub key: K,
    pub value: V,
    pub prev: Ptr<node<K, V>>,
    pub next: Ptr<node<K, V>>,
}

/// Cache keeps the most recently used entries, up to its capacity.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Cache<K, V> {
    pub capacity: isize,
    pub items: Map<K, Ptr<node<K, V>>>,
    pub root: node<K, V>, // root.next is the newest, root.prev the oldest
    pub onEvict: Func<dyn Fn(K, V) + Send + Sync>,
}

pub fn NewCache<K: GoValue + GoEq, V: GoValue>(
    capacity: isize,
    onEvict: Func<dyn Fn(K, V) + Send + Sync>,
) -> Ptr<Cache<K, V>> {
    let c: Ptr<Cache<K, V>> = Ptr::new(Cache::<K, V> {
        capacity,
        items: Map::<K, Ptr<node<K, V>>>::new(),
        onEvict,
        ..Zero::zero()
    });
    set!(c.root.prev = addr!(c.root));
    set!(c.root.next = addr!(c.root));
    c
}

pub trait CacheMethods<K: GoValue + GoEq, V: GoValue> {
    fn unlink(self, n: Ptr<node<K, V>>);
    fn pushFront(self, n: Ptr<node<K, V>>);
    fn Get(self, key: K) -> (V, bool);
    fn Put(self, key: K, value: V);
    fn Each(self, r#yield: Func<dyn Fn(K, V) -> bool + Send + Sync>);
}

impl<K: GoValue + GoEq, V: GoValue> CacheMethods<K, V> for Ptr<Cache<K, V>> {
    fn unlink(self, n: Ptr<node<K, V>>) {
        set!(n.prev.next = get!(n.next));
        set!(n.next.prev = get!(n.prev));
    }

    fn pushFront(self, n: Ptr<node<K, V>>) {
        let (v1, v2) = (addr!(self.root), get!(self.root.next));
        set!(n.prev = v1);
        set!(n.next = v2);
        set!(n.prev.next = n);
        set!(n.next.prev = n);
    }

    /// Get returns the value for key and marks it as just used.
    fn Get(self, key: K) -> (V, bool) {
        let (n, ok) = get!(self.items).get_ok(&key);
        if !ok {
            let zero = V::zero();
            return (zero, false);
        }
        self.unlink(n);
        self.pushFront(n);
        (get!(n.value), true)
    }

    fn Put(self, key: K, value: V) {
        {
            let (n, ok) = get!(self.items).get_ok(&key);
            if ok {
                set!(n.value = value);
                self.unlink(n);
                self.pushFront(n);
                return;
            }
        }
        // Make room before adding, so the map never exceeds the capacity.
        if get!(self.items).len() >= get!(self.capacity) {
            let oldest = get!(self.root.prev);
            self.unlink(oldest);
            get!(self.items).delete(&get!(oldest.key));
            if get!(self.onEvict) != nil() {
                get!(self.onEvict).get()(get!(oldest.key), get!(oldest.value));
            }
        }
        let n: Ptr<node<K, V>> = Ptr::new(node::<K, V> {
            key,
            value,
            ..Zero::zero()
        });
        set!(self.items[key] = n);
        self.pushFront(n);
    }

    fn Each(self, r#yield: Func<dyn Fn(K, V) -> bool + Send + Sync>) {
        {
            let mut n = get!(self.root.next);
            while n != addr!(self.root) {
                if !r#yield.get()(get!(n.key), get!(n.value)) {
                    return;
                }
                n = get!(n.next);
            }
        }
    }
}

#[repr(transparent)]
pub struct Number(pub Iface);

pub fn Sum<T: GoValue + GoEq + GoNumber>(values: Slice<T>) -> T {
    let mut total = T::zero();
    for (_, v) in values.range() {
        total = total + v;
    }
    total
}

pub fn Map<T: GoValue, U: GoValue>(
    values: Slice<T>,
    f: Func<dyn Fn(T) -> U + Send + Sync>,
) -> Slice<U> {
    let mut out: Slice<U> = Slice::<U>::make(0, values.len());
    for (_, v) in values.range() {
        out = out.append(&[f.get()(v)]);
    }
    out
}

pub fn SortedKeys<
    M: GoValue + GoUnder<Under = Map<K, V>>,
    K: GoValue + GoEq + GoOrdered,
    V: GoValue,
>(
    m: M,
) -> Slice<K> {
    let mut keys: Slice<K> = Slice::<K>::make(0, GoUnder::under(m).len());
    for (k, _) in GoUnder::under(m).range() {
        keys = keys.append(&[k]);
    }
    slices::Sort::<Slice<K>, K>(keys);
    keys
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Celsius(pub f64);

pub fn main_go() {
    let cache: Ptr<Cache<GoString, isize>> = NewCache::<GoString, isize>(
        2isize,
        gort::func!(move |key: GoString, value: isize| -> () {
            fmt::Println(args!["evicted", key, value]);
        }),
    );
    cache.Put("one".into(), 1);
    cache.Put("two".into(), 2);
    cache.Get("one".into());
    cache.Put("three".into(), 3);
    let (_, found) = cache.Get("two".into());
    fmt::Println(args!["two found:", found]);
    {
        let range_state = gort::RangeState::new();
        Func::get(&{
            let r3 = cache;
            Func::method(
                "(*main.Cache[K, V]).Each",
                move |a0_: Func<dyn Fn(GoString, isize) -> bool + Send + Sync>| -> () {
                    r3.Each(a0_)
                },
            )
        })(Func::from(move |y4: GoString, y5: isize| -> bool {
            range_state.enter();
            let key = y4;
            let value = y5;
            fmt::Println(args![key, value]);

            range_state.next()
        }));
        range_state.end();
    }
    fmt::Println(args![
        Sum::<isize>(Slice::from(vec![1isize, 2, 3,])),
        Sum::<Celsius>(Slice::from(vec![Celsius(20.5), Celsius(1.25),]))
    ]);
    fmt::Println(variadic![Iface::new(Map::<isize, GoString>(
        Slice::from(vec![1isize, 2, 3,]),
        gort::func!(move |n: isize| -> GoString {
            fmt::Sprint(args![n * n])
        })
    ))]);
    fmt::Println(variadic![Iface::new(SortedKeys::<
        Map<GoString, bool>,
        GoString,
        bool,
    >(Map::from(vec![
        (GoString::lit("b"), true),
        ("a".into(), false),
        ("c".into(), true),
    ])))]);
}
