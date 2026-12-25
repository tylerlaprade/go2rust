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

use go_context as context;
use go_errors as errors;
use go_fmt as fmt;
use go_sync as sync;
use go_time as time;
use gort::prelude::*;

mod main_go;
pub use main_go::*;
#[path = "types.rs"]
mod __types_go;

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Chan<()>,
    Chan<Job>,
    Chan<Result>,
    Chan<isize>,
    Ptr<Stats>,
    RecvChan<()>,
    RecvChan<Job>,
    RecvChan<time::Time>,
    SendChan<Result>,
    gort::Func<dyn Fn() + Send + Sync>,
    gort::Func<dyn Fn() -> RecvChan<()> + Send + Sync>,
    gort::Func<dyn Fn() -> context::Context + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> error + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString, Variadic<Iface>) -> error + Send + Sync>,
    gort::Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(context::Context, RecvChan<Job>, SendChan<Result>, Ptr<Stats>) + Send + Sync>,
    gort::Func<
        dyn Fn(context::Context, time::Duration) -> (context::Context, context::CancelFunc)
            + Send
            + Sync,
    >,
    gort::Func<dyn Fn(error) + Send + Sync>,
    gort::Func<dyn Fn(error, error) -> bool + Send + Sync>,
    gort::Func<
        dyn Fn(gort::Slice<isize>, isize) -> (gort::Slice<Result>, Ptr<Stats>) + Send + Sync,
    >,
    gort::Func<dyn Fn(isize) + Send + Sync>,
    gort::Func<dyn Fn(isize) -> (isize, error) + Send + Sync>,
    gort::Func<dyn Fn(time::Duration) -> RecvChan<time::Time> + Send + Sync>,
    gort::Slice<Iface>,
    gort::Slice<Result>,
    gort::Slice<isize>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_context::init();
        go_errors::init();
        go_fmt::init();
        go_sync::init();
        go_time::init();
        init_errOdd_();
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
