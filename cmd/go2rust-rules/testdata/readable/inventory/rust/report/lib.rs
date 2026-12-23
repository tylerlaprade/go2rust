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

use go_example_com_inventory_store as store;
use go_fmt as fmt;
use go_io as io;
use go_sort as sort;
use go_strings as strings;
use gort::prelude::*;

mod report_go;
pub use report_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    gort::Func<dyn Fn() -> gort::Slice<store::Line> + Send + Sync>,
    gort::Func<dyn Fn() -> isize + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString, isize) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(Iface, gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>) + Send + Sync>,
    gort::Func<dyn Fn(io::Writer, GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(io::Writer, Source, Order) + Send + Sync>,
    gort::Func<dyn Fn(io::Writer, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(isize) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    gort::Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>,
    gort::Map<store::Kind, isize>,
    gort::Slice<Iface>,
    gort::Slice<store::Line>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_example_com_inventory_store::init();
        go_fmt::init();
        go_io::init();
        go_sort::init();
        go_strings::init();
    });
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["report_go.lines", "lib.lines",];
