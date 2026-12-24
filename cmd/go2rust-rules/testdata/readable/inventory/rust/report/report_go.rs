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

//! Package report prints stock for people to read.

use super::*;
use go_example_com_inventory_store as store;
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
        let f_ = this_.method::<fn(&gort::Val) -> gort::Slice<store::Line>>(0);
        f_(this_.val())
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Order(pub gort::Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>);

/// ByValue puts the most valuable line first.
#[inline]
pub fn ByValue(mut a: store::Line, mut b: store::Line) -> bool {
    return (store::Line::Value(a) > store::Line::Value(b));
}

pub fn Write(mut w: io::Writer, mut source: Source, mut order: Order) {
    let mut lines: gort::Slice<store::Line> = Source::Lines(&source);
    sort::SliceStable(
        Iface::new(lines),
        gort::Func::from(move |mut i: isize, mut j: isize| -> bool {
            return {
                let a1 = lines.get(i);
                let a2 = lines.get(j);
                order.0.get()(a1, a2)
            };
        }),
    );
    let mut total: isize = 0isize; // in cents
    let mut totals: gort::Map<store::Kind, isize> = gort::Map::<store::Kind, isize>::new();
    for (k3, v4) in lines.range() {
        let mut line: store::Line = v4;
        {
            let a5 = Iface::new(line.Item.SKU);
            let a6 = Iface::new(line.Item.Kind);
            let a7 = Iface::new(line.Quantity);
            let a8 = Iface::new(money(store::Line::Value(line)));
            fmt::Fprintf(
                w,
                GoString::lit("%-6s %-9v %4d %8s\n"),
                Variadic(gort::Slice::from(vec![a5, a6, a7, a8])),
            )
        };
        total = (total + store::Line::Value(line));
        {
            let by = store::Line::Value(line);
            totals.update(line.Item.Kind, |old| (old + by))
        };
    }
    fmt::Fprintln(
        w,
        Variadic(gort::Slice::from(vec![Iface::new(strings::Repeat(
            GoString::lit("-"),
            30isize,
        ))])),
    );
    fmt::Fprintln(
        w,
        Variadic(gort::Slice::from(vec![
            Iface::new(GoString::lit("total")),
            Iface::new(money(total)),
            Iface::new(totals),
        ])),
    );
}

#[inline]
pub fn money(mut cents: isize) -> GoString {
    return {
        let a1 = Iface::new(go_div(cents, 100isize));
        let a2 = Iface::new(go_rem_by::<100, _>(cents));
        fmt::Sprintf(
            GoString::lit("%d.%02d"),
            Variadic(gort::Slice::from(vec![a1, a2])),
        )
    };
}

go_metadata! {
    interface Source("report.Source", "example.com/inventory/report", NonEmpty) {
        "Lines() []example.com/inventory/store.Line" => gort::Func<dyn Fn() -> gort::Slice<store::Line> + Send + Sync>,
    }
}

go_metadata! {
    newtype Order("report.Order", "example.com/inventory/report", 8, plain, Func)
    gort::Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync> => gort::Parts::func::<gort::Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>>();
}
