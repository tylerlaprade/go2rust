//! Go's positions of the program's code, for runtime.Caller and the
//! rest of its family.
//!
//! A program counter here is a number standing for one Go frame, a
//! function and a line: the runtime numbers the frames it reports as it
//! meets them. Go code passes program counters back to the runtime
//! (CallersFrames, FuncForPC) and does no more with them.

use std::collections::HashMap;
mod trace;
pub(crate) use trace::collect;
use std::sync::{Mutex, OnceLock};

#[macro_export]
macro_rules! line_tables {
    ($($(#[$cfg:meta])* $file:literal),* $(,)?) => {
        $(
            $(#[$cfg])*
            const _: () = {
                $crate::linked_entries!("go_lines", GO_LINES_: [u8; include_bytes!($file).len()] = *include_bytes!($file));
            };
        )*
    };
}

crate::linked_entries!("go_lines", NONE: [u8; 1] = [0]);
crate::linked_entries!("go_pc", EMPTY: [u8; 1] = [0]);

/// One run of a Rust file's lines, all from one Go line of one function.
struct Run {
    go_line: u32,
    /// An index into the table's functions; None for Rust that is no Go
    /// function's.
    func: Option<u16>,
    /// An index into the table's files.
    file: u16,
    /// Before the function's first statement: the function's own
    /// preamble.
    entry: bool,
}

struct Table {
    /// The crate's Rust name.
    krate: &'static str,
    go_file: &'static str,
    funcs: Vec<&'static str>,
    /// Each function's Rust item in the file, for a function declared at
    /// the package level: "" for others.
    items: Vec<&'static str>,
    files: Vec<&'static str>,
    runs: Vec<Run>,
}

struct Sources {
    files: HashMap<&'static str, Table>,
    locations: Vec<Option<GoFrame>>,
}

fn sources() -> &'static Sources {
    static SOURCES: OnceLock<Sources> = OnceLock::new();
    SOURCES.get_or_init(|| {
        let mut files = HashMap::new();
        let mut locations = vec![None];
        let mut data = crate::platform::linked_slice!("go_lines", u8);
        while let Some(start) = data.iter().position(|b| *b != 0) {
            data = &data[start..];
            let (rust, t, used) = parse(data).expect("malformed Go source positions");
            locations.extend(t.runs.iter().map(|r| Some(GoFrame {
                function: t.funcs[r.func? as usize],
                file: t.files.get(r.file as usize).copied().unwrap_or(t.go_file),
                line: r.go_line,
            })));
            files.insert(rust, t);
            data = &data[used..];
        }
        Sources { files, locations }
    })
}

fn parse(b: &'static [u8]) -> Option<(&'static str, Table, usize)> {
    let mut at = 0usize;
    if b.get(0..4)? != b"GOL2" {
        return None;
    }
    at += 4;
    let u32_ = |at: &mut usize| -> Option<u32> {
        let v = u32::from_le_bytes(b.get(*at..*at + 4)?.try_into().ok()?);
        *at += 4;
        Some(v)
    };
    let str_ = |at: &mut usize| -> Option<&'static str> {
        let n = u32::from_le_bytes(b.get(*at..*at + 4)?.try_into().ok()?) as usize;
        *at += 4;
        let s = std::str::from_utf8(b.get(*at..*at + n)?).ok()?;
        *at += n;
        Some(s)
    };
    let rust = str_(&mut at)?;
    let krate = str_(&mut at)?;
    let go_file = str_(&mut at)?;
    let nf = u32_(&mut at)?;
    let mut funcs = Vec::with_capacity(nf as usize);
    let mut items = Vec::with_capacity(nf as usize);
    for _ in 0..nf {
        funcs.push(str_(&mut at)?);
        items.push(str_(&mut at)?);
    }
    let nfiles = u32_(&mut at)?;
    let mut files = Vec::with_capacity(nfiles as usize);
    for _ in 0..nfiles {
        files.push(str_(&mut at)?);
    }
    let nr = u32_(&mut at)?;
    let mut runs = Vec::with_capacity(nr as usize);
    let u16_ = |at: usize| -> Option<u16> { Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?)) };
    for _ in 0..nr {
        at += 4;
        let go_line = u32_(&mut at)?;
        let f = u16_(at)?;
        let file = u16_(at + 2)?;
        let flags = *b.get(at + 4)?;
        at += 8;
        runs.push(Run { go_line, func: if f == 0xffff { None } else { Some(f) }, file, entry: flags & 1 != 0 });
    }
    Some((rust, Table { krate, go_file, funcs, items, files, runs }, at))
}

