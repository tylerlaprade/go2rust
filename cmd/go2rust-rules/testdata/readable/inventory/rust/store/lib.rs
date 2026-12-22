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
    Func<dyn Fn() -> Slice<Line> + Send + Sync>,
    Func<dyn Fn(GoString) -> error + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> GoString + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> error + Send + Sync>,
    Func<dyn Fn(Iface, Func<dyn Fn(isize, isize) -> bool + Send + Sync>) + Send + Sync>,
    Func<dyn Fn(Ptr<Store>) + Send + Sync>,
    Func<dyn Fn(Variadic<Option_>) -> Ptr<Store> + Send + Sync>,
    Func<dyn Fn(isize) -> Option_ + Send + Sync>,
    Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    Map<GoString, Ptr<Line>>,
    Ptr<Line>,
    Ptr<ShortageError>,
    Ptr<Store>,
    Slice<GoString>,
    Slice<Iface>,
    Slice<Line>,
    Slice<Option_>,
    [GoString; 3],
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_errors::init();
        go_fmt::init();
        go_sort::init();
        init_ErrNotFound();
    });
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["store_go.lines", "lib.lines",];
