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

use go_bufio as bufio;
use go_fmt as fmt;
use go_os as os;
use go_sort as sort;
use go_strings as strings;
use go_unicode as unicode;
use gort::prelude::*;

mod main_go;
pub use main_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Func<dyn Fn() + Send + Sync>,
    Func<dyn Fn() -> GoString + Send + Sync>,
    Func<dyn Fn() -> bool + Send + Sync>,
    Func<dyn Fn() -> error + Send + Sync>,
    Func<dyn Fn(GoString) -> GoString + Send + Sync>,
    Func<dyn Fn(GoString) -> Ptr<strings::Reader> + Send + Sync>,
    Func<dyn Fn(GoString) -> Slice<GoString> + Send + Sync>,
    Func<dyn Fn(GoString, Func<dyn Fn(i32) -> bool + Send + Sync>) -> Slice<GoString> + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    Func<dyn Fn(GoString, isize) -> GoString + Send + Sync>,
    Func<dyn Fn(Iface, Func<dyn Fn(isize, isize) -> bool + Send + Sync>) + Send + Sync>,
    Func<dyn Fn(Map<GoString, isize>, isize) -> Slice<Count> + Send + Sync>,
    Func<dyn Fn(Ptr<bufio::Scanner>) -> (Map<GoString, isize>, Map<isize, Slice<GoString>>, error) + Send + Sync>,
    Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    Func<dyn Fn(go_io::Reader) -> Ptr<bufio::Scanner> + Send + Sync>,
    Func<dyn Fn(go_io::Writer, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    Func<dyn Fn(i32) -> bool + Send + Sync>,
    Func<dyn Fn(isize) + Send + Sync>,
    Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    Map<GoString, isize>,
    Map<isize, Slice<GoString>>,
    Ptr<bufio::Scanner>,
    Ptr<os::File>,
    Ptr<strings::Reader>,
    Slice<Count>,
    Slice<GoString>,
    Slice<Iface>,
    Slice<i32>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_bufio::init();
        go_fmt::init();
        go_os::init();
        go_sort::init();
        go_strings::init();
        go_unicode::init();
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
