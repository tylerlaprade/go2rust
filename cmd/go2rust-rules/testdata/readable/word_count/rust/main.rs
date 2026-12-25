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

use go_bufio as bufio;
use go_fmt as fmt;
use go_os as os;
use go_sort as sort;
use go_strings as strings;
use go_unicode as unicode;
use gort::prelude::*;

mod main_go;
pub use main_go::*;
#[path = "types.rs"]
mod __types_go;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<bufio::Scanner>,
    Ptr<os::File>,
    Ptr<strings::Reader>,
    gort::Func<dyn Fn() + Send + Sync>,
    gort::Func<dyn Fn() -> GoString + Send + Sync>,
    gort::Func<dyn Fn() -> bool + Send + Sync>,
    gort::Func<dyn Fn() -> error + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> Ptr<strings::Reader> + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> gort::Slice<GoString> + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString, gort::Func<dyn Fn(i32) -> bool + Send + Sync>) -> gort::Slice<GoString> + Send + Sync>,
    gort::Func<dyn Fn(GoString, isize) -> GoString + Send + Sync>,
    gort::Func<dyn Fn(Iface, gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>) + Send + Sync>,
    gort::Func<dyn Fn(Ptr<bufio::Scanner>) -> (gort::Map<GoString, isize>, gort::Map<isize, gort::Slice<GoString>>, error) + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(go_io::Reader) -> Ptr<bufio::Scanner> + Send + Sync>,
    gort::Func<dyn Fn(go_io::Writer, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(gort::Map<GoString, isize>, isize) -> gort::Slice<Count> + Send + Sync>,
    gort::Func<dyn Fn(i32) -> bool + Send + Sync>,
    gort::Func<dyn Fn(isize) + Send + Sync>,
    gort::Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    gort::Map<GoString, isize>,
    gort::Map<isize, gort::Slice<GoString>>,
    gort::Slice<Count>,
    gort::Slice<GoString>,
    gort::Slice<Iface>,
    gort::Slice<i32>,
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
gort::line_tables!["main_go.lines", "types.lines", "main.lines",];
