// Translated from Go by go2rust.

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
        return [
            GoString::lit("hardware"),
            GoString::lit("tool"),
            GoString::lit("supply"),
        ][go_index(self.0, 3)];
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
        return self.Item.Price * self.Quantity;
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
        return fmt::Sprintf(
            GoString::lit("%s: have %d, want %d"),
            args![get!(e.SKU), get!(e.Have), get!(e.Want)],
        );
    }
}

impl ShortageError {
    #[inline]
    pub fn Missing(mut e: Ptr<ShortageError>) -> isize {
        return get!(e.Want) - get!(e.Have);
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
    return Option(gort::func!(move |mut s: Ptr<Store>| -> () {
        set!(s.lowAt = n);
    }));
}

#[inline]
pub fn New(Variadic(mut options): Variadic<Option>) -> Ptr<Store> {
    let mut s: Ptr<Store> = Ptr::new(Store {
        lines: gort::Map::<GoString, Ptr<Line>>::new(),
        ..Zero::zero()
    });
    for (_, mut option) in options.range() {
        option.0.get()(s);
    }
    return s;
}

impl Store {
    #[inline]
    pub fn Add(mut s: Ptr<Store>, mut item: Item, mut quantity: isize) {
        {
            let (mut line, mut ok): (Ptr<Line>, bool) = get!(s.lines).get_ok(&item.SKU);
            if ok {
                set!(line.Quantity += quantity);
                return;
            }
        }
        set!(
            s.lines[item.SKU] = Ptr::new(Line {
                Item: item,
                Quantity: quantity,
            })
        );
    }
}

impl Store {
    #[inline]
    pub fn Remove(mut s: Ptr<Store>, mut sku: GoString, mut quantity: isize) -> error {
        let (mut line, mut ok): (Ptr<Line>, bool) = get!(s.lines).get_ok(&sku);
        if !ok {
            return fmt::Errorf(
                GoString::lit("remove %s: %w"),
                variadic![Iface::new(sku), ErrNotFound().load().to_any()],
            );
        }
        if get!(line.Quantity) < quantity {
            return Iface::new(Ptr::new(ShortageError {
                SKU: sku,
                Have: get!(line.Quantity),
                Want: quantity,
            }))
            .to::<error>();
        }
        // Nothing changes until the whole quantity is known to be there.
        set!(line.Quantity -= quantity);
        return <error as Zero>::zero();
    }
}

impl Store {
    /// Lines returns a copy of every line, ordered by SKU.
    #[inline]
    pub fn Lines(mut s: Ptr<Store>) -> gort::Slice<Line> {
        let lines: Ptr<gort::Slice<Line>> =
            Ptr::new(gort::Slice::<Line>::make(0isize, get!(s.lines).len()));
        for (_, mut line) in get!(s.lines).range() {
            lines.store(lines.load().append(&[line.load()]));
        }
        sort::Slice(
            Iface::new(lines.load()),
            gort::func!(move |mut i: isize, mut j: isize| -> bool {
                return get!(lines[i].Item.SKU) < get!(lines[j].Item.SKU);
            }),
        );
        return lines.load();
    }
}

impl Store {
    #[inline]
    pub fn Low(mut s: Ptr<Store>) -> gort::Slice<GoString> {
        let mut skus: gort::Slice<GoString> = <gort::Slice<GoString> as Zero>::zero();
        for (_, mut line) in Store::Lines(s).range() {
            if line.Quantity < get!(s.lowAt) {
                skus = skus.append(&[line.Item.SKU]);
            }
        }
        return skus;
    }
}
