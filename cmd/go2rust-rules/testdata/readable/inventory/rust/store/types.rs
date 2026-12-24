// Translated from Go by go2rust.

use super::*;
use gort::prelude::*;

go_metadata! {
    newtype Kind("store.Kind", "example.com/inventory/store", 8, comparable, Int)
    isize, compare, order, number, integer => gort::Parts::None;
    value String() -> GoString = "String() string";
}

go_metadata! {
    struct Item("store.Item", "example.com/inventory/store", 32, comparable) {
        exported SKU: GoString,
        exported Price: isize,
        exported Kind: Kind,
    }
}

go_metadata! {
    struct Line("store.Line", "example.com/inventory/store", 40, comparable) {
        exported [embedded] Item: Item,
        exported Quantity: isize,
    }
    value Value() -> isize = "Value() int";
}

go_metadata! {
    struct ShortageError("store.ShortageError", "example.com/inventory/store", 32, comparable) {
        exported SKU: GoString,
        exported Have: isize,
        exported Want: isize,
    }
    pointer Error() -> GoString = "Error() string";
    pointer Missing() -> isize = "Missing() int";
}

go_metadata! {
    struct Store("store.Store", "example.com/inventory/store", 16, plain) {
        private lines: gort::Map<GoString, Ptr<Line>>,
        private lowAt: isize,
    }
    pointer Add(a0_: Item, a1_: isize) -> () = "Add(example.com/inventory/store.Item, int)";
    pointer Lines() -> gort::Slice<Line> = "Lines() []example.com/inventory/store.Line";
    pointer Low() -> gort::Slice<GoString> = "Low() []string";
    pointer Remove(a0_: GoString, a1_: isize) -> error = "Remove(string, int) error";
}

go_metadata! {
    newtype Option("store.Option", "example.com/inventory/store", 8, plain, Func)
    gort::Func<dyn Fn(Ptr<Store>) + Send + Sync> => gort::Parts::func::<gort::Func<dyn Fn(Ptr<Store>) + Send + Sync>>();
}
