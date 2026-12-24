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

use go_fmt as fmt;
use go_strings as strings;
use gort::prelude::*;

mod main_go;
pub use main_go::*;
#[path = "types.rs"]
mod __types_go;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<Grid>,
    [Cell; 8],
    [[Cell; 8]; 6],
    gort::Func<dyn Fn() + Send + Sync>,
    gort::Func<dyn Fn() -> (isize, isize, bool) + Send + Sync>,
    gort::Func<dyn Fn() -> GoString + Send + Sync>,
    gort::Func<dyn Fn(Cell, isize) -> Cell + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(Grid, isize) -> (isize, isize) + Send + Sync>,
    gort::Func<dyn Fn(Rule) -> Grid + Send + Sync>,
    gort::Func<dyn Fn(Variadic<GoString>) -> Grid + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(isize, isize) -> isize + Send + Sync>,
    gort::Func<dyn Fn(u8) -> error + Send + Sync>,
    gort::Map<Grid, isize>,
    gort::Slice<GoString>,
    gort::Slice<Iface>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_fmt::init();
        go_strings::init();
        init_conway_();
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
gort::line_tables!["main_go.lines", "types.lines", "main.lines",];
