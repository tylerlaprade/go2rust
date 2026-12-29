// Translated from Go by go2rust.

use super::*;
use gort::{prelude::*, Func, Slice};

go_metadata! {
    interface Source("report.Source", "example.com/inventory/report", NonEmpty) {
        "Lines() []example.com/inventory/store.Line" => Func<dyn Fn() -> Slice<store::Line> + Send + Sync>,
    }
}

go_metadata! {
    newtype Order("report.Order", "example.com/inventory/report", 8, plain, Func)
    Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync> => gort::Parts::func::<Func<dyn Fn(store::Line, store::Line) -> bool + Send + Sync>>();
}
