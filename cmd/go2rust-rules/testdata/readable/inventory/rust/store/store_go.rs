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
    pub fn String_(mut self) -> GoString {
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
pub(crate) fn init_ErrNotFound() {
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
    pub fn Error(mut e: Ptr<ShortageError>) -> GoString {
        return {
            let a1 = Iface::new(e.with(|v_| v_.SKU));
            let a2 = Iface::new(e.with(|v_| v_.Have));
            let a3 = Iface::new(e.with(|v_| v_.Want));
            fmt::Sprintf(
                GoString::lit("%s: have %d, want %d"),
                Variadic(Slice::from(vec![a1, a2, a3])),
            )
        };
    }
}

impl ShortageError {
    pub fn Missing(mut e: Ptr<ShortageError>) -> isize {
        return (e.with(|v_| v_.Want) - e.with(|v_| v_.Have));
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Store {
    pub lines: Map<GoString, Ptr<Line>>,
    pub lowAt: isize,
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Option_(pub Func<dyn Fn(Ptr<Store>) + Send + Sync>);

pub fn LowAt(mut n: isize) -> Option_ {
    return Option_(Func::from(move |mut s: Ptr<Store>| -> () {
        s.with_mut(|v_| v_.lowAt = n);
    }));
}

pub fn New(Variadic(mut options): Variadic<Option_>) -> Ptr<Store> {
    let mut s: Ptr<Store> = Ptr::new(Store {
        lines: Map::<GoString, Ptr<Line>>::new(),
        ..Zero::zero()
    });
    for (k1, v2) in options.range() {
        let mut option: Option_ = v2;
        option.0.get()(s);
    }
    return s;
}

impl Store {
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
    pub fn Remove(mut s: Ptr<Store>, mut sku: GoString, mut quantity: isize) -> error {
        let (mut line, mut ok): (Ptr<Line>, bool) = s.with(|v_| v_.lines).get_ok(&sku);
        if !ok {
            return fmt::Errorf(
                GoString::lit("remove %s: %w"),
                Variadic(Slice::from(vec![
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
    pub fn Lines(mut s: Ptr<Store>) -> Slice<Line> {
        let lines: Ptr<Slice<Line>> = Ptr::new(Slice::<Line>::make(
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
            let a11 = Func::from(move |mut i: isize, mut j: isize| -> bool {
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
            sort::Slice_(a6, a11)
        };
        return lines.load();
    }
}

impl Store {
    pub fn Low(mut s: Ptr<Store>) -> Slice<GoString> {
        let mut skus: Slice<GoString> = <Slice<GoString> as Zero>::zero();
        for (k1, v2) in Store::Lines(s).range() {
            let mut line: Line = v2;
            if line.Quantity < s.with(|v_| v_.lowAt) {
                skus = skus.append(&[line.Item.SKU]);
            }
        }
        return skus;
    }
}

go_newtype!(Kind, isize, compare, order, number, integer);
impl GoType for Kind {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "store.Kind",
            "example.com/inventory/store",
            gort::Kind::Int,
            8,
            || {
                vec![gort::Method::of::<Self, _>(
                    "String() string",
                    __Kind_String as fn(&gort::Val) -> GoString,
                )]
            },
            gort::Parts::None,
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![gort::Method::of::<Ptr<Self>, _>(
            "String() string",
            __Kind_ptr_String as fn(&gort::Val) -> GoString,
        )]
    }
}
fn __Kind_String(r: &gort::Val) -> GoString {
    Kind::String_(*r.downcast_ref::<Kind>().unwrap())
}
fn __Kind_ptr_String(r: &gort::Val) -> GoString {
    Kind::String_(
        (*r.downcast_ref::<Ptr<Kind>>().unwrap())
            .load_receiver("example.com/inventory/store.Kind.String", "Kind"),
    )
}

go_struct!(Item { SKU, Price, Kind } compare { SKU: GoString, Price: isize, Kind: Kind });
impl GoType for Item {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "store.Item",
            "example.com/inventory/store",
            gort::Kind::Struct,
            32,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "SKU",
                        std::mem::offset_of!(Self, SKU),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "Price",
                        std::mem::offset_of!(Self, Price),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<Kind>(
                        "Kind",
                        std::mem::offset_of!(Self, Kind),
                        true,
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

go_struct!(Line { Item, Quantity } compare { Item: Item, Quantity: isize });
impl GoType for Line {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "store.Line",
            "example.com/inventory/store",
            gort::Kind::Struct,
            40,
            || {
                vec![gort::Method::of::<Self, _>(
                    "Value() int",
                    __Line_Value as fn(&gort::Val) -> isize,
                )]
            },
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Item>(
                        "Item",
                        std::mem::offset_of!(Self, Item),
                        true,
                        true,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "Quantity",
                        std::mem::offset_of!(Self, Quantity),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![gort::Method::of::<Ptr<Self>, _>(
            "Value() int",
            __Line_ptr_Value as fn(&gort::Val) -> isize,
        )]
    }
}
fn __Line_Value(r: &gort::Val) -> isize {
    Line::Value(*r.downcast_ref::<Line>().unwrap())
}
fn __Line_ptr_Value(r: &gort::Val) -> isize {
    Line::Value(
        (*r.downcast_ref::<Ptr<Line>>().unwrap())
            .load_receiver("example.com/inventory/store.Line.Value", "Line"),
    )
}

go_struct!(ShortageError { SKU, Have, Want } compare { SKU: GoString, Have: isize, Want: isize });
impl GoType for ShortageError {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "store.ShortageError",
            "example.com/inventory/store",
            gort::Kind::Struct,
            32,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "SKU",
                        std::mem::offset_of!(Self, SKU),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "Have",
                        std::mem::offset_of!(Self, Have),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "Want",
                        std::mem::offset_of!(Self, Want),
                        true,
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
                "Error() string",
                __ShortageError_ptr_Error as fn(&gort::Val) -> GoString,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Missing() int",
                __ShortageError_ptr_Missing as fn(&gort::Val) -> isize,
            ),
        ]
    }
}
fn __ShortageError_ptr_Error(r: &gort::Val) -> GoString {
    ShortageError::Error(*r.downcast_ref::<Ptr<ShortageError>>().unwrap())
}
fn __ShortageError_ptr_Missing(r: &gort::Val) -> isize {
    ShortageError::Missing(*r.downcast_ref::<Ptr<ShortageError>>().unwrap())
}

go_struct!(Store { lines, lowAt });
impl GoType for Store {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "store.Store",
            "example.com/inventory/store",
            gort::Kind::Struct,
            16,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<Map<GoString, Ptr<Line>>>(
                        "lines",
                        std::mem::offset_of!(Self, lines),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "lowAt",
                        std::mem::offset_of!(Self, lowAt),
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
                "Add(example.com/inventory/store.Item, int)",
                __Store_ptr_Add as fn(&gort::Val, Item, isize) -> (),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Lines() []example.com/inventory/store.Line",
                __Store_ptr_Lines as fn(&gort::Val) -> Slice<Line>,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Low() []string",
                __Store_ptr_Low as fn(&gort::Val) -> Slice<GoString>,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Remove(string, int) error",
                __Store_ptr_Remove as fn(&gort::Val, GoString, isize) -> error,
            ),
        ]
    }
}
fn __Store_ptr_Add(r: &gort::Val, a0: Item, a1: isize) -> () {
    Store::Add(*r.downcast_ref::<Ptr<Store>>().unwrap(), a0, a1)
}
fn __Store_ptr_Lines(r: &gort::Val) -> Slice<Line> {
    Store::Lines(*r.downcast_ref::<Ptr<Store>>().unwrap())
}
fn __Store_ptr_Low(r: &gort::Val) -> Slice<GoString> {
    Store::Low(*r.downcast_ref::<Ptr<Store>>().unwrap())
}
fn __Store_ptr_Remove(r: &gort::Val, a0: GoString, a1: isize) -> error {
    Store::Remove(*r.downcast_ref::<Ptr<Store>>().unwrap(), a0, a1)
}

go_newtype!(Option_, Func<dyn Fn(Ptr<Store>) + Send + Sync>);
impl GoType for Option_ {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "store.Option",
            "example.com/inventory/store",
            gort::Kind::Func,
            8,
            || vec![],
            gort::Parts::func::<Func<dyn Fn(Ptr<Store>) + Send + Sync>>(),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}
