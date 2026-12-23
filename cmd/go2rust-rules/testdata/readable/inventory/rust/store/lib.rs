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
use go_fmt as fmt;
use go_sort as sort;
use gort::prelude::*;

mod store_go;
pub use store_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<Line>,
    Ptr<ShortageError>,
    Ptr<Store>,
    [GoString; 3],
    gort::Func<dyn Fn() -> gort::Slice<Line> + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> error + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> error + Send + Sync>,
    gort::Func<dyn Fn(Iface, gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>) + Send + Sync>,
    gort::Func<dyn Fn(Ptr<Store>) + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Option>) -> Ptr<Store> + Send + Sync>,
    gort::Func<dyn Fn(isize) -> Option + Send + Sync>,
    gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    gort::Map<GoString, Ptr<Line>>,
    gort::Slice<GoString>,
    gort::Slice<Iface>,
    gort::Slice<Line>,
    gort::Slice<Option>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_errors::init();
        go_fmt::init();
        go_sort::init();
        init_ErrNotFound_();
    });
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["store_go.lines", "lib.lines",];
