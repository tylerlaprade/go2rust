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
use go_strings as strings;
use gort::prelude::*;

mod main_go;
pub use main_go::*;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Func<dyn Fn() + Send + Sync>,
    Func<dyn Fn() -> GoString + Send + Sync>,
    Func<dyn Fn() -> isize + Send + Sync>,
    Func<dyn Fn(GoString) -> GoString + Send + Sync>,
    Func<dyn Fn(GoString) -> Option_ + Send + Sync>,
    Func<dyn Fn(GoString, Handler) + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> GoString + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> error + Send + Sync>,
    Func<dyn Fn(Handler) -> Handler + Send + Sync>,
    Func<dyn Fn(Map<GoString, isize>) -> Middleware + Send + Sync>,
    Func<dyn Fn(Ptr<Router>) + Send + Sync>,
    Func<dyn Fn(Request) -> (GoString, error) + Send + Sync>,
    Func<dyn Fn(Request) -> GoString + Send + Sync>,
    Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    Func<dyn Fn(Variadic<Middleware>) -> Option_ + Send + Sync>,
    Func<dyn Fn(Variadic<Option_>) -> Ptr<Router> + Send + Sync>,
    Func<dyn Fn(error) -> GoString + Send + Sync>,
    Func<dyn Fn(isize) -> Func<dyn Fn() -> isize + Send + Sync> + Send + Sync>,
    Map<GoString, Handler>,
    Map<GoString, isize>,
    Ptr<Router>,
    Slice<Func<dyn Fn() + Send + Sync>>,
    Slice<Iface>,
    Slice<Middleware>,
    Slice<Option_>,
    Slice<Request>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_fmt::init();
        go_strings::init();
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
