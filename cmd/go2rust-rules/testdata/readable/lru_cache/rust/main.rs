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

use go_cmp as cmp;
use go_fmt as fmt;
use go_slices as slices;
use gort::prelude::*;

mod main_go;
pub use main_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<Cache<GoString, isize>>,
    Ptr<node<GoString, isize>>,
    gort::Func<dyn Fn() + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> (isize, bool) + Send + Sync>,
    gort::Func<dyn Fn(GoString, isize) + Send + Sync>,
    gort::Func<dyn Fn(GoString, isize) -> bool + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Iface>) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(gort::Func<dyn Fn(GoString, isize) -> bool + Send + Sync>) + Send + Sync>,
    gort::Func<dyn Fn(gort::Map<GoString, bool>) -> gort::Slice<GoString> + Send + Sync>,
    gort::Func<dyn Fn(gort::Slice<Celsius>) -> Celsius + Send + Sync>,
    gort::Func<dyn Fn(gort::Slice<isize>) -> isize + Send + Sync>,
    gort::Func<dyn Fn(gort::Slice<isize>, gort::Func<dyn Fn(isize) -> GoString + Send + Sync>) -> gort::Slice<GoString> + Send + Sync>,
    gort::Func<dyn Fn(isize) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(isize, gort::Func<dyn Fn(GoString, isize) + Send + Sync>) -> Ptr<Cache<GoString, isize>> + Send + Sync>,
    gort::Map<GoString, Ptr<node<GoString, isize>>>,
    gort::Map<GoString, bool>,
    gort::Slice<Celsius>,
    gort::Slice<GoString>,
    gort::Slice<Iface>,
    gort::Slice<isize>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_cmp::init();
        go_fmt::init();
        go_slices::init();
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
