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
    pub fn Lines(this: &NonEmpty) -> Slice<store::Line> {
        let f = this.method::<fn(&gort::Val) -> Slice<store::Line>>(0);
        f(this.val())
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Order(pub Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>);

/// ByValue puts the most valuable line first.
pub fn ByValue(mut a: store::Line, mut b: store::Line) -> bool {
    return (store::Line::Value(a) > store::Line::Value(b));
}

pub fn Write(mut w: io::Writer, mut source: Source, mut order: Order) {
    let mut lines: Slice<store::Line> = Source::Lines(&source);
    sort::SliceStable(
        Iface::new(lines),
        Func::from(move |mut i: isize, mut j: isize| -> bool {
            return {
                let a1 = lines.get(i);
                let a2 = lines.get(j);
                order.0.get()(a1, a2)
            };
        }),
    );
    let mut total: isize = 0isize; // in cents
    let mut totals: Map<store::Kind, isize> = Map::<store::Kind, isize>::new();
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
                Variadic(Slice::from(vec![a5, a6, a7, a8])),
            )
        };
        total = (total + store::Line::Value(line));
        let mut value1: isize = store::Line::Value(line);
        {
            let value = (totals.get(&line.Item.Kind) + value1);
            totals.insert(line.Item.Kind, value)
        };
    }
    fmt::Fprintln(
        w,
        Variadic(Slice::from(vec![Iface::new(strings::Repeat(
            GoString::lit("-"),
            30isize,
        ))])),
    );
    fmt::Fprintln(
        w,
        Variadic(Slice::from(vec![
            Iface::new(GoString::lit("total")),
            Iface::new(money(total)),
            Iface::new(totals),
        ])),
    );
}

pub fn money(mut cents: isize) -> GoString {
    return {
        let a1 = Iface::new(go_div(cents, 100isize));
        let a2 = Iface::new(go_rem(cents, 100isize));
        fmt::Sprintf(
            GoString::lit("%d.%02d"),
            Variadic(Slice::from(vec![a1, a2])),
        )
    };
}

go_interface!(Source: NonEmpty);
impl GoType for Source {
    fn go_type() -> &'static gort::Type {
        gort::describe_interface::<Self>(
            "report.Source",
            "example.com/inventory/report",
            &["Lines() []example.com/inventory/store.Line"],
            || vec![<Func<dyn Fn() -> Slice<store::Line> + Send + Sync> as GoType>::go_type],
        )
    }
}

go_newtype!(
    Order,
    Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>
);
impl GoType for Order {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "report.Order",
            "example.com/inventory/report",
            gort::Kind::Func,
            8,
            || vec![],
            gort::Parts::func::<Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>>(),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}
