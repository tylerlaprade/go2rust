//! Go's positions of the program's code, for runtime.Caller and the
//! rest of its family.
//!
//! A program counter here is a number standing for one Go frame, a
//! function and a line: the runtime numbers the frames it reports as it
//! meets them. Go code passes program counters back to the runtime
//! (CallersFrames, FuncForPC) and does no more with them.

use std::collections::HashMap;
#[cfg(go_debug)]
mod debug;
#[cfg(go_debug)]
use debug as trace;
#[cfg(all(not(go_debug), not(windows)))]
mod trace;
#[cfg(all(not(go_debug), windows))]
mod trace {
    pub type Trace = ();
    pub(crate) fn collect() {}
    pub(super) fn natives(_: &Trace) -> Vec<super::Native> { Vec::new() }
}
use std::sync::{Mutex, OnceLock};
pub use trace::Trace;
pub(crate) use trace::collect;
use trace::natives;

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

crate::linked_entries!("go_lines", NONE: [usize; 1] = [0]);
crate::linked_entries!("go_pc", EMPTY: [usize; 1] = [0]);

pub mod source;
use source::Table;

struct Sources {
    files: HashMap<&'static str, Table<'static>>,
    #[cfg(all(not(go_debug), not(windows)))]
    locations: Vec<Option<GoFrame>>,
}

fn sources() -> &'static Sources {
    static SOURCES: OnceLock<Sources> = OnceLock::new();
    SOURCES.get_or_init(|| {
        let mut files = HashMap::new();
        #[cfg(all(not(go_debug), not(windows)))]
        let mut locations = vec![None];
        for (rust, t) in source::tables(crate::platform::linked_slice!("go_lines", u8)) {
            #[cfg(all(not(go_debug), not(windows)))]
            locations.extend(t.runs.iter().map(|r| {
                debug_assert!(r.rust_line > 0);
                Some(GoFrame {
                    function: t.funcs[r.func? as usize],
                    file: t.file(r),
                    line: r.go_line,
                })
            }));
            files.insert(rust, t);
        }
        Sources { files, #[cfg(all(not(go_debug), not(windows)))] locations }
    })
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
    through_method: bool,
}

fn is_body_of(body: &str, function: &str) -> bool {
    body.strip_prefix(function).is_some_and(|loops| {
        loops.is_empty() || loops.strip_prefix("-range").is_some_and(|n| n.split("-range").all(|n| n.parse::<u32>().is_ok()))
    })
}

#[derive(Clone)]
pub struct Stack {
    trace: Trace,
    panicking: Option<std::sync::Arc<Stack>>,
}

impl Stack {
    pub fn here() -> Stack {
        Stack { trace: collect(), panicking: crate::panic::panicking_stack() }
    }
}

pub fn stack() -> Vec<GoFrame> {
    frames(&Stack::here())
}

fn unavailable() -> Vec<GoFrame> {
    static WARNING: std::sync::Once = std::sync::Once::new();
    WARNING.call_once(|| {
        if cfg!(go_positions_withheld) {
            eprintln!("go2rust: Go function names and Go lines are left out: this program was optimized without the compiler flags in its .cargo/config.toml, so they could be wrong.");
        } else if cfg!(all(windows, not(go_debug))) {
            eprintln!("go2rust: Windows release builds do not yet have Go source positions.");
        } else {
            eprintln!("go2rust: Go positions are unavailable. Keep the build folder or build with --release to move this program.");
        }
    });
    Vec::new()
}

fn go_frames(natives: &[Native]) -> Vec<Option<GoFrame>> {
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
            if go[j].zip(go[m]).is_some_and(|(j, m)| is_body_of(j.function, m.function)) {
                go[j] = None;
            }
        }
    }
    for k in 0..natives.len() {
        if !natives[k].through_method {
            continue;
        }
        if let Some(j) = (0..k).rev().find(|&j| go[j].is_some()) {
            if natives[j].closure {
                go[j] = None;
            }
        }
    }
    go
}

pub fn frames(stack: &Stack) -> Vec<GoFrame> {
    if cfg!(go_positions_withheld) {
        return unavailable();
    }
    let mut natives = natives(&stack.trace);
    let mut go = go_frames(&natives);
    // A deferred call that a panic runs: Go runs it on top of the
    // panicking frames, through runtime.gopanic, where the Rust has
    // unwound them. They are where the panic began.
    let mut spliced = Vec::new();
    let mut panicking = stack.panicking.as_deref();
    while let Some(under) = panicking {
        let from = spliced.last().copied().unwrap_or(0);
        let Some(k) = natives[from..].iter().position(|n| n.panicking) else { break };
        natives.truncate(from + k);
        go.truncate(from + k);
        spliced.push(from + k);
        let more = self::natives(&under.trace);
        go.extend(go_frames(&more));
        natives.extend(more);
        panicking = under.panicking.as_deref();
    }
    if !go.iter().any(Option::is_some) {
        return unavailable();
    }
    let mut out: Vec<(GoFrame, bool)> = Vec::new();
    for (i, n) in natives.iter().enumerate() {
        if spliced.contains(&i) {
            static PANIC_GO: OnceLock<&'static str> = OnceLock::new();
            let file = *PANIC_GO.get_or_init(|| Box::leak(format!("{}/src/runtime/panic.go", env!("GO2RUST_GOROOT")).into_boxed_str()));
            out.push((
                GoFrame {
                    function: "runtime.gopanic",
                    file,
                    line: go_line(env!("GO2RUST_GOPANIC_LINE")),
                },
                false,
            ));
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
    let (proc_go, asm) = *FILES.get_or_init(|| {
        (
            leak(format!("{root}/src/runtime/proc.go")),
            leak(format!("{root}/src/runtime/asm_{}.s", crate::platform::GOARCH)),
        )
    });
    if is_main() {
        frames.push(GoFrame {
            function: "runtime.main",
            file: proc_go,
            line: go_line(env!("GO2RUST_MAIN_LINE")),
        });
    }
    frames.push(GoFrame {
        function: "runtime.goexit",
        file: asm,
        line: go_line(env!("GO2RUST_GOEXIT_LINE")),
    });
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
        let file = if f.line == 0 { "?" } else { f.file };
        text.push_str(&format!("{}(...)\n\t{file}:{}\n", f.function, f.line));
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
    PCS.get_or_init(|| {
        Mutex::new(Pcs {
            frames: Vec::new(),
            index: HashMap::new(),
        })
    })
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
        let Some(f) = t.items.iter().position(|i| !i.is_empty() && bare(i) == bare(item)) else {
            continue;
        };
        let r = t.runs.iter().find(|r| r.entry && r.func == Some(f as u16))?;
        return Some(GoFrame {
            function: t.funcs[f],
            file: t.file(r),
            line: r.go_line,
        });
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
