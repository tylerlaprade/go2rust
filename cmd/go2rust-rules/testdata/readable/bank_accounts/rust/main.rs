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
use gort::prelude::*;

mod main_go;
pub use main_go::*;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Struct_from_to_amount_4f30b3<T0, T1, T2> {
    pub from: T0,
    pub to: T1,
    pub amount: T2,
}
go_struct!(Struct_from_to_amount_4f30b3<T0, T1, T2> parts { from, to, amount } compare { from: T0, to: T1, amount: T2 });
impl<T0: GoValue, T1: GoValue, T2: GoValue> GoType for Struct_from_to_amount_4f30b3<T0, T1, T2> {
    fn go_type() -> &'static gort::Type {
        gort::describe_struct::<Self>(
            || {
                format!(
                    "struct {{ from {}; to {}; amount {} }}",
                    <T0 as GoType>::go_type().name,
                    <T1 as GoType>::go_type().name,
                    <T2 as GoType>::go_type().name
                )
            },
            || vec![],
            || {
                vec![
                    gort::Field::new::<T0>(
                        "from",
                        std::mem::offset_of!(Self, from),
                        false,
                        false,
                        "",
                    ),
                    gort::Field::new::<T1>("to", std::mem::offset_of!(Self, to), false, false, ""),
                    gort::Field::new::<T2>(
                        "amount",
                        std::mem::offset_of!(Self, amount),
                        false,
                        false,
                        "",
                    ),
                ]
            },
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

// The package's unnamed types, which reflect finds by their strings
// (gort::abi::typelinks).
gort::type_links![
    Func<dyn Fn() + Send + Sync>,
    Func<dyn Fn() -> GoString + Send + Sync>,
    Func<dyn Fn() -> Ptr<Bank> + Send + Sync>,
    Func<dyn Fn(GoString) -> (Ptr<Account>, error) + Send + Sync>,
    Func<dyn Fn(GoString) -> error + Send + Sync>,
    Func<dyn Fn(GoString, GoString, i64) -> error + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> (isize, error) + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> GoString + Send + Sync>,
    Func<dyn Fn(GoString, Variadic<Iface>) -> error + Send + Sync>,
    Func<dyn Fn(GoString, i64) -> Ptr<Account> + Send + Sync>,
    Func<dyn Fn(Variadic<Iface>) -> (isize, error) + Send + Sync>,
    Func<dyn Fn(error, Iface) -> bool + Send + Sync>,
    Func<dyn Fn(error, error) -> bool + Send + Sync>,
    Func<dyn Fn(i64, GoString) + Send + Sync>,
    Func<dyn Fn(i64, GoString) -> error + Send + Sync>,
    Map<GoString, Ptr<Account>>,
    Ptr<Account>,
    Ptr<Bank>,
    Ptr<InsufficientFundsError>,
    Ptr<Ptr<InsufficientFundsError>>,
    Slice<Entry>,
    Slice<Iface>,
    Slice<Struct_from_to_amount_4f30b3<GoString, GoString, i64>>,
    Struct_from_to_amount_4f30b3<GoString, GoString, i64>,
];

/// The package initializer: the imported packages', then the
/// package's variables in Go's order, then its init functions.
pub fn init() {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        go_internal_runtime_maps::init();
        go_errors::init();
        go_fmt::init();
        init_ErrUnknownAccount();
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
