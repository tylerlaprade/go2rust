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
use go_strconv as strconv;
use go_strings as strings;
use gort::prelude::*;

mod main_go;
pub use main_go::*;
#[path = "types.rs"]
mod __types_go;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<Binary>,
    Ptr<Parser>,
    Ptr<SyntaxError>,
    gort::Func<dyn Fn() + Send + Sync>,
    gort::Func<dyn Fn() -> (Node, error) + Send + Sync>,
    gort::Func<dyn Fn() -> Token + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> (Node, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> gort::Slice<Token> + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString, i32) -> bool + Send + Sync>,
    gort::Func<dyn Fn(GoString, isize) -> (f64, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString, u8) -> isize + Send + Sync>,
    gort::Func<dyn Fn(f64, u8, isize, isize) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(gort::Map<GoString, f64>) -> f64 + Send + Sync>,
    gort::Func<dyn Fn(isize) -> (Node, error) + Send + Sync>,
    gort::Map<GoString, f64>,
    gort::Map<GoString, isize>,
    gort::Slice<GoString>,
    gort::Slice<Iface>,
    gort::Slice<Token>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_fmt::init();
        go_strconv::init();
        go_strings::init();
        init_precedence_();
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