/// One Go frame: the function, its file, and the line in it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GoFrame {
    pub function: &'static str,
    pub file: &'static str,
    pub line: u32,
}

#[derive(Clone, Copy)]
struct Native {
    go: Option<GoFrame>,
    closure: bool,
    defers: bool,
    panicking: bool,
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
    TABLE.get_or_init(|| {
        let data = crate::platform::linked_slice!("go_pc", u8);
        let data = &data[data.iter().position(|b| *b != 0)?..];
        assert!(data.starts_with(b"GOP1"), "invalid Go PC table");
        let base = trace::base() + word(&data[4..]) as usize;
        let n = word(&data[8..]) as usize;
        let (frames, runs) = data[12..].split_at(12 * n);
        Some(AddressTable { base, frames: frames.as_chunks().0, runs: runs.as_chunks().0 })
    }).as_ref()
}

fn natives(pcs: &[usize]) -> Vec<Native> {
    let Some(table) = addresses() else { return vec![] };
    let mut out = Vec::new();
    for pc in pcs {
        let Ok(offset) = u32::try_from(pc.wrapping_sub(table.base)) else { continue };
        let end = table.runs.partition_point(|r| word(r) <= offset);
        if end == 0 { continue; }
        let mut id = word(&table.runs[end-1][4..]);
        while id != 0 {
            let frame = &table.frames[id as usize];
            let source = word(frame);
            out.push(Native {
                go: sources().locations[(source & 0x1fff_ffff) as usize],
                closure: source & (1<<31) != 0,
                defers: source & (1<<30) != 0,
                panicking: source & (1<<29) != 0,
            });
            id = word(&frame[4..]);
        }
    }
    out
}

pub fn stack() -> Vec<GoFrame> {
    frames(&collect())
}

pub fn frames(pcs: &[usize]) -> Vec<GoFrame> {
    let mut natives = natives(pcs);
    let mut go: Vec<_> = natives.iter().map(|n| n.go).collect();
    // A deferred call: the rules wrap it in a closure of the function
    // whose defers run, which Go does not have. It is the Go frame just
    // inside the runtime's defer runner, of the function just outside.
    for k in 0..natives.len() {
        if !natives[k].defers {
            continue;
        }
        let inner = (0..k).rev().find(|&j| go[j].is_some());
        let outer = (k + 1..natives.len()).find(|&j| go[j].is_some());
        if let (Some(j), Some(m)) = (inner, outer) {
            if go[j].map(|g| g.function) == go[m].map(|g| g.function) {
                go[j] = None;
            }
        }
    }
    // A deferred call that a panic runs: Go runs it on top of the
    // panicking frames, through runtime.gopanic, where the Rust has
    // unwound them. They are where the panic began.
    let mut spliced = None;
    if let Some(k) = natives.iter().position(|n| n.panicking) {
        if let Some(at) = crate::panic::panicking_stack() {
            natives.truncate(k);
            go.truncate(k);
            spliced = Some(k);
            let more = self::natives(&at);
            go.extend(more.iter().map(|n| n.go));
            natives.extend(more);
        }
    }
    let mut out: Vec<(GoFrame, bool)> = Vec::new();
    for (i, n) in natives.iter().enumerate() {
        if Some(i) == spliced {
            static PANIC_GO: OnceLock<&'static str> = OnceLock::new();
            let file = *PANIC_GO.get_or_init(|| Box::leak(format!("{}/src/runtime/panic.go", env!("GO2RUST_GOROOT")).into_boxed_str()));
            out.push((GoFrame { function: "runtime.gopanic", file, line: go_line(env!("GO2RUST_GOPANIC_LINE")) }, false));
        }
        let Some(g) = go[i] else { continue };
        if let Some((last, closure)) = out.last_mut() {
            // A Rust closure of a Go function, as the rules write for a
            // defer scope or a place's projection, runs inside the
            // function's own frame: Go has one frame for the two, at the
            // inner one's line.
            if *closure && last.function == g.function {
                *closure = n.closure;
                continue;
            }
        }
        out.push((g, n.closure));
    }
    let mut frames: Vec<GoFrame> = out.into_iter().map(|(g, _)| g).collect();
    let root = env!("GO2RUST_GOROOT");
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    static FILES: OnceLock<(&'static str, &'static str)> = OnceLock::new();
    let (proc_go, asm) = *FILES.get_or_init(|| (leak(format!("{root}/src/runtime/proc.go")), leak(format!("{root}/src/runtime/asm_{}.s", crate::platform::GOARCH))));
    if is_main() {
        frames.push(GoFrame { function: "runtime.main", file: proc_go, line: go_line(env!("GO2RUST_MAIN_LINE")) });
    }
    frames.push(GoFrame { function: "runtime.goexit", file: asm, line: go_line(env!("GO2RUST_GOEXIT_LINE")) });
    frames
}

