use super::{Native, OnceLock, source, sources};
#[cfg(unix)]
pub(super) fn base() -> usize {
    let mut info = std::mem::MaybeUninit::uninit();
    unsafe {
        assert_ne!(libc::dladdr(base as *const std::ffi::c_void, info.as_mut_ptr()), 0);
        info.assume_init().dli_fbase as usize
    }
}

#[cfg(windows)]
pub(super) fn base() -> usize {
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut std::ffi::c_void;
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
    crate::platform::go_pc()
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
            let (frames, runs) = data[source::HEADER..].split_at(12 * n);
            Some(AddressTable {
                base,
                frames: frames.as_chunks().0,
                runs: &runs.as_chunks().0[..word(&data[12..]) as usize],
            })
        })
        .as_ref()
}

pub(super) fn natives(pcs: &[usize]) -> Vec<Native> {
    let Some(table) = addresses() else {
        return vec![];
    };
    let mut out = Vec::new();
    for pc in pcs {
        let run = u32::try_from(pc.wrapping_sub(table.base)).ok().and_then(|offset| table.runs.partition_point(|r| word(r) <= offset).checked_sub(1));
        let mut id = run.map_or(0, |run| word(&table.runs[run][4..]));
        if id == 0 {
            out.push(Native { go: None, runtime: true, closure: false, stands_for: &[], through_method: false });
        }
        while id != 0 {
            let frame = &table.frames[id as usize];
            let source = word(frame);
            let index = (source & source::INDEX) as usize;
            let calls_go = source & source::CALLS_GO != 0;
            out.push(Native {
                go: if calls_go || index == source::NO_FUNCTION as usize { None } else { sources().locations[index] },
                runtime: calls_go || index == 0,
                closure: source & source::CLOSURE != 0,
                stands_for: if calls_go { super::frames_of_runtime(source::CALLS_INTO_GO[index]) } else { &[] },
                through_method: source & source::METHOD != 0,
            });
            id = word(&frame[4..]);
        }
    }
    out
}
