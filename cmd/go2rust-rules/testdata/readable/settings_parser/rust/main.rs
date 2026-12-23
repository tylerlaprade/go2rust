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
use go_strconv as strconv;
use go_strings as strings;
use go_time as time;
use gort::prelude::*;

mod main_go;
pub use main_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<LineError>,
    Ptr<Settings>,
    gort::Func<dyn Fn() + Send + Sync>,
    gort::Func<dyn Fn() -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString) + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> (Settings, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> (bool, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> (time::Duration, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> Settings + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> error + Send + Sync>,
    gort::Func<dyn Fn(GoString, GoString) -> (GoString, GoString, bool) + Send + Sync>,
    gort::Func<dyn Fn(GoString, GoString) -> error + Send + Sync>,
    gort::Func<dyn Fn(GoString, GoString) -> gort::Slice<GoString> + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> error + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(error, Iface) -> bool + Send + Sync>,
    gort::Func<dyn Fn(error, error) -> bool + Send + Sync>,
    gort::Func<dyn Fn(isize) -> GoString + Send + Sync>,
    gort::Slice<GoString>,
    gort::Slice<Iface>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_errors::init();
        go_fmt::init();
        go_strconv::init();
        go_strings::init();
        go_time::init();
        init_errNoValue_();
        init_defaults_();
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
