// Translated from Go by go2rust.

#![allow(
    arithmetic_overflow,
    clippy::all,
    dead_code,
    nonstandard_style,
    unconditional_panic,
    unreachable_code,
    unused_assignments,
    unused_braces,
    unused_comparisons,
    unused_imports,
    unused_mut,
    unused_parens,
    unused_variables
)]
#![deny(unreachable_patterns)]

use go_example_com__inventory_store as store;
use go_fmt as fmt;
use go_io as io;
use go_sort as sort;
use go_strings as strings;
use gort::prelude::*;

mod report_go;
pub use report_go::*;
#[path = "types.rs"]
pub mod __types_go;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    gort::Func<dyn Fn() -> gort::Slice<store::Line> + Send + Sync>,
    gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    gort::Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>,
    gort::Map<store::Kind, isize>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_example_com__inventory_store::init();
        go_fmt::init();
        go_io::init();
        go_sort::init();
        go_strings::init();
    });
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["report_go.lines", "types.lines", "lib.lines",];
