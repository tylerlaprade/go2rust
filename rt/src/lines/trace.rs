use super::{Native, OnceLock, source, sources};
pub type Trace = Vec<usize>;
use std::ffi::c_void;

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

pub(super) fn base() -> usize {
    let mut info = std::mem::MaybeUninit::uninit();
    unsafe {
        assert_ne!(libc::dladdr(base as *const c_void, info.as_mut_ptr()), 0);
        info.assume_init().dli_fbase as usize
    }
}

struct AddressTable {
    base: usize,
    frames: &'static [[u8; 12]],
    runs: &'static [[u8; 8]],
}

fn word(data: &[u8]) -> u32 {
    u32::from_le_bytes(data[..4].try_into().unwrap())
}

fn addresses() -> Option<&'static AddressTable> {
    static TABLE: OnceLock<Option<AddressTable>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let data = crate::platform::linked_slice!("go_pc", u8);
            let data = &data[data.iter().position(|b| *b != 0)?..];
            assert!(data.starts_with(source::MAGIC), "invalid Go PC table");
            let base = base() + word(&data[4..]) as usize;
            let n = word(&data[8..]) as usize;
            let (frames, runs) = data[source::HEADER..].split_at(12 * n);
            Some(AddressTable {
                base,
                frames: frames.as_chunks().0,
                runs: &runs.as_chunks().0[..word(&data[12..]) as usize],
            })
        })
        .as_ref()
}

pub(super) fn natives(pcs: &Trace) -> Vec<Native> {
    let Some(table) = addresses() else {
        return vec![];
    };
    let mut out = Vec::new();
    for pc in pcs {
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
            let index = (source & source::INDEX) as usize;
            let calls_go = source & source::CALLS_GO != 0;
            out.push(Native {
                go: if calls_go { None } else { sources().locations[index] },
                closure: source & source::CLOSURE != 0,
                stands_for: if calls_go { super::frames_of_runtime(source::CALLS_INTO_GO[index]) } else { &[] },
                through_method: source & source::METHOD != 0,
            });
            id = word(&frame[4..]);
        }
    }
    out
}
