// Translated from Go by go2rust.

#![allow(
    arithmetic_overflow,
    clippy::all,
    dead_code,
    nonstandard_style,
    unconditional_panic,
    unconditional_recursion,
    unreachable_code,
    unused_assignments,
    unused_braces,
    unused_comparisons,
    unused_imports,
    unused_mut,
    unused_parens,
    unused_variables
)]

use go_errors as errors;
use go_fmt as fmt;
use gort::prelude::*;

mod main_go;
pub use main_go::*;
#[path = "types.rs"]
pub mod __types_go;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Struct_from_to_amount_b5d815_<T0_, T1_, T2_> {
    pub from: T0_,
    pub to: T1_,
    pub amount: T2_,
}
go_struct!(Struct_from_to_amount_b5d815_<T0_, T1_, T2_> parts { from: T0_, to: T1_, amount: T2_ } compare { from: T0_, to: T1_, amount: T2_ });
impl<T0_: GoValue, T1_: GoValue, T2_: GoValue> GoType
    for Struct_from_to_amount_b5d815_<T0_, T1_, T2_>
{
    fn go_type() -> &'static gort::Type {
        gort::describe_struct::<Self>(
            || {
                format!(
                    "struct {{ from {}; to {}; amount {} }}",
                    <T0_ as GoType>::go_type().name,
                    <T1_ as GoType>::go_type().name,
                    <T2_ as GoType>::go_type().name
                )
            },
            || vec![],
            || {
                vec![
                    gort::Field::new::<T0_>(
                        "from",
                        std::mem::offset_of!(Self, from),
                        "main",
                        false,
                        "",
                    ),
                    gort::Field::new::<T1_>(
                        "to",
                        std::mem::offset_of!(Self, to),
                        "main",
                        false,
                        "",
                    ),
                    gort::Field::new::<T2_>(
                        "amount",
                        std::mem::offset_of!(Self, amount),
                        "main",
                        false,
                        "",
                    ),
                ]
            },
        )
    }
    fn ptr_methods() -> std::vec::Vec<gort::Method> {
        vec![]
    }
}

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Ptr<Bank>,
    Ptr<Ptr<InsufficientFundsError>>,
    gort::Func<dyn Fn() -> GoString + Send + Sync>,
    gort::Func<dyn Fn(GoString) -> (Ptr<Account>, error) + Send + Sync>,
    gort::Func<dyn Fn(GoString, GoString, i64) -> error + Send + Sync>,
    gort::Func<dyn Fn(GoString, i64) -> Ptr<Account> + Send + Sync>,
    gort::Func<dyn Fn(i64, GoString) + Send + Sync>,
    gort::Func<dyn Fn(i64, GoString) -> error + Send + Sync>,
    gort::Slice<Struct_from_to_amount_b5d815_<GoString, GoString, i64>>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_errors::init();
        go_fmt::init();
        init_ErrUnknownAccount_();
    });
}

fn main() {
    gort::godebug::defaults_of_go("1.24");
    gort::run_main(init, main_go)
}

// Where each line of this crate's Rust comes from in its Go, for
// runtime.Caller (gort::lines).
gort::line_tables!["main_go.lines", "types.lines", "main.lines",];
