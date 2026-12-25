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

pub fn in_5_Cache_Each<K: GoValue + GoEq, V: GoValue>(lists: &mut gort::abi::TypeLists) {
    lists.describe::<gort::Func<dyn Fn(gort::Func<dyn Fn(K, V) -> bool + Send + Sync>) + Send + Sync>>();
}

pub fn in_5_Cache_Get<K: GoValue + GoEq, V: GoValue>(lists: &mut gort::abi::TypeLists) {
    lists.describe::<gort::Func<dyn Fn(K) -> (V, bool) + Send + Sync>>();
}

pub fn in_Map<T: GoValue, U: GoValue>(lists: &mut gort::abi::TypeLists) {
    lists.describe::<gort::Func<dyn Fn(T) -> U + Send + Sync>>();
    lists.describe::<gort::Slice<T>>();
    lists.describe::<gort::Slice<U>>();
}

pub fn in_NewCache<K: GoValue + GoEq, V: GoValue>(lists: &mut gort::abi::TypeLists) {
    lists.include(crate::__types_go::of_Cache::<K, V>);
}

pub fn in_SortedKeys<
    M: GoValue + GoUnder<Under = gort::Map<K, V>>,
    K: GoValue + GoEq + GoOrdered,
    V: GoValue,
>(
    lists: &mut gort::abi::TypeLists,
) {
    lists.describe::<gort::Map<K, V>>();
    lists.describe::<gort::Slice<K>>();
    lists.include(slices::__types_go::in_Sort::<gort::Slice<K>, K>);
}

pub fn in_Sum<T: GoValue + GoEq + GoNumber>(lists: &mut gort::abi::TypeLists) {
    lists.describe::<gort::Slice<T>>();
}

pub fn of_Cache<K: GoValue + GoEq, V: GoValue>(lists: &mut gort::abi::TypeLists) {
    lists.describe::<Ptr<Cache<K, V>>>();
    lists.include(crate::__types_go::in_5_Cache_Each::<K, V>);
    lists.include(crate::__types_go::in_5_Cache_Get::<K, V>);
    lists.include(crate::__types_go::of_node::<K, V>);
}

pub fn of_node<K: GoValue + GoEq, V: GoValue>(lists: &mut gort::abi::TypeLists) {
    lists.describe::<Ptr<node<K, V>>>();
}
