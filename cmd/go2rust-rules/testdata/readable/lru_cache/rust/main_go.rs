// Translated from Go by go2rust.

use super::*;
use go_cmp as cmp;
use go_fmt as fmt;
use go_slices as slices;
use gort::prelude::*;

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
    pub items: gort::Map<K, Ptr<node<K, V>>>,
    pub root: node<K, V>, // root.next is the newest, root.prev the oldest
    pub onEvict: gort::Func<dyn Fn(K, V) + Send + Sync>,
}

pub fn NewCache<K: GoValue + GoEq, V: GoValue>(
    mut capacity: isize,
    mut onEvict: gort::Func<dyn Fn(K, V) + Send + Sync>,
) -> Ptr<Cache<K, V>> {
    let mut c: Ptr<Cache<K, V>> = Ptr::new(Cache::<K, V> {
        capacity: capacity,
        items: gort::Map::<K, Ptr<node<K, V>>>::new(),
        onEvict: onEvict,
        ..Zero::zero()
    });
    set!(c.root.prev = addr!(c.root));
    set!(c.root.next = addr!(c.root));
    return c;
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn unlink(mut c: Ptr<Cache<K, V>>, mut n: Ptr<node<K, V>>) {
        set!(n.prev.next = get!(n.next));
        set!(n.next.prev = get!(n.prev));
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn pushFront(mut c: Ptr<Cache<K, V>>, mut n: Ptr<node<K, V>>) {
        {
            let (v1, v2) = (addr!(c.root), get!(c.root.next));
            set!(n.prev = v1);
            set!(n.next = v2);
        }
        set!(n.prev.next = n);
        set!(n.next.prev = n);
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    /// Get returns the value for key and marks it as just used.
    pub fn Get(mut c: Ptr<Cache<K, V>>, mut key: K) -> (V, bool) {
        let (mut n, mut ok): (Ptr<node<K, V>>, bool) = get!(c.items).get_ok(&key);
        if !ok {
            let mut zero: V = <V as Zero>::zero();
            return (zero, false);
        }
        Cache::unlink(c, n);
        Cache::pushFront(c, n);
        return (get!(n.value), true);
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn Put(mut c: Ptr<Cache<K, V>>, mut key: K, mut value: V) {
        {
            let (mut n, mut ok): (Ptr<node<K, V>>, bool) = get!(c.items).get_ok(&key);
            if ok {
                set!(n.value = value);
                Cache::unlink(c, n);
                Cache::pushFront(c, n);
                return;
            }
        }
        // Make room before adding, so the map never exceeds the capacity.
        if get!(c.items).len() >= get!(c.capacity) {
            let mut oldest: Ptr<node<K, V>> = get!(c.root.prev);
            Cache::unlink(c, oldest);
            get!(c.items).delete(&get!(oldest.key));
            if !get!(c.onEvict).is_nil() {
                get!(c.onEvict).get()(get!(oldest.key), get!(oldest.value));
            }
        }
        let mut n: Ptr<node<K, V>> = Ptr::new(node::<K, V> {
            key: key,
            value: value,
            ..Zero::zero()
        });
        set!(c.items[key] = n);
        Cache::pushFront(c, n);
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn Each(
        mut c: Ptr<Cache<K, V>>,
        mut r#yield: gort::Func<dyn Fn(K, V) -> bool + Send + Sync>,
    ) {
        {
            let mut n: Ptr<node<K, V>> = get!(c.root.next);
            while n != addr!(c.root) {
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

pub fn Sum<T: GoValue + GoEq + GoNumber>(mut values: gort::Slice<T>) -> T {
    let mut total: T = <T as Zero>::zero();
    for (_, mut v) in values.range() {
        total = total + v;
    }
    return total;
}

pub fn Map<T: GoValue, U: GoValue>(
    mut values: gort::Slice<T>,
    mut f: gort::Func<dyn Fn(T) -> U + Send + Sync>,
) -> gort::Slice<U> {
    let mut out: gort::Slice<U> = gort::Slice::<U>::make(0isize, values.len());
    for (_, mut v) in values.range() {
        out = out.append(&[f.get()(v)]);
    }
    return out;
}

pub fn SortedKeys<
    M: GoValue + GoUnder<Under = gort::Map<K, V>>,
    K: GoValue + GoEq + GoOrdered,
    V: GoValue,
>(
    mut m: M,
) -> gort::Slice<K> {
    let mut keys: gort::Slice<K> = gort::Slice::<K>::make(0isize, GoUnder::under(m).len());
    for (mut k, _) in GoUnder::under(m).range() {
        keys = keys.append(&[k]);
    }
    slices::Sort::<gort::Slice<K>, K>(keys);
    return keys;
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Celsius(pub f64);

pub fn main_go() {
    let mut cache: Ptr<Cache<GoString, isize>> = NewCache::<GoString, isize>(
        2isize,
        gort::func!(move |mut key: GoString, mut value: isize| -> () {
            fmt::Println(args![GoString::lit("evicted"), key, value]);
        }),
    );
    Cache::Put(cache, GoString::lit("one"), 1isize);
    Cache::Put(cache, GoString::lit("two"), 2isize);
    Cache::Get(cache, GoString::lit("one"));
    Cache::Put(cache, GoString::lit("three"), 3isize);
    let (_, mut found): (_, bool) = Cache::Get(cache, GoString::lit("two"));
    fmt::Println(args![GoString::lit("two found:"), found]);
    {
        {
            let range_state = gort::RangeState::new();
            gort::Func::get(&{
                let r_ = cache;
                gort::method_value!(
                    r_,
                    move |a0_: gort::Func<dyn Fn(GoString, isize) -> bool + Send + Sync>| -> () {
                        Cache::Each(r_, a0_)
                    },
                    "(*main.Cache[K, V]).Each"
                )
            })(gort::Func::from(move |y3: GoString, y4: isize| -> bool {
                range_state.enter();
                let mut key: GoString = y3;
                let mut value: isize = y4;
                fmt::Println(args![key, value]);

                range_state.next()
            }));
            range_state.end();
        }
    }
    fmt::Println(args![
        Sum::<isize>(gort::Slice::from(vec![1isize, 2isize, 3isize,])),
        Sum::<Celsius>(gort::Slice::from(vec![Celsius(20.5f64), Celsius(1.25f64),]))
    ]);
    fmt::Println(variadic![Iface::new(Map::<isize, GoString>(
        gort::Slice::from(vec![1isize, 2isize, 3isize,]),
        gort::func!(move |mut n: isize| -> GoString {
            return fmt::Sprint(args![(n * n)]);
        })
    ))]);
    fmt::Println(variadic![Iface::new(SortedKeys::<
        gort::Map<GoString, bool>,
        GoString,
        bool,
    >(gort::Map::from(vec![
        (GoString::lit("b"), true),
        (GoString::lit("a"), false),
        (GoString::lit("c"), true),
    ])))]);
}
