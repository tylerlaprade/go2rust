// Translated from Go by go2rust.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_mut,
    unused_variables,
    unused_parens,
    unreachable_code,
    arithmetic_overflow,
    unconditional_panic,
    dead_code,
    unused_imports,
    clippy::all
)]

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
    {
        let value = c.project(|v_| &mut v_.root);
        c.with_mut(|v_| v_.root.prev = value)
    };
    {
        let value = c.project(|v_| &mut v_.root);
        c.with_mut(|v_| v_.root.next = value)
    };
    return c;
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn unlink(mut c: Ptr<Cache<K, V>>, mut n: Ptr<node<K, V>>) {
        {
            let t1 = n.with(|v_| v_.prev);
            let value = n.with(|v_| v_.next);
            t1.with_mut(|v_| v_.next = value);
        }
        {
            let t2 = n.with(|v_| v_.next);
            let value = n.with(|v_| v_.prev);
            t2.with_mut(|v_| v_.prev = value);
        }
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn pushFront(mut c: Ptr<Cache<K, V>>, mut n: Ptr<node<K, V>>) {
        {
            let v1 = c.project(|v_| &mut v_.root);
            let v2 = c.with(|v_| v_.root.next);
            {
                let value = v1;
                n.with_mut(|v_| v_.prev = value)
            };
            {
                let value = v2;
                n.with_mut(|v_| v_.next = value)
            };
        }
        {
            let t3 = n.with(|v_| v_.prev);
            let value = n;
            t3.with_mut(|v_| v_.next = value);
        }
        {
            let t4 = n.with(|v_| v_.next);
            let value = n;
            t4.with_mut(|v_| v_.prev = value);
        }
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    /// Get returns the value for key and marks it as just used.
    pub fn Get(mut c: Ptr<Cache<K, V>>, mut key: K) -> (V, bool) {
        let (mut n, mut ok): (Ptr<node<K, V>>, bool) = c.with(|v_| v_.items).get_ok(&key);
        if !ok {
            let mut zero: V = <V as Zero>::zero();
            return (zero, false);
        }
        Cache::unlink(c, n);
        Cache::pushFront(c, n);
        return (n.with(|v_| v_.value), true);
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn Put(mut c: Ptr<Cache<K, V>>, mut key: K, mut value: V) {
        {
            let (mut n, mut ok): (Ptr<node<K, V>>, bool) = c.with(|v_| v_.items).get_ok(&key);
            if ok {
                n.with_mut(|v_| v_.value = value);
                Cache::unlink(c, n);
                Cache::pushFront(c, n);
                return;
            }
        }
        // Make room before adding, so the map never exceeds the capacity.
        if ({
            let t1 = c.with(|v_| v_.items);
            t1
        }
        .len()
            >= c.with(|v_| v_.capacity))
        {
            let mut oldest: Ptr<node<K, V>> = c.with(|v_| v_.root.prev);
            Cache::unlink(c, oldest);
            {
                let t2 = c.with(|v_| v_.items);
                t2.delete(&oldest.with(|v_| v_.key))
            };
            if !c.with(|v_| v_.onEvict).is_nil() {
                {
                    let t5 = c.with(|v_| v_.onEvict);
                    let a3 = oldest.with(|v_| v_.key);
                    let a4 = oldest.with(|v_| v_.value);
                    t5.get()(a3, a4)
                };
            }
        }
        let mut n: Ptr<node<K, V>> = Ptr::new(node::<K, V> {
            key: key,
            value: value,
            ..Zero::zero()
        });
        {
            let t6 = c.with(|v_| v_.items);
            t6.insert(key, n)
        };
        Cache::pushFront(c, n);
    }
}

impl<K: GoValue + GoEq, V: GoValue> Cache<K, V> {
    pub fn Each(
        mut c: Ptr<Cache<K, V>>,
        mut r#yield: gort::Func<dyn Fn(K, V) -> bool + Send + Sync>,
    ) {
        {
            let mut n: Ptr<node<K, V>> = c.with(|v_| v_.root.next);
            while n != c.project(|v_| &mut v_.root) {
                if !{
                    let t3 = r#yield;
                    let a1 = n.with(|v_| v_.key);
                    let a2 = n.with(|v_| v_.value);
                    t3.get()(a1, a2)
                } {
                    return;
                }
                n = n.with(|v_| v_.next);
            }
        }
    }
}

#[repr(transparent)]
pub struct Number(pub Iface);

pub fn Sum<T: GoValue + GoEq + GoNumber>(mut values: gort::Slice<T>) -> T {
    let mut total: T = <T as Zero>::zero();
    for (k1, v2) in values.range() {
        let mut v: T = v2;
        total = (total + v);
    }
    return total;
}

pub fn Map<T: GoValue, U: GoValue>(
    mut values: gort::Slice<T>,
    mut f: gort::Func<dyn Fn(T) -> U + Send + Sync>,
) -> gort::Slice<U> {
    let mut out: gort::Slice<U> = gort::Slice::<U>::make(0isize, values.len());
    for (k1, v2) in values.range() {
        let mut v: T = v2;
        out = {
            let a3 = f.get()(v);
            out.append(&[a3])
        };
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
    for (k1, v2) in GoUnder::under(m).range() {
        let mut k: K = k1;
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
        gort::Func::from(move |mut key: GoString, mut value: isize| -> () {
            fmt::Println(Variadic(gort::Slice::from(vec![
                Iface::new(GoString::lit("evicted")),
                Iface::new(key),
                Iface::new(value),
            ])));
        }),
    );
    Cache::Put(cache, GoString::lit("one"), 1isize);
    Cache::Put(cache, GoString::lit("two"), 2isize);
    Cache::Get(cache, GoString::lit("one"));
    Cache::Put(cache, GoString::lit("three"), 3isize);
    let (_, mut found): (_, bool) = Cache::Get(cache, GoString::lit("two"));
    fmt::Println(Variadic(gort::Slice::from(vec![
        Iface::new(GoString::lit("two found:")),
        Iface::new(found),
    ])));
    {
        let range_exit = Ptr::new("");
        {
            {
                let r_ = cache;
                gort::Func::method(
                    "(*main.Cache[K, V]).Each",
                    move |a0_: gort::Func<dyn Fn(GoString, isize) -> bool + Send + Sync>| -> () {
                        Cache::Each(r_, a0_)
                    },
                )
            }
            .get()(gort::Func::from(move |y3: GoString, y4: isize| -> bool {
                if range_exit.load() != "" {
                    gort::range_continued()
                }
                let mut key: GoString = y3;
                let mut value: isize = y4;
                fmt::Println(Variadic(gort::Slice::from(vec![
                    Iface::new(key),
                    Iface::new(value),
                ])));

                true
            }));
        }
        match range_exit.load() {
            "" => {}
            "break" => range_exit.store(""),
            x_ => unreachable!("go2rust: range over a function left {x_}"),
        }
    }
    {
        let a5 = Iface::new(Sum::<isize>(gort::Slice::from(vec![
            1isize, 2isize, 3isize,
        ])));
        let a6 = Iface::new(Sum::<Celsius>(gort::Slice::from(vec![
            Celsius(20.5f64),
            Celsius(1.25f64),
        ])));
        fmt::Println(Variadic(gort::Slice::from(vec![a5, a6])))
    };
    fmt::Println(Variadic(gort::Slice::from(vec![Iface::new({
        let a7 = gort::Slice::from(vec![1isize, 2isize, 3isize]);
        let a8 = gort::Func::from(move |mut n: isize| -> GoString {
            return fmt::Sprint(Variadic(gort::Slice::from(vec![Iface::new((n * n))])));
        });
        Map::<isize, GoString>(a7, a8)
    })])));
    fmt::Println(Variadic(gort::Slice::from(vec![Iface::new(SortedKeys::<
        gort::Map<GoString, bool>,
        GoString,
        bool,
    >(
        gort::Map::from(vec![
            (GoString::lit("b"), true),
            (GoString::lit("a"), false),
            (GoString::lit("c"), true),
        ]),
    ))])));
}

go_metadata! {
    struct node<K: [GoValue + GoEq], V: [GoValue]>(|| format!("main.node[{}]", [<K as GoType>::go_type().name, <V as GoType>::go_type().name].join(",")), "main", gort::SIZE_FROM_PARTS, instance) {
        private key: K,
        private value: V,
        private prev: Ptr<node<K, V>>,
        private next: Ptr<node<K, V>>,
    }
}

go_metadata! {
    struct Cache<K: [GoValue + GoEq], V: [GoValue]>(|| format!("main.Cache[{}]", [<K as GoType>::go_type().name, <V as GoType>::go_type().name].join(",")), "main", gort::SIZE_FROM_PARTS, plain) {
        private capacity: isize,
        private items: gort::Map<K, Ptr<node<K, V>>>,
        private root: node<K, V>,
        private onEvict: gort::Func<dyn Fn(K, V) + Send + Sync>,
    }
    pointer Each(a0_: gort::Func<dyn Fn(K, V) -> bool + Send + Sync>) -> () = "Each";
    pointer Get(a0_: K) -> (V, bool) = "Get";
    pointer Put(a0_: K, a1_: V) -> () = "Put";
    pointer pushFront(a0_: Ptr<node<K, V>>) -> () = "main.pushFront";
    pointer unlink(a0_: Ptr<node<K, V>>) -> () = "main.unlink";
}

go_metadata! {
    interface Number("main.Number", "main", Iface) {
    }
}

go_metadata! {
    newtype Celsius("main.Celsius", "main", 8, comparable, Float64)
    f64, compare, order, number => gort::Parts::None;
}
