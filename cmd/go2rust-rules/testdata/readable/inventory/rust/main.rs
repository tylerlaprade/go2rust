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
    unused_braces,
    clippy::all
)]

use go_errors as errors;
use go_example_com_inventory_report as report;
use go_example_com_inventory_store as store;
use go_fmt as fmt;
use go_os as os;
use gort::prelude::*;

mod main_go;
pub use main_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Func<dyn Fn() + Send + Sync>,
    Func<dyn Fn() -> Slice<GoString> + Send + Sync>,
    Func<dyn Fn() -> isize + Send + Sync>,
    Func<dyn Fn(GoString, isize) -> error + Send + Sync>,
    Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    Func<dyn Fn(Variadic<store::Option_>) -> Ptr<store::Store> + Send + Sync>,
    Func<dyn Fn(error, Iface) -> bool + Send + Sync>,
    Func<dyn Fn(error, error) -> bool + Send + Sync>,
    Func<dyn Fn(go_io::Writer, report::Source, report::Order) + Send + Sync>,
    Func<dyn Fn(isize) -> store::Option_ + Send + Sync>,
    Func<dyn Fn(store::Item, isize) + Send + Sync>,
    Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>,
    Ptr<Ptr<store::ShortageError>>,
    Ptr<os::File>,
    Ptr<store::ShortageError>,
    Ptr<store::Store>,
    Slice<GoString>,
    Slice<Iface>,
    Slice<store::Option_>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_errors::init();
        go_example_com_inventory_report::init();
        go_example_com_inventory_store::init();
        go_fmt::init();
        go_os::init();
    });
}

fn main() {
    gort::run_main(|| {
        init();
        main_go();
    })
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["main_go.lines", "main.lines",];
