//! Go's positions of the program's code, for runtime.Caller and the
//! rest of its family.
//!
//! The translator gives each crate a table per Rust file, from the file's
//! lines back to the Go functions and lines they were translated from,
//! and puts the tables in the section `go_lines`
//! (cmd/go2rust-rules/positions.go). The Rust is built with line tables,
//! so a backtrace of the goroutine's thread finds the Rust file and line
//! of each call, and the tables turn it into Go's.
//!
//! A program counter here is a number standing for one Go frame, a
//! function and a line: the runtime numbers the frames it reports as it
//! meets them. Go code passes program counters back to the runtime
//! (CallersFrames, FuncForPC) and does no more with them.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, OnceLock};

extern "C" {
    // The section's bounds, which the linker defines.
    static __start_go_lines: u8;
    static __stop_go_lines: u8;
}

/// An empty table of the runtime's own, so that every program has the
/// section.
#[used]
#[link_section = "go_lines"]
static NONE: [&[u8]; 1] = [&[]];

/// One run of a Rust file's lines, all from one Go line of one function.
struct Run {
    rust: u32,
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

/// The tables, by their Rust files' crate directories and names.
fn tables() -> &'static HashMap<String, Table> {
    static TABLES: OnceLock<HashMap<String, Table>> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut m = HashMap::new();
        // SAFETY: the linker puts every crate's &[u8] entries between
        // the two symbols, one after another.
        let all: &'static [&'static [u8]] = unsafe {
            let start = std::ptr::addr_of!(__start_go_lines) as *const &'static [u8];
            let end = std::ptr::addr_of!(__stop_go_lines) as *const &'static [u8];
            std::slice::from_raw_parts(start, end.offset_from(start) as usize)
        };
        for b in all {
            if let Some((rust, t)) = parse(b) {
                m.insert(rust.to_string(), t);
            }
        }
        m
    })
}

/// Reads a table (the format is in positions.go).
fn parse(b: &'static [u8]) -> Option<(&'static str, Table)> {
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
        let rust = u32_(&mut at)?;
        let go_line = u32_(&mut at)?;
        let f = u16_(at)?;
        let file = u16_(at + 2)?;
        let flags = *b.get(at + 4)?;
        at += 8;
        runs.push(Run { rust, go_line, func: if f == 0xffff { None } else { Some(f) }, file, entry: flags & 1 != 0 });
    }
    Some((rust, Table { krate, go_file, funcs, items, files, runs }))
}

/// A Rust file's key in the tables: its directory's name and its own.
fn key(p: &Path) -> String {
    let p = normalize(p);
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let dir = p.parent().and_then(|d| d.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    format!("{dir}/{name}")
}

/// A path with `.` and `..` resolved by their names, made absolute
/// against the working directory.
fn normalize(p: &Path) -> PathBuf {
    let p = if p.is_absolute() { p.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(p) };
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// One Go frame: the function, its file, and the line in it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GoFrame {
    pub function: &'static str,
    pub file: &'static str,
    pub line: u32,
}

/// A frame of the thread's stack as std's backtrace reports it.
struct Native {
    name: String,
    closure: bool,
    file: Option<String>,
    line: u32,
}

/// The Go frames of the calling goroutine, innermost first: the frames
/// of translated Go code, without the runtime's and Rust's own, then the
/// runtime frames Go reports at the bottom of a goroutine.
pub fn stack() -> Vec<GoFrame> {
    frames(&std::backtrace::Backtrace::force_capture())
}

/// The Go frames of a backtrace of a goroutine's thread, as stack.
pub fn frames(bt: &std::backtrace::Backtrace) -> Vec<GoFrame> {
    let text = format!("{bt:?}");
    let mut natives = natives(&text);
    let mut go: Vec<Option<GoFrame>> = natives.iter().map(go_frame).collect();
    // A deferred call: the rules wrap it in a closure of the function
    // whose defers run, which Go does not have. It is the Go frame just
    // inside the runtime's defer runner, of the function just outside.
    for k in 0..natives.len() {
        if !natives[k].name.contains("run_defers") {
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
    if let Some(k) = natives.iter().position(|n| n.name.contains("run_defers_panicking")) {
        if let Some(at) = crate::panic::panicking_stack() {
            natives.truncate(k);
            go.truncate(k);
            spliced = Some(k);
            let more = self::natives(&at);
            go.extend(more.iter().map(go_frame));
            natives.extend(more);
        }
    }
    let mut out: Vec<(GoFrame, bool)> = Vec::new();
    for (i, n) in natives.iter().enumerate() {
        if Some(i) == spliced {
            static PANIC_GO: OnceLock<&'static str> = OnceLock::new();
            let file = *PANIC_GO.get_or_init(|| Box::leak(format!("{}/src/runtime/panic.go", env!("GO2RUST_GOROOT")).into_boxed_str()));
            out.push((GoFrame { function: "runtime.gopanic", file, line: 792 }, false));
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
    // gc 1.24's own frames below a goroutine's function.
    let root = env!("GO2RUST_GOROOT");
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    static FILES: OnceLock<(&'static str, &'static str)> = OnceLock::new();
    let (proc_go, asm) = *FILES.get_or_init(|| (leak(format!("{root}/src/runtime/proc.go")), leak(format!("{root}/src/runtime/asm_amd64.s"))));
    if is_main() {
        frames.push(GoFrame { function: "runtime.main", file: proc_go, line: 283 });
    }
    frames.push(GoFrame { function: "runtime.goexit", file: asm, line: 1700 });
    frames
}

/// The Go frame of a Rust frame, from its file's table.
fn go_frame(n: &Native) -> Option<GoFrame> {
    let file = n.file.as_ref()?;
    let t = tables().get(&key(Path::new(file)))?;
    let i = t.runs.partition_point(|r| r.rust <= n.line);
    let r = t.runs.get(i.checked_sub(1)?)?;
    let f = r.func?;
    let file = t.files.get(r.file as usize).copied().unwrap_or(t.go_file);
    Some(GoFrame { function: t.funcs[f as usize], file, line: r.go_line })
}

/// The frames in std's Debug form of a backtrace:
/// `Backtrace [{ fn: "f", file: "./x.rs", line: 3 }, …]`.
fn natives(text: &str) -> Vec<Native> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("{ fn: ") {
        rest = &rest[i + 6..];
        let Some((name, after)) = quoted(rest) else { break };
        rest = after;
        let mut n = Native { closure: name.contains("{closure"), name, file: None, line: 0 };
        if let Some(after) = rest.strip_prefix(", file: ") {
            if let Some((file, after)) = quoted(after) {
                rest = after;
                if let Some(after) = rest.strip_prefix(", line: ") {
                    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
                    n.line = digits.parse().unwrap_or(0);
                    rest = &after[digits.len()..];
                    n.file = Some(file);
                }
            }
        }
        out.push(n);
    }
    out
}

/// A string in Debug's quotes at the start of `s`, unescaped, and what
/// follows it.
fn quoted(s: &str) -> Option<(String, &str)> {
    let mut chars = s.strip_prefix('"')?.char_indices();
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 2..])),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                c => out.push(c),
            },
            c => out.push(c),
        }
    }
    None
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
    for (key, t) in tables() {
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
    for t in tables().values() {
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