pub(crate) const fn go_line(line: &str) -> u32 {
    match u32::from_str_radix(line, 10) {
        Ok(n) => n,
        Err(_) => panic!("rt/build.rs writes a number"),
    }
}

/// A goroutine's frames as Go's traceback prints them, after the
/// goroutine's header. Go prints each call's arguments, which are not
/// known here: `(...)`. The main goroutine is goroutine 1; others have
/// no IDs here.
pub fn traceback(frames: &[GoFrame]) -> String {
    let id = if is_main() { 1 } else { 0 };
    let mut text = format!("goroutine {id} [running]:\n");
    for f in frames {
        text.push_str(&format!("{}(...)\n\t{}:{}\n", f.function, f.file, f.line));
    }
    text
}

/// Marks the running goroutine as main.
pub fn set_main() {
    crate::sched::local().main.set(true);
}

/// Whether the running goroutine is main.
pub fn is_main() -> bool {
    crate::sched::local().main.get()
}

// ---- Program counters.

/// The first program counter: far from 0, which Go reads as none.
const PC_BASE: usize = 0x40_0000;
/// The room each frame's number has, so that pc-1, which Go's code
/// looks up for a return address, is the same frame.
const PC_STRIDE: usize = 16;

struct Pcs {
    frames: Vec<GoFrame>,
    index: HashMap<GoFrame, usize>,
}

fn pcs() -> &'static Mutex<Pcs> {
    static PCS: OnceLock<Mutex<Pcs>> = OnceLock::new();
    PCS.get_or_init(|| Mutex::new(Pcs { frames: Vec::new(), index: HashMap::new() }))
}

/// The program counter of a frame: a return address, in the middle of
/// the frame's room.
pub fn pc_of(f: GoFrame) -> usize {
    let mut p = pcs().lock().unwrap_or_else(|e| e.into_inner());
    let n = p.frames.len();
    let i = *p.index.entry(f).or_insert(n);
    if i == n {
        p.frames.push(f);
    }
    PC_BASE + i * PC_STRIDE + PC_STRIDE / 2
}

/// The frame a program counter stands for.
pub fn frame_of(pc: usize) -> Option<GoFrame> {
    if pc < PC_BASE {
        return None;
    }
    let p = pcs().lock().unwrap_or_else(|e| e.into_inner());
    p.frames.get((pc - PC_BASE) / PC_STRIDE).copied()
}

/// The entry frame of the Go function a Rust function item is, by the
/// item's path as std::any::type_name gives it: crate, module (a Go
/// file's), and item, with the type arguments of a generic function's
/// instance after it.
pub fn func_of_item(path: &str) -> Option<GoFrame> {
    let path = path.split('<').next()?;
    let mut segs = path.rsplit("::");
    let item = segs.next()?;
    let module = segs.next()?;
    let krate = path.split("::").next()?;
    let bare = |s: &str| s.strip_prefix("r#").unwrap_or(s).to_string();
    for (key, t) in &sources().files {
        if t.krate != krate || key.rsplit('/').next() != Some(&format!("{module}.rs")) {
            continue;
        }
        let Some(f) = t.items.iter().position(|i| !i.is_empty() && bare(i) == bare(item)) else { continue };
        let r = t.runs.iter().find(|r| r.entry && r.func == Some(f as u16))?;
        let file = t.files.get(r.file as usize).copied().unwrap_or(t.go_file);
        return Some(GoFrame { function: t.funcs[f], file, line: r.go_line });
    }
    None
}

/// The line a function starts at: its body's, from its tables.
pub fn entry_line(function: &str, file: &str) -> u32 {
    for t in sources().files.values() {
        if !t.files.contains(&file) {
            continue;
        }
        if let Some(f) = t.funcs.iter().position(|n| *n == function) {
            if let Some(r) = t.runs.iter().find(|r| r.entry && r.func == Some(f as u16)) {
                return r.go_line;
            }
        }
    }
    0
}
