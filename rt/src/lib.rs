//! The runtime library of the Rust that go2rust's rule emitter writes:
//! Go's slices, maps, strings, channels, goroutines, interface values,
//! defer, panic and recover, and the natives of the standard library's
//! runtime-bound packages. See docs/translation_rules.md.

#![allow(clippy::missing_safety_doc)]

/// Every allocation comes from the collector's heap (gc.rs).
#[global_allocator]
static COLLECTED: gc::Collected = gc::Collected;

#[macro_use]
mod this_thread;
pub mod abi;
mod bubble;
pub mod chan;
pub mod func;
pub mod gc;
pub mod go;
pub mod iface;
#[cfg(not(go_recovers_by_unwinding))]
mod landing;
pub mod lines;
pub mod map;
pub mod mem;
mod metadata;
pub mod native;
pub mod num;
pub mod panic;
pub mod platform;
pub mod print;
pub mod regabi;
pub mod sched;
pub mod sema;
#[cfg(go_reports_skipped_drops)]
mod skipped_drops;
pub mod slice;
pub mod stack;
pub mod string;
pub mod types;
#[cfg(go_watches_variables)]
pub mod watched;

pub use chan::{Chan, RecvChan, SendChan};
pub use func::{go_spawn, Frame, Framed, Func};
pub use go::{describe, describe_comparable, describe_instance, describe_interface, describe_method_set, describe_struct, go_offset, prelude, Parts, TypeName, SIZE_FROM_PARTS};
pub use print::Printable;
pub use iface::{Field, GoHash, Iface, Kind, Method, NonEmpty, Receiver, Type, Val};
pub use map::{Map, MapIter, StrIter};
pub use native::internal_abi::trampoline;
pub use mem::{Gc, Ptr, UPtr, Zero};
pub use num::{GoInt, C128, C64};
pub use panic::{Defers, RangeDefers};
pub use slice::{GoArray, GoSeq, Slice};
pub use string::GoString;

/// Runs a translated program: package initialization, then main, as the
/// main goroutine. A Go program ends when main returns, whatever its
/// other goroutines are doing, and runs on without main when main calls
/// runtime.Goexit.
pub fn run_main(f: fn()) -> ! {
    gc::init();
    panic::install_hook();
    sched::run_main(move || {
        lines::set_main();
        match panic::run_goroutine(f) {
            panic::Ended::Returned => {
                panic::let_crashes_finish();
                print::flush_stdout();
                std::process::exit(0)
            }
            panic::Ended::Goexit => sched::main_exited(),
        }
    })
}

/// An iterator called its yield function again after the body of the
/// range over it returned false: Go's runtime error.
pub fn range_continued() -> ! {
    panic::runtime_error("range function continued iteration after function for loop body returned false")
}

/// `os.Exit` and the like.
pub fn exit(code: i64) -> ! {
    print::flush_stdout();
    std::process::exit(code as i32)
}

// Go's values are laid out at gc's sizes on 64-bit targets, so that
// unsafe.Sizeof, which go/types folds to gc's numbers, describes the
// memory (docs/memory_model.md).
const _: () = {
    use std::mem::size_of;
    assert!(size_of::<Ptr<u8>>() == 8);
    assert!(size_of::<UPtr>() == 8);
    assert!(size_of::<GoString>() == 16);
    assert!(size_of::<Slice<u8>>() == 24);
    assert!(size_of::<Map<isize, isize>>() == 8);
    assert!(size_of::<Chan<isize>>() == 8);
    assert!(size_of::<Func<dyn Fn() + Send + Sync>>() == 8);
    assert!(size_of::<Iface>() == 16);
};
