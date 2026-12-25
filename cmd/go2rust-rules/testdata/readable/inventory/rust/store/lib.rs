// Translated from Go by go2rust.

#![allow(
    arithmetic_overflow,
    clippy::all,
    dead_code,
    nonstandard_style,
    unconditional_panic,
    unreachable_code,
    unused_braces,
    unused_imports,
    unused_mut,
    unused_parens,
    unused_variables
)]

use go_errors as errors;
use go_fmt as fmt;
use go_sort as sort;
use gort::prelude::*;

mod store_go;
pub use store_go::*;
#[path = "types.rs"]
mod __types_go;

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
gort::line_tables!["store_go.lines", "types.lines", "lib.lines",];
