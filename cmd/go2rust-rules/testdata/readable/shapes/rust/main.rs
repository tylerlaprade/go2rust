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

use go_fmt as fmt;
use go_math as math;
use go_sort as sort;
use gort::prelude::*;

mod main_go;
pub use main_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<Square>,
    gort::Func<dyn Fn() + Send + Sync>,
    gort::Func<dyn Fn() -> GoString + Send + Sync>,
    gort::Func<dyn Fn() -> f64 + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString, f64) -> Ptr<Square> + Send + Sync>,
    gort::Func<dyn Fn(Iface, gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>) + Send + Sync>,
    gort::Func<dyn Fn(Shape) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Shape>) -> (Shape, f64) + Send + Sync>,
    gort::Func<dyn Fn(f64) + Send + Sync>,
    gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    gort::Slice<Iface>,
    gort::Slice<Shape>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_fmt::init();
        go_math::init();
        go_sort::init();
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
