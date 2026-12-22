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
    pub items: Map<K, Ptr<node<K, V>>>,
    pub root: node<K, V>, // root.next is the newest, root.prev the oldest
    pub onEvict: Func<dyn Fn(K, V) + Send + Sync>,
}

pub fn NewCache<K: GoValue + GoEq, V: GoValue>(
    mut capacity: isize,
    mut onEvict: Func<dyn Fn(K, V) + Send + Sync>,
) -> Ptr<Cache<K, V>> {
    let mut c: Ptr<Cache<K, V>> = Ptr::new(Cache::<K, V> {
        capacity: capacity,
        items: Map::<K, Ptr<node<K, V>>>::new(),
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
    pub fn Each(mut c: Ptr<Cache<K, V>>, mut r#yield: Func<dyn Fn(K, V) -> bool + Send + Sync>) {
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

pub fn Sum<T: GoValue + GoEq + GoNumber>(mut values: Slice<T>) -> T {
    let mut total: T = <T as Zero>::zero();
    for (k1, v2) in values.range() {
        let mut v: T = v2;
        total = (total + v);
    }
    return total;
}

pub fn Map_<T: GoValue, U: GoValue>(
    mut values: Slice<T>,
    mut f: Func<dyn Fn(T) -> U + Send + Sync>,
) -> Slice<U> {
    let mut out: Slice<U> = Slice::<U>::make(0isize, values.len());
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
    M: GoValue + GoUnder<Under = Map<K, V>>,
    K: GoValue + GoEq + GoOrdered,
    V: GoValue,
>(
    mut m: M,
) -> Slice<K> {
    let mut keys: Slice<K> = Slice::<K>::make(0isize, GoUnder::under(m).len());
    for (k1, v2) in GoUnder::under(m).range() {
        let mut k: K = k1;
        keys = keys.append(&[k]);
    }
    slices::Sort::<Slice<K>, K>(keys);
    return keys;
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Celsius(pub f64);

pub fn main_go() {
    let mut cache: Ptr<Cache<GoString, isize>> = NewCache::<GoString, isize>(
        2isize,
        Func::from(move |mut key: GoString, mut value: isize| -> () {
            fmt::Println(Variadic(Slice::from(vec![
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
    fmt::Println(Variadic(Slice::from(vec![
        Iface::new(GoString::lit("two found:")),
        Iface::new(found),
    ])));
    {
        let range_exit = Ptr::new("");
        {
            {
                let r = cache;
                Func::method(
                    move |a0: Func<dyn Fn(GoString, isize) -> bool + Send + Sync>| -> () {
                        Cache::Each(r, a0)
                    },
                )
            }
            .get()(Func::from(move |y3: GoString, y4: isize| -> bool {
                if range_exit.load() != "" {
                    gort::range_continued()
                }
                let mut key: GoString = y3;
                let mut value: isize = y4;
                fmt::Println(Variadic(Slice::from(vec![
                    Iface::new(key),
                    Iface::new(value),
                ])));

                true
            }));
        }
        match range_exit.load() {
            "" => {}
            "break" => range_exit.store(""),
            x => unreachable!("go2rust: range over a function left {x}"),
        }
    }
    {
        let a5 = Iface::new(Sum::<isize>(Slice::from(vec![1isize, 2isize, 3isize])));
        let a6 = Iface::new(Sum::<Celsius>(Slice::from(vec![
            Celsius(20.5f64),
            Celsius(1.25f64),
        ])));
        fmt::Println(Variadic(Slice::from(vec![a5, a6])))
    };
    fmt::Println(Variadic(Slice::from(vec![Iface::new({
        let a7 = Slice::from(vec![1isize, 2isize, 3isize]);
        let a8 = Func::from(move |mut n: isize| -> GoString {
            return fmt::Sprint(Variadic(Slice::from(vec![Iface::new((n * n))])));
        });
        Map_::<isize, GoString>(a7, a8)
    })])));
    fmt::Println(Variadic(Slice::from(vec![Iface::new(SortedKeys::<
        Map<GoString, bool>,
        GoString,
        bool,
    >(Map::from(
        vec![
            (GoString::lit("b"), true),
            (GoString::lit("a"), false),
            (GoString::lit("c"), true),
        ],
    )))])));
}

go_struct!(node<K, V> { key, value, prev, next } compare { key: K, value: V, prev: Ptr<node<K, V>>, next: Ptr<node<K, V>> });
impl<K: GoValue + GoEq, V: GoValue> GoType for node<K, V> {
    fn go_type() -> &'static gort::Type {
        gort::describe_instance::<Self>(
            || {
                format!(
                    "main.node[{}]",
                    [<K as GoType>::go_type().name, <V as GoType>::go_type().name].join(",")
                )
            },
            "main",
            gort::Kind::Struct,
            gort::SIZE_FROM_PARTS,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<K>("key", std::mem::offset_of!(Self, key), false, false, ""),
                    gort::Field::new::<V>(
                        "value",
                        std::mem::offset_of!(Self, value),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<Ptr<node<K, V>>>(
                        "prev",
                        std::mem::offset_of!(Self, prev),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<Ptr<node<K, V>>>(
                        "next",
                        std::mem::offset_of!(Self, next),
                        false,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_struct!(Cache<K, V> { capacity, items, root, onEvict });
impl<K: GoValue + GoEq, V: GoValue> GoType for Cache<K, V> {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            || {
                format!(
                    "main.Cache[{}]",
                    [<K as GoType>::go_type().name, <V as GoType>::go_type().name].join(",")
                )
            },
            "main",
            gort::Kind::Struct,
            gort::SIZE_FROM_PARTS,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<isize>(
                        "capacity",
                        std::mem::offset_of!(Self, capacity),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<Map<K, Ptr<node<K, V>>>>(
                        "items",
                        std::mem::offset_of!(Self, items),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<node<K, V>>(
                        "root",
                        std::mem::offset_of!(Self, root),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<Func<dyn Fn(K, V) + Send + Sync>>(
                        "onEvict",
                        std::mem::offset_of!(Self, onEvict),
                        false,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Each",
                __Cache_ptr_Each::<K, V>
                    as fn(&gort::Val, Func<dyn Fn(K, V) -> bool + Send + Sync>) -> (),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Get",
                __Cache_ptr_Get::<K, V> as fn(&gort::Val, K) -> (V, bool),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Put",
                __Cache_ptr_Put::<K, V> as fn(&gort::Val, K, V) -> (),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "main.pushFront",
                __Cache_ptr_pushFront::<K, V> as fn(&gort::Val, Ptr<node<K, V>>) -> (),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "main.unlink",
                __Cache_ptr_unlink::<K, V> as fn(&gort::Val, Ptr<node<K, V>>) -> (),
            ),
        ]
    }
}
fn __Cache_ptr_Each<K: GoValue + GoEq, V: GoValue>(
    r: &gort::Val,
    a0: Func<dyn Fn(K, V) -> bool + Send + Sync>,
) -> () {
    Cache::Each(*r.downcast_ref::<Ptr<Cache<K, V>>>().unwrap(), a0)
}
fn __Cache_ptr_Get<K: GoValue + GoEq, V: GoValue>(r: &gort::Val, a0: K) -> (V, bool) {
    Cache::Get(*r.downcast_ref::<Ptr<Cache<K, V>>>().unwrap(), a0)
}
fn __Cache_ptr_Put<K: GoValue + GoEq, V: GoValue>(r: &gort::Val, a0: K, a1: V) -> () {
    Cache::Put(*r.downcast_ref::<Ptr<Cache<K, V>>>().unwrap(), a0, a1)
}
fn __Cache_ptr_pushFront<K: GoValue + GoEq, V: GoValue>(r: &gort::Val, a0: Ptr<node<K, V>>) -> () {
    Cache::pushFront(*r.downcast_ref::<Ptr<Cache<K, V>>>().unwrap(), a0)
}
fn __Cache_ptr_unlink<K: GoValue + GoEq, V: GoValue>(r: &gort::Val, a0: Ptr<node<K, V>>) -> () {
    Cache::unlink(*r.downcast_ref::<Ptr<Cache<K, V>>>().unwrap(), a0)
}

go_interface!(Number);
impl GoType for Number {
    fn go_type() -> &'static gort::Type {
        gort::describe_interface::<Self>("main.Number", "main", &[], || vec![])
    }
}

go_newtype!(Celsius, f64, compare, order, number);
impl GoType for Celsius {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Celsius",
            "main",
            gort::Kind::Float64,
            8,
            || vec![],
            gort::Parts::None,
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}
