// Translated from Go by go2rust.

use super::*;
use go_errors as errors;
use go_example_com__inventory_report as report;
use go_example_com__inventory_store as store;
use go_fmt as fmt;
use go_os as os;
use gort::prelude::*;

pub fn main_go() {
    let mut stock: Ptr<store::Store> = store::New(variadic![store::LowAt(5isize)]);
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
            fmt::Println(variadic![err.to_any()]);
        }
    }
    let mut err: error = store::Store::Remove(stock, GoString::lit("saw"), 7isize);
    let shortage: Ptr<Ptr<store::ShortageError>> = Ptr::new_zero();
    if errors::As(err, Iface::new(shortage)) {
        fmt::Println(variadic![
            err.to_any(),
            Iface::new(GoString::lit("missing")),
            Iface::new(store::ShortageError::Missing(shortage.load()))
        ]);
    }
    {
        let mut err: error = store::Store::Remove(stock, GoString::lit("nail"), 1isize);
        if errors::Is(err, store::ErrNotFound().load()) {
            fmt::Println(variadic![err.to_any()]);
        }
    }
    report::Write(
        Iface::new(os::Stdout().load()).to::<go_io::Writer>(),
        Iface::new(stock).to::<report::Source>(),
        report::Order(gort::Func::from(report::ByValue)),
    );
    fmt::Println(args![GoString::lit("low:"), store::Store::Low(stock)]);
}
