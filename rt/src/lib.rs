//! The runtime library of the Rust that go2rust writes:
//! Go's slices, maps, strings, channels, goroutines, interface values,
//! defer, panic and recover, and the natives of the standard library's
//! runtime-bound packages. See docs/translation_rules.md.

#![allow(clippy::missing_safety_doc)]

/// Every allocation comes from the collector's heap (gc.rs).
#[cfg(not(test))]
#[global_allocator]
static COLLECTED: gc::Collected = gc::Collected;

#[macro_use]
mod this_thread;
pub mod abi;
mod bubble;
pub mod chan;
#[allow(non_snake_case)]
pub mod fmt;
pub mod func;
pub mod gc;
pub mod go;
pub mod godebug;
pub mod iface;
#[cfg(not(go_recovers_by_unwinding))]
mod landing;
#[cfg(go_recovers_by_unwinding)]
#[path = "landing_by_unwinding.rs"]
mod landing;
mod labels;
pub mod lines;
pub mod map;
pub mod mem;
mod metadata;
pub mod native;
pub mod num;
pub mod panic;
pub mod place;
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

pub use chan::{Chan, RecvChan, SendChan};
pub use func::{go_spawn, Frame, Framed, Func};
pub use go::{describe, describe_comparable, describe_instance, describe_interface, describe_method_set, describe_struct, go_offset, link_name, prelude, Parts, TypeName, SIZE_FROM_PARTS};
pub use print::Printable;
pub use iface::{Field, GoHash, Iface, Kind, Method, NonEmpty, Receiver, Type, Val};
pub use map::{Map, MapIter, StrIter};
pub use native::internal_abi::trampoline;
pub use mem::{Gc, Ptr, UPtr, Zero};
pub use num::{GoInt, C128, C64};
pub use panic::{Defers, RangeDefers, RangeState};
pub use slice::{index_of, GoArray, GoSeq, Slice};
pub use types::Uintptr;
pub use string::GoString;

/// Runs a translated program: package initialization, then main, as the
/// main goroutine. A Go program ends when main returns, whatever its
/// other goroutines are doing, and runs on without main when main calls
/// runtime.Goexit.
pub fn run_main(init: fn(), main: fn()) -> ! {
    gc::init();
    panic::install_hook();
    godebug::read_at_start();
    native::runtime::choose_the_workers_at_start();
    sched::run_main(move || {
        lines::set_main();
        let ended = match sched::locked_by_the_runtime(|| panic::run_goroutine(init)) {
            panic::Ended::Returned => {
                #[cfg(windows)]
                sched::let_other_threads_call_back();
                panic::run_goroutine(main)
            }
            panic::Ended::Goexit => panic::Ended::Goexit,
        };
        match ended {
            panic::Ended::Returned => {
                panic::let_crashes_finish();
                print::flush_stdout();
                std::process::exit(0)
            }
            panic::Ended::Goexit => sched::main_exited(),
        }
    })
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
