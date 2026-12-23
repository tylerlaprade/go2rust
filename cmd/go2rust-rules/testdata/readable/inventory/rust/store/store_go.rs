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

//! Package store keeps track of what is in stock.

use super::*;
use go_errors as errors;
use go_fmt as fmt;
use go_sort as sort;
use gort::prelude::*;

/// Kind sorts items into shelves.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Kind(pub isize);

pub const Hardware: Kind = Kind(0isize); // screws, nails and hinges
pub const Tool: Kind = Kind(1isize);
pub const Supply: Kind = Kind(2isize);
impl Kind {
    #[inline]
    pub fn String(mut self) -> GoString {
        return {
            let t1 = [
                GoString::lit("hardware"),
                GoString::lit("tool"),
                GoString::lit("supply"),
            ];
            t1[go_index(self.0, 3)]
        };
    }
}

/// ErrNotFound means the store never held the item.
pub fn ErrNotFound() -> Ptr<error> {
    static V: std::sync::OnceLock<Ptr<error>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<error>::new_zero())
}
pub(crate) fn init_ErrNotFound_() {
    ErrNotFound().store(errors::New(GoString::lit("not in stock")));
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Item {
    pub SKU: GoString,
    pub Price: isize, // in cents
    pub Kind: Kind,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Line {
    pub Item: Item,
    pub Quantity: isize,
}

impl Line {
    #[inline]
    pub fn Value(mut self) -> isize {
        return (self.Item.Price * self.Quantity);
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct ShortageError {
    pub SKU: GoString,
    pub Have: isize,
    pub Want: isize,
}

impl ShortageError {
    #[inline]
    pub fn Error(mut e: Ptr<ShortageError>) -> GoString {
        return {
            let a1 = Iface::new(e.with(|v_| v_.SKU));
            let a2 = Iface::new(e.with(|v_| v_.Have));
            let a3 = Iface::new(e.with(|v_| v_.Want));
            fmt::Sprintf(
                GoString::lit("%s: have %d, want %d"),
                Variadic(gort::Slice::from(vec![a1, a2, a3])),
            )
        };
    }
}

impl ShortageError {
    #[inline]
    pub fn Missing(mut e: Ptr<ShortageError>) -> isize {
        return (e.with(|v_| v_.Want) - e.with(|v_| v_.Have));
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Store {
    pub lines: gort::Map<GoString, Ptr<Line>>,
    pub lowAt: isize,
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Option(pub gort::Func<dyn Fn(Ptr<Store>) + Send + Sync>);

#[inline]
pub fn LowAt(mut n: isize) -> Option {
    return Option(gort::Func::from(move |mut s: Ptr<Store>| -> () {
        s.with_mut(|v_| v_.lowAt = n);
    }));
}

#[inline]
pub fn New(Variadic(mut options): Variadic<Option>) -> Ptr<Store> {
    let mut s: Ptr<Store> = Ptr::new(Store {
        lines: gort::Map::<GoString, Ptr<Line>>::new(),
        ..Zero::zero()
    });
    for (k1, v2) in options.range() {
        let mut option: Option = v2;
        option.0.get()(s);
    }
    return s;
}

impl Store {
    #[inline]
    pub fn Add(mut s: Ptr<Store>, mut item: Item, mut quantity: isize) {
        {
            let (mut line, mut ok): (Ptr<Line>, bool) = s.with(|v_| v_.lines).get_ok(&item.SKU);
            if ok {
                {
                    let value = (line.with(|v_| v_.Quantity) + quantity);
                    line.with_mut(|v_| v_.Quantity = value);
                }
                return;
            }
        }
        {
            let t1 = s.with(|v_| v_.lines);
            t1.insert(
                item.SKU,
                Ptr::new(Line {
                    Item: item,
                    Quantity: quantity,
                }),
            )
        };
    }
}

impl Store {
    #[inline]
    pub fn Remove(mut s: Ptr<Store>, mut sku: GoString, mut quantity: isize) -> error {
        let (mut line, mut ok): (Ptr<Line>, bool) = s.with(|v_| v_.lines).get_ok(&sku);
        if !ok {
            return fmt::Errorf(
                GoString::lit("remove %s: %w"),
                Variadic(gort::Slice::from(vec![
                    Iface::new(sku),
                    ErrNotFound().load().to_any(),
                ])),
            );
        }
        if line.with(|v_| v_.Quantity) < quantity {
            return Iface::new(Ptr::new(ShortageError {
                SKU: sku,
                Have: line.with(|v_| v_.Quantity),
                Want: quantity,
            }))
            .to::<error>();
        }
        // Nothing changes until the whole quantity is known to be there.
        {
            let value = (line.with(|v_| v_.Quantity) - quantity);
            line.with_mut(|v_| v_.Quantity = value);
        }
        return <error as Zero>::zero();
    }
}

impl Store {
    /// Lines returns a copy of every line, ordered by SKU.
    #[inline]
    pub fn Lines(mut s: Ptr<Store>) -> gort::Slice<Line> {
        let lines: Ptr<gort::Slice<Line>> = Ptr::new(gort::Slice::<Line>::make(
            0isize,
            {
                let t1 = s.with(|v_| v_.lines);
                t1
            }
            .len(),
        ));
        for (k2, v3) in s.with(|v_| v_.lines).range() {
            let mut line: Ptr<Line> = v3;
            lines.store({
                let t4 = lines.load();
                let a5 = line.load();
                t4.append(&[a5])
            });
        }
        {
            let a6 = Iface::new(lines.load());
            let a11 = gort::Func::from(move |mut i: isize, mut j: isize| -> bool {
                return ({
                    let t7 = lines.load();
                    let t8 = i;
                    t7.elem_ptr(t8).with(|v_| v_.Item.SKU)
                } < {
                    let t9 = lines.load();
                    let t10 = j;
                    t9.elem_ptr(t10).with(|v_| v_.Item.SKU)
                });
            });
            sort::Slice(a6, a11)
        };
        return lines.load();
    }
}

impl Store {
    #[inline]
    pub fn Low(mut s: Ptr<Store>) -> gort::Slice<GoString> {
        let mut skus: gort::Slice<GoString> = <gort::Slice<GoString> as Zero>::zero();
        for (k1, v2) in Store::Lines(s).range() {
            let mut line: Line = v2;
            if line.Quantity < s.with(|v_| v_.lowAt) {
                skus = skus.append(&[line.Item.SKU]);
            }
        }
        return skus;
    }
}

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
