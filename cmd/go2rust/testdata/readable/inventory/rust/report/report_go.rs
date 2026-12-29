// Translated from Go by go2rust.

//! Package report prints stock for people to read.

use super::*;
use go_example_com__inventory_store as store;
use go_fmt as fmt;
use go_io as io;
use go_sort as sort;
use go_strings as strings;
use gort::{prelude::*, Func, Map, Slice};

#[repr(transparent)]
pub struct Source(pub NonEmpty);
impl Source {
    /// Lines returns what to print, in any order.
    pub fn Lines(&self) -> Slice<store::Line> {
        let f_ = self.0.method::<fn(gort::Receiver) -> Slice<store::Line>>(0);
        f_(self.0.receiver())
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Order(pub Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>);

/// ByValue puts the most valuable line first.
#[inline]
pub fn ByValue(a: store::Line, b: store::Line) -> bool {
    a.Value() > b.Value()
}

pub fn Write(w: io::Writer, source: Source, order: Order) {
    let lines = source.Lines();
    sort::SliceStable(
        Iface::new(lines),
        gort::func!(move |i: isize, j: isize| -> bool {
            order.0.get()(get!(lines[i]), get!(lines[j]))
        }),
    );
    let mut total: isize = 0; // in cents
    let totals: Map<store::Kind, isize> = Map::<store::Kind, isize>::new();
    for (_, line) in lines.range() {
        fmt::Fprintf(
            w,
            "%-6s %-9v %4d %8s\n".into(),
            args![
                line.Item.SKU,
                line.Item.Kind,
                line.Quantity,
                money(line.Value())
            ],
        );
        total += line.Value();
        let by = line.Value();
        totals.update(line.Item.Kind, |old| old + by);
    }
    fmt::Fprintln(w, args![strings::Repeat("-".into(), 30)]);
    fmt::Fprintln(w, args!["total", money(total), totals]);
}

#[inline]
pub fn money(cents: isize) -> GoString {
    fmt::Sprintf("%d.%02d".into(), args![cents / 100, cents % 100])
}
