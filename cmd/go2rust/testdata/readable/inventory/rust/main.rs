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

use go_errors as errors;
use go_example_com__inventory_report as report;
use go_example_com__inventory_store as store;
use go_fmt as fmt;
use go_os as os;
use gort::prelude::*;

mod main_go;
pub use main_go::*;
#[path = "start_packages.rs"]
mod __start_packages_go;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<Ptr<store::ShortageError>>,
    Ptr<os::File>,
    Ptr<store::Store>,
    gort::Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>,
    gort::Slice<GoString>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_errors::init();
        go_example_com__inventory_report::init();
        go_example_com__inventory_store::init();
        go_fmt::init();
        go_os::init();
    });
}

fn main() {
    gort::godebug::defaults_of_go("1.24");
    gort::run_main(init, main_go)
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["main_go.lines", "start_packages.lines", "main.lines",];
