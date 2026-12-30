use std::collections::HashSet;
use std::ffi::{c_int, c_void};
use std::fs::File;
use std::io::Write;
use std::sync::Mutex;

#[repr(C)]
struct UnwindContext {
    _opaque: [u8; 0],
}

type EachFrame = extern "C" fn(*mut UnwindContext, *mut c_void) -> c_int;

unsafe extern "C" {
    fn _Unwind_Backtrace(each: EachFrame, data: *mut c_void) -> c_int;
    fn _Unwind_GetIPInfo(frame: *mut UnwindContext, before_instruction: *mut c_int) -> usize;
    fn _Unwind_GetCFA(frame: *mut UnwindContext) -> usize;
    fn _Unwind_GetRegionStart(frame: *mut UnwindContext) -> usize;
    fn _Unwind_GetLanguageSpecificData(frame: *mut UnwindContext) -> *const u8;
}

const KEEP_GOING: c_int = 0;
const END_OF_STACK: c_int = 5;

struct Frame {
    stack_pointer: usize,
    calls_from: usize,
    function: usize,
    cleanup_table: usize,
}

impl Frame {
    fn of(at: *mut UnwindContext) -> Frame {
        let mut before_instruction = 0;
        unsafe {
            let ip = _Unwind_GetIPInfo(at, &mut before_instruction);
            Frame {
                stack_pointer: _Unwind_GetCFA(at),
                calls_from: if before_instruction == 0 { ip.wrapping_sub(1) } else { ip },
                function: _Unwind_GetRegionStart(at),
                cleanup_table: _Unwind_GetLanguageSpecificData(at) as usize,
            }
        }
    }
}

struct Walk {
    below: usize,
    frames: Vec<Frame>,
}

extern "C" fn each_frame(at: *mut UnwindContext, walk: *mut c_void) -> c_int {
    let walk = unsafe { &mut *walk.cast::<Walk>() };
    let frame = Frame::of(at);
    if frame.stack_pointer > walk.below {
        return END_OF_STACK;
    }
    walk.frames.push(frame);
    KEEP_GOING
}

const CALLERS_NAMED: usize = 16;

#[unsafe(no_mangle)]
static GORT_SKIPPED_DROPS_ANCHOR: u8 = 0;

static WRITTEN: Mutex<Option<HashSet<String>>> = Mutex::new(None);

pub(crate) struct Planted;

impl Drop for Planted {
    #[inline(never)]
    fn drop(&mut self) {}
}

fn report() -> File {
    let path = std::env::var_os("GO2RUST_SKIPPED_DROPS_FILE").expect("go2rust: GO2RUST_SKIPPED_DROPS_FILE names no file for the report of skipped drops");
    File::options().create(true).append(true).open(&path).unwrap_or_else(|e| panic!("go2rust: cannot write {}: {e}", path.display()))
}

#[inline(never)]
pub(crate) fn report_frames_below<T>(scope: *const T) {
    let mut walk = Walk { below: scope as usize, frames: Vec::new() };
    unsafe { _Unwind_Backtrace(each_frame, (&raw mut walk).cast()) };
    let [_this_function, frames @ ..] = walk.frames.as_slice() else { unreachable!("go2rust: no frames below a scope") };
    let program = std::env::current_exe().expect("go2rust: the program's own path");
    let anchor = &raw const GORT_SKIPPED_DROPS_ANCHOR as usize;
    let mut written = WRITTEN.lock().unwrap_or_else(|e| e.into_inner());
    let written = written.get_or_insert_with(HashSet::new);
    for skipped in (1..frames.len()).map(|n| &frames[n - 1..]).filter(|f| f[0].cleanup_table != 0) {
        let Frame { calls_from, function, cleanup_table, .. } = skipped[0];
        let callers: String = skipped[1..].iter().take(CALLERS_NAMED).map(|f| format!(" {:x}", f.calls_from)).collect();
        let line = format!("{anchor:x} {cleanup_table:x} {function:x} {calls_from:x}{callers}\t{}\n", program.display());
        if written.insert(line.clone()) {
            report().write_all(line.as_bytes()).expect("go2rust: the report of skipped drops");
        }
    }
}
