// Translated from Go by go2rust.

//! Package store keeps track of what is in stock.

use super::*;
use go_errors as errors;
use go_fmt as fmt;
use go_sort as sort;
use gort::{prelude::*, Func, Map, Slice};

/// Kind sorts items into shelves.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Kind(pub isize);

pub const Hardware: Kind = Kind(0); // screws, nails and hinges
pub const Tool: Kind = Kind(1);
pub const Supply: Kind = Kind(2);

impl Kind {
    #[inline]
    pub fn String(self) -> GoString {
        [GoString::lit("hardware"), "tool".into(), "supply".into()][go_index(self.0, 3)]
    }
}

/// ErrNotFound means the store never held the item.
pub static ErrNotFound: Global<error> = Global::new();
pub(crate) fn init_ErrNotFound_() {
    ErrNotFound.store(errors::New("not in stock".into()));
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
    pub fn Value(self) -> isize {
        self.Item.Price * self.Quantity
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct ShortageError {
    pub SKU: GoString,
    pub Have: isize,
    pub Want: isize,
}

pub trait ShortageErrorMethods {
    fn Error(self) -> GoString;
    fn Missing(self) -> isize;
}

impl ShortageErrorMethods for Ptr<ShortageError> {
    #[inline]
    fn Error(self) -> GoString {
        fmt::Sprintf(
            "%s: have %d, want %d".into(),
            args![get!(self.SKU), get!(self.Have), get!(self.Want)],
        )
    }

    #[inline]
    fn Missing(self) -> isize {
        get!(self.Want) - get!(self.Have)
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
pub struct Option(pub Func<dyn Fn(Ptr<Store>) + Send + Sync>);

#[inline]
pub fn LowAt(n: isize) -> Option {
    Option(gort::func!(move |s: Ptr<Store>| -> () {
        set!(s.lowAt = n);
    }))
}

#[inline]
pub fn New(Variadic(options): Variadic<Option>) -> Ptr<Store> {
    let s = Ptr::new(Store {
        lines: Map::<GoString, Ptr<Line>>::new(),
        ..Zero::zero()
    });
    for (_, option) in options.range() {
        option.0.get()(s);
    }
    s
}

pub trait StoreMethods {
    fn Add(self, item: Item, quantity: isize);
    fn Remove(self, sku: GoString, quantity: isize) -> error;
    fn Lines(self) -> Slice<Line>;
    fn Low(self) -> Slice<GoString>;
}

impl StoreMethods for Ptr<Store> {
    #[inline]
    fn Add(self, item: Item, quantity: isize) {
        {
            let (line, ok) = get!(self.lines).get_ok(&item.SKU);
            if ok {
                set!(line.Quantity += quantity);
                return;
            }
        }
        set!(
            self.lines[item.SKU] = Ptr::new(Line {
                Item: item,
                Quantity: quantity,
            })
        );
    }

    #[inline]
    fn Remove(self, sku: GoString, quantity: isize) -> error {
        let (line, ok) = get!(self.lines).get_ok(&sku);
        if !ok {
            return fmt::Errorf(
                "remove %s: %w".into(),
                variadic![Iface::new(sku), ErrNotFound.load().to_any()],
            );
        }
        if get!(line.Quantity) < quantity {
            return error::of(Ptr::new(ShortageError {
                SKU: sku,
                Have: get!(line.Quantity),
                Want: quantity,
            }));
        }
        // Nothing changes until the whole quantity is known to be there.
        set!(line.Quantity -= quantity);
        nil()
    }

    /// Lines returns a copy of every line, ordered by SKU.
    #[inline]
    fn Lines(self) -> Slice<Line> {
        let lines = Ptr::new(Slice::<Line>::make(0, get!(self.lines).len()));
        for (_, line) in get!(self.lines).range() {
            lines.store(lines.load().append(&[line.load()]));
        }
        sort::Slice(
            Iface::new(lines.load()),
            gort::func!(move |i: isize, j: isize| -> bool {
                get!(lines[i].Item.SKU) < get!(lines[j].Item.SKU)
            }),
        );
        lines.load()
    }

    #[inline]
    fn Low(self) -> Slice<GoString> {
        let mut skus: Slice<GoString> = nil();
        for (_, line) in self.Lines().range() {
            if line.Quantity < get!(self.lowAt) {
                skus = skus.append(&[line.Item.SKU]);
            }
        }
        skus
    }
}
