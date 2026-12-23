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

use super::*;
use go_errors as errors;
use go_example_com_inventory_report as report;
use go_example_com_inventory_store as store;
use go_fmt as fmt;
use go_os as os;
use gort::prelude::*;

pub fn main_go() {
    let mut stock: Ptr<store::Store> =
        store::New(Variadic(gort::Slice::from(vec![store::LowAt(5isize)])));
    store::Store::Add(
        stock,
        store::Item {
            SKU: GoString::lit("bolt"),
            Price: 25isize,
            Kind: store::Hardware,
        },
        100isize,
    );
    store::Store::Add(
        stock,
        store::Item {
            SKU: GoString::lit("saw"),
            Price: 1999isize,
            Kind: store::Tool,
        },
        4isize,
    );
    store::Store::Add(
        stock,
        store::Item {
            SKU: GoString::lit("glue"),
            Price: 450isize,
            Kind: store::Supply,
        },
        12isize,
    );
    {
        let mut err: error = store::Store::Remove(stock, GoString::lit("glue"), 9isize);
        if !err.is_nil() {
            fmt::Println(Variadic(gort::Slice::from(vec![err.to_any()])));
        }
    }
    let mut err: error = store::Store::Remove(stock, GoString::lit("saw"), 7isize);
    let shortage: Ptr<Ptr<store::ShortageError>> = Ptr::new_zero();
    if errors::As(err, Iface::new(shortage)) {
        fmt::Println(Variadic(gort::Slice::from(vec![
            err.to_any(),
            Iface::new(GoString::lit("missing")),
            Iface::new({
                let t1 = shortage.load();
                store::ShortageError::Missing(t1)
            }),
        ])));
    }
    {
        let mut err: error = store::Store::Remove(stock, GoString::lit("nail"), 1isize);
        if errors::Is(err, store::ErrNotFound().load()) {
            fmt::Println(Variadic(gort::Slice::from(vec![err.to_any()])));
        }
    }
    {
        let a2 = Iface::new(os::Stdout().load()).to::<go_io::Writer>();
        let a3 = report::Order(gort::Func::from(report::ByValue));
        report::Write(a2, Iface::new(stock).to::<report::Source>(), a3)
    };
    fmt::Println(Variadic(gort::Slice::from(vec![
        Iface::new(GoString::lit("low:")),
        Iface::new(store::Store::Low(stock)),
    ])));
}
