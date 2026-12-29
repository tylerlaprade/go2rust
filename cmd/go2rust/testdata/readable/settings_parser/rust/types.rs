// Translated from Go by go2rust.

use super::*;
use gort::{prelude::*, Slice};

go_metadata! {
    struct Settings("main.Settings", "main", 64, plain) {
        exported Host: GoString,
        exported Port: isize,
        exported Debug: bool,
        exported Timeout: time::Duration,
        exported Tags: Slice<GoString>,
    }
    pointer set(a0_: GoString, a1_: GoString) -> error = "main.set(string, string) error";
}

go_metadata! {
    struct LineError("main.LineError", "main", 24, comparable) {
        exported Line: isize,
        exported Err: error,
    }
    value Error() -> GoString = "Error() string";
    value Unwrap() -> error = "Unwrap() error";
}
