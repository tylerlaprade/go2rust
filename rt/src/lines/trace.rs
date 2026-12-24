use super::{Native, OnceLock, source, sources};
pub type Trace = Vec<usize>;
use std::ffi::c_void;

#[cfg(unix)]
pub(crate) fn collect() -> Vec<usize> {
    unsafe extern "C" {
        fn _Unwind_Backtrace(
            tracer: extern "C" fn(*mut c_void, *mut c_void) -> i32,
            trace: *mut c_void,
        ) -> i32;
        fn _Unwind_GetIP(ctx: *mut c_void) -> usize;
    }

    extern "C" fn visit(ctx: *mut c_void, trace: *mut c_void) -> i32 {
        let ip = unsafe { _Unwind_GetIP(ctx) };
        if ip > 0 {
            unsafe { &mut *trace.cast::<Vec<usize>>() }.push(ip - 1);
        }
        0
    }

    let mut trace = Vec::new();
    unsafe { _Unwind_Backtrace(visit, std::ptr::from_mut(&mut trace).cast()) };
    trace
}

#[cfg(unix)]
pub(super) fn base() -> usize {
    let mut info = std::mem::MaybeUninit::uninit();
    unsafe {
        assert_ne!(libc::dladdr(base as *const c_void, info.as_mut_ptr()), 0);
        info.assume_init().dli_fbase as usize
    }
}

#[cfg(windows)]
pub(crate) fn collect() -> Vec<usize> {
    unsafe extern "system" {
        fn RtlCaptureStackBackTrace(
            skip: u32,
            count: u32,
            frames: *mut usize,
            hash: *mut u32,
        ) -> u16;
    }
    let mut trace = Vec::with_capacity(32);
    loop {
        let limit = trace.capacity().min(u16::MAX as usize);
        let n = unsafe {
            RtlCaptureStackBackTrace(0, limit as u32, trace.as_mut_ptr(), std::ptr::null_mut())
        } as usize;
        unsafe { trace.set_len(n) };
        if n < limit || limit == u16::MAX as usize {
            break;
        }
        trace.reserve(1);
    }
    for ip in &mut trace {
        *ip = ip.saturating_sub(1);
    }
    trace
}

#[cfg(windows)]
pub(super) fn base() -> usize {
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }
    unsafe { GetModuleHandleW(std::ptr::null()) as usize }
}
struct AddressTable {
    base: usize,
    frames: &'static [[u8; 12]],
    runs: &'static [[u8; 8]],
}

fn word(data: &[u8]) -> u32 {
    u32::from_le_bytes(data[..4].try_into().unwrap())
}

#[cfg(windows)]
fn table_data() -> &'static [u8] {
    unsafe extern "C" {
        static go2rust_positions: u8;
        static go2rust_positions_end: u8;
    }
    let begin = std::ptr::addr_of!(go2rust_positions);
    let end = std::ptr::addr_of!(go2rust_positions_end);
    let len = end
        .addr()
        .checked_sub(begin.addr())
        .expect("invalid position section bounds");
    unsafe { std::slice::from_raw_parts(begin, len) }
}

#[cfg(unix)]
fn table_data() -> &'static [u8] {
    crate::platform::linked_slice!("go_pc", u8)
}

fn addresses() -> Option<&'static AddressTable> {
    static TABLE: OnceLock<Option<AddressTable>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let data = table_data();
            let data = &data[data.iter().position(|b| *b != 0)?..];
            assert!(data.starts_with(source::MAGIC), "invalid Go PC table");
            let base = base() + word(&data[4..]) as usize;
            let n = word(&data[8..]) as usize;
            let (frames, runs) = data[12..].split_at(12 * n);
            Some(AddressTable {
                base,
                frames: frames.as_chunks().0,
                runs: runs.as_chunks().0,
            })
        })
        .as_ref()
}

pub(super) fn natives(pcs: &Trace) -> Vec<Native> {
    let Some(table) = addresses() else {
        return vec![];
    };
    let mut out = Vec::new();
    use std::io::Write;
    let mut trace = std::fs::OpenOptions::new().create(true).append(true).open(std::path::PathBuf::from(std::env::var_os("TRACE_DIR").unwrap()).join("pcs.txt")).unwrap();
    writeln!(trace, "call").unwrap();
    for pc in pcs {
        writeln!(trace, "rva {:x}", pc.wrapping_sub(base())).unwrap();
        let Ok(offset) = u32::try_from(pc.wrapping_sub(table.base)) else {
            continue;
        };
        let end = table.runs.partition_point(|r| word(r) <= offset);
        if end == 0 {
            continue;
        }
        let mut id = word(&table.runs[end - 1][4..]);
        while id != 0 {
            let frame = &table.frames[id as usize];
            let source = word(frame);
            if let Some(g) = sources().locations[(source & source::INDEX) as usize] {
                writeln!(trace, "  {} {} {source:x}", g.function, g.line).unwrap();
            }
            out.push(Native {
                go: sources().locations[(source & source::INDEX) as usize],
                closure: source & source::CLOSURE != 0,
                defers: source & source::DEFER != 0,
                panicking: source & source::PANIC != 0,
            });
            id = word(&frame[4..]);
        }
    }
    out
}
