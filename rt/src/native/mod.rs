//! What the Go runtime provides, for the packages translated from source.
//!
//! Each module is one Go package, named by its import path with `/` and
//! `.` as `_`. A package listed in the translator's `nativePackages` is
//! implemented here wholesale: its functions, its methods (named
//! `Type_Method`, or `PType_Method` on a pointer receiver) and its struct
//! types. Any other package's module holds only the functions Go writes
//! without a body (assembly, or a runtime linkname).
//!
//! The translator calls a function here when one with the expected name
//! exists, and otherwise emits a body that panics naming the function, so
//! natives can be added one at a time.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod crypto_fips140;
pub mod crypto_internal_boring_sig;
pub mod crypto_internal_fips140;
pub mod crypto_internal_fips140deps_time;
pub mod crypto_internal_sysrand;
pub mod crypto_rand;
pub mod crypto_subtle;
#[cfg(target_os = "macos")]
pub mod crypto_x509_internal_macos;
pub mod internal_abi;
pub mod internal_bytealg;
pub mod internal_chacha8rand;
pub mod internal_coverage_cfile;
pub mod internal_cpu;
pub mod internal_godebug;
pub mod internal_poll;
pub mod internal_reflectlite;
pub mod internal_runtime_atomic;
pub mod internal_runtime_exithook;
pub mod internal_runtime_maps;
pub mod internal_runtime_sys;
#[cfg(target_os = "linux")]
pub mod internal_runtime_syscall;
#[cfg(target_os = "linux")]
pub use internal_runtime_syscall as internal_runtime_syscall_linux;
pub mod internal_sync;
pub mod internal_synctest;
pub mod internal_syscall_unix;
pub mod iter;
pub mod hash_crc32;
pub mod hash_maphash;
pub mod maps;
pub mod net;
pub mod net_url;
pub mod math;
pub mod math_rand;
pub mod math_rand_v2;
pub mod os;
pub mod os_signal;
pub mod reflect;
pub mod runtime;
pub mod runtime_debug;
pub mod runtime_metrics;
pub mod runtime_pprof;
pub mod runtime_trace;
pub mod sync;
pub mod sync_atomic;
pub mod syscall;
#[cfg(target_os = "macos")]
mod syscall_darwin;
#[cfg(target_os = "linux")]
mod syscall_linux;
pub mod time;
pub mod unique;
pub mod weak;

use std::io::{PipeReader, PipeWriter, Read, Write};
use std::os::fd::{AsRawFd, RawFd};

use crate::string::GoString;

/// The runtime's fatal error: Go prints it and exits 2, and no deferred
/// call or recover sees it.
pub(crate) fn fatal(msg: &GoString) -> ! {
    crate::print::flush_stdout();
    let mut b = b"fatal error: ".to_vec();
    b.extend_from_slice(msg.as_bytes());
    b.extend_from_slice(b"\n");
    crate::print::write_fd(2, &b);
    std::process::exit(2)
}

pub(crate) fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

pub(crate) struct Wake {
    reader: PipeReader,
    writer: PipeWriter,
}

impl Wake {
    pub(crate) fn new() -> std::io::Result<Wake> {
        let (reader, writer) = std::io::pipe()?;
        if unsafe { libc::fcntl(writer.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Wake { reader, writer })
    }

    pub(crate) fn fd(&self) -> RawFd {
        self.reader.as_raw_fd()
    }

    pub(crate) fn wake(&self) {
        let _ = (&self.writer).write(&[1]);
    }

    pub(crate) fn wait(&self) {
        let _ = (&self.reader).read(&mut [0; 64]);
    }
}

/// Nanoseconds on a monotonic clock, as the runtime's nanotime gives them.
pub(crate) fn nanotime() -> i64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    let start = *START.get_or_init(Instant::now);
    // Go's monotonic clock never reads zero.
    Instant::now().duration_since(start).as_nanos() as i64 + 1_000_000
}

/// The runtime's cheap random number source.
pub(crate) fn rand64() -> u64 {
    use std::cell::Cell;
    thread_local! {
        static STATE: Cell<u64> = const { Cell::new(0) };
    }
    STATE.with(|s| {
        let mut x = s.get();
        if x == 0 {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
            x = t ^ (s as *const _ as u64).rotate_left(32) | 1;
        }
        // xorshift64*
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        s.set(x);
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    })
}
