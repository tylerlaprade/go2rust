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

use go_cmp as cmp;
use go_fmt as fmt;
use go_slices as slices;
use gort::{prelude::*, Func, Map, Slice};

mod main_go;
pub use main_go::*;
#[path = "types.rs"]
pub mod __types_go;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Func<dyn Fn(Func<dyn Fn(GoString, isize) -> bool + Send + Sync>) + Send + Sync>,
    Func<dyn Fn(isize) -> GoString + Send + Sync>,
    Map<GoString, bool>,
    Slice<Celsius>,
    Slice<GoString>,
    Slice<isize>,
];

gort::type_lists![
    crate::__types_go::in_Map::<isize, GoString>,
    crate::__types_go::in_NewCache::<GoString, isize>,
    crate::__types_go::in_SortedKeys::<Map<GoString, bool>, GoString, bool>,
    crate::__types_go::in_Sum::<Celsius>,
    crate::__types_go::in_Sum::<isize>,
    crate::__types_go::of_Cache::<GoString, isize>,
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
    gort::godebug::defaults_of_go("1.24");
    gort::run_main(init, main_go)
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["main_go.lines", "types.lines", "main.lines",];
