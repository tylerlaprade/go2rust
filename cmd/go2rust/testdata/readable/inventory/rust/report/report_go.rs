// Translated from Go by go2rust.

//! Package report prints stock for people to read.

use super::*;
use go_example_com__inventory_store as store;
use go_fmt as fmt;
use go_io as io;
use go_sort as sort;
use go_strings as strings;
use gort::prelude::*;

#[repr(transparent)]
pub struct Source(pub NonEmpty);
impl Source {
    /// Lines returns what to print, in any order.
    pub fn Lines(this_: &NonEmpty) -> gort::Slice<store::Line> {
        let f_ = this_.method::<fn(gort::Receiver) -> gort::Slice<store::Line>>(0);
        f_(this_.receiver())
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Order(pub gort::Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>);

/// ByValue puts the most valuable line first.
#[inline]
pub fn ByValue(mut a: store::Line, mut b: store::Line) -> bool {
    return store::Line::Value(a) > store::Line::Value(b);
}

pub fn Write(mut w: io::Writer, mut source: Source, mut order: Order) {
    let mut lines: gort::Slice<store::Line> = Source::Lines(&source);
    sort::SliceStable(
        Iface::new(lines),
        gort::func!(move |mut i: isize, mut j: isize| -> bool {
            return order.0.get()(get!(lines[i]), get!(lines[j]));
        }),
    );
    let mut total: isize = 0isize; // in cents
    let mut totals: gort::Map<store::Kind, isize> = gort::Map::<store::Kind, isize>::new();
    for (_, mut line) in lines.range() {
        fmt::Fprintf(
            w,
            GoString::lit("%-6s %-9v %4d %8s\n"),
            args![
                line.Item.SKU,
                line.Item.Kind,
                line.Quantity,
                money(store::Line::Value(line))
            ],
        );
        total += store::Line::Value(line);
        {
            let by = store::Line::Value(line);
            totals.update(line.Item.Kind, |old| old + by)
        };
    }
    fmt::Fprintln(w, args![strings::Repeat(GoString::lit("-"), 30isize)]);
    fmt::Fprintln(w, args![GoString::lit("total"), money(total), totals]);
}

#[inline]
pub fn money(mut cents: isize) -> GoString {
    return fmt::Sprintf(
        GoString::lit("%d.%02d"),
        args![go_div(cents, 100isize), go_rem(cents, 100isize)],
    );
}
