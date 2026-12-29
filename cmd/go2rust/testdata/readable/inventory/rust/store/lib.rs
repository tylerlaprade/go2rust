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

use go_errors as errors;
use go_fmt as fmt;
use go_sort as sort;
use gort::{prelude::*, Func, Slice};

mod store_go;
pub use store_go::*;
#[path = "types.rs"]
pub mod __types_go;
pub mod __methods_go {
    pub use super::{ShortageErrorMethods as _, StoreMethods as _};
}

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Func<dyn Fn() -> GoString + Send + Sync>,
    Func<dyn Fn() -> Slice<GoString> + Send + Sync>,
    Func<dyn Fn() -> Slice<Line> + Send + Sync>,
    Func<dyn Fn() -> isize + Send + Sync>,
    Func<dyn Fn(GoString, isize) -> error + Send + Sync>,
    Func<dyn Fn(Item, isize) + Send + Sync>,
    Func<dyn Fn(Ptr<Store>) + Send + Sync>,
    Func<dyn Fn(isize, isize) -> bool + Send + Sync>,
    Ptr<ShortageError>,
    Slice<Option>,
    [GoString; 3],
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_errors::init();
        go_fmt::init();
        go_sort::init();
        init_ErrNotFound_();
    });
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["store_go.lines", "types.lines", "lib.lines",];
