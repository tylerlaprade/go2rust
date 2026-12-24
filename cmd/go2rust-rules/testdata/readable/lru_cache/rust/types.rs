// Translated from Go by go2rust.

use super::*;
use gort::prelude::*;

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
