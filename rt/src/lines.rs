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
mod key;
#[cfg(go_debug)]
use debug as trace;
#[cfg(not(go_debug))]
mod trace;
#[cfg(windows)]
use crate::platform::walk;
#[cfg(unix)]
mod walk;
#[cfg(go_debug)]
mod whole;
use std::sync::{Mutex, OnceLock};
use trace::natives;

#[macro_export]
macro_rules! line_tables {
    ($($(#[$cfg:meta])* $file:literal $(of $rust:literal)?),* $(,)?) => {
        $(
            $(#[$cfg])*
            const _: () = {
                const PARTS: [&[u8]; 2] = $crate::lines::checked_table!($file $($rust)?);
                $crate::linked_entries!("go_lines", GO_LINES_: [u8; PARTS[0].len() + PARTS[1].len()] = $crate::lines::joined(PARTS));
            };
        )*
    };
}

pub use gort_lines::checked_table;

#[doc(hidden)]
pub const fn joined<const N: usize>([head, table]: [&[u8]; 2]) -> [u8; N] {
    let mut all = [0; N];
    let (first, rest) = all.split_at_mut(head.len());
    first.copy_from_slice(head);
    rest.copy_from_slice(table);
    all
}

crate::linked_entries!("go_lines", NONE: [usize; 1] = [0]);
crate::linked_entries!("go_pc", EMPTY: [usize; 1] = [0]);

pub mod source;
use source::Table;

struct Sources {
    files: HashMap<&'static str, Table<'static>>,
    #[cfg(go_debug)]
    whole: HashMap<u64, &'static str>,
    changed: Vec<&'static str>,
    #[cfg(not(go_debug))]
    locations: Vec<Option<GoFrame>>,
}

fn sources() -> &'static Sources {
    static SOURCES: OnceLock<Sources> = OnceLock::new();
    SOURCES.get_or_init(|| {
        let mut files = HashMap::new();
        #[cfg(go_debug)]
        let mut whole = HashMap::new();
        let mut changed = Vec::new();
        #[cfg(not(go_debug))]
        let mut locations = vec![None];
        for (file, t) in source::tables(crate::platform::go_lines()) {
            #[cfg(not(go_debug))]
            locations.extend(t.runs.iter().map(|r| {
                debug_assert!(r.rust_line > 0);
                go_frame(&t, r)
            }));
            if !t.current {
                changed.push(file.as_compiled);
            }
            #[cfg(go_debug)]
            whole.insert(file.whole, file.as_compiled);
            files.insert(file.as_compiled, t);
        }
        Sources { files, changed, #[cfg(go_debug)] whole, #[cfg(not(go_debug))] locations }
    })
}

/// One Go frame: the function, its file, and the line in it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GoFrame {
    pub function: &'static str,
    pub file: &'static str,
    pub line: u32,
    pub takes_arguments: bool,
}

include!(concat!(env!("OUT_DIR"), "/runtime_frames.rs"));

fn frames_of_runtime(rust_function: &str) -> &'static [GoFrame] {
    let known = RUNTIME_FRAMES.iter().find(|(name, _)| *name == rust_function);
    known.unwrap_or_else(|| panic!("go2rust: rt/build.rs has no Go frames for {rust_function}")).1
}

fn go_frame(t: &Table<'static>, r: &source::Run) -> Option<GoFrame> {
    let f = r.func? as usize;
    Some(GoFrame { function: t.funcs[f], file: t.file(r), line: r.go_line, takes_arguments: t.takes_arguments[f] })
}

#[derive(Clone, Copy)]
struct Native {
    go: Option<GoFrame>,
    closure: bool,
    stands_for: &'static [GoFrame],
    through_method: bool,
}

pub fn stack() -> Vec<GoFrame> {
    frames(&walk::collect())
}

const WITHHELD: Option<&str> = option_env!("GO2RUST_POSITIONS_WITHHELD");

fn unavailable() -> Vec<GoFrame> {
    static WARNING: std::sync::Once = std::sync::Once::new();
    WARNING.call_once(|| {
        if let Some(why) = WITHHELD {
            eprintln!("go2rust: Go function names and Go lines are left out: {why}.");
        } else if !sources().changed.is_empty() {
            eprintln!("go2rust: Go function names and Go lines are left out of stacks that pass through Rust files changed since go2rust wrote them, because they could be wrong: {}.", sources().changed.join(", "));
        } else if cfg!(all(go_debug, any(windows, target_os = "macos"))) {
            eprintln!("go2rust: Go positions are unavailable. Keep the build folder or build with --release to move this program.");
        } else {
            eprintln!("go2rust: Go positions are unavailable for this stack.");
        }
    });
    Vec::new()
}

fn go_frames(natives: &[Native]) -> Vec<Option<GoFrame>> {
    let mut go: Vec<_> = natives.iter().map(|n| n.go).collect();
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

fn frames(trace: &[usize]) -> Vec<GoFrame> {
    if WITHHELD.is_some() {
        return unavailable();
    }
    let natives = natives(trace);
    let go = go_frames(&natives);
    if go.iter().all(Option::is_none) || go.iter().flatten().any(|g| g.function.is_empty()) {
        return unavailable();
    }
    let mut out: Vec<(GoFrame, bool)> = Vec::new();
    for (i, n) in natives.iter().enumerate() {
        out.extend(n.stands_for.iter().map(|f| (*f, false)));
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
    let in_a_closure = out.last().is_some_and(|(_, closure)| *closure);
    let mut frames: Vec<GoFrame> = out.into_iter().map(|(g, _)| g).collect();
    if in_a_closure && created().and_then(|c| c.by.frame(&frames)).is_some_and(|creator| frames.last().is_some_and(|f| f.function == creator.function)) {
        frames.pop();
    }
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
            takes_arguments: false,
        });
    }
    frames.push(GoFrame {
        function: "runtime.goexit",
        file: asm,
        line: go_line(env!("GO2RUST_GOEXIT_LINE")),
        takes_arguments: false,
    });
    frames
}

pub(crate) const fn go_line(line: &str) -> u32 {
    match u32::from_str_radix(line, 10) {
        Ok(n) => n,
        Err(_) => panic!("rt/build.rs writes a number"),
    }
}

#[derive(Clone, Copy)]
pub(crate) enum StartedBy {
    Statement(&'static std::panic::Location<'static>),
    WaitGroup,
    Pull,
}

impl StartedBy {
    fn frame(self, frames: &[GoFrame]) -> Option<GoFrame> {
        match self {
            StartedBy::Statement(at) => frame_at(at),
            StartedBy::WaitGroup => {
                static FILE: OnceLock<String> = OnceLock::new();
                let file = FILE.get_or_init(|| format!("{}/src/sync/waitgroup.go", env!("GO2RUST_GOROOT")));
                Some(GoFrame { function: "sync.(*WaitGroup).Go", file, line: go_line(env!("GO2RUST_WAIT_GROUP_GO_LINE")), takes_arguments: true })
            }
            StartedBy::Pull => frames.iter().rev().find_map(|f| {
                let (function, line) = match f.function {
                    "iter.Pull[...].func1" => ("iter.Pull[...]", env!("GO2RUST_PULL_LINE")),
                    "iter.Pull2[...].func1" => ("iter.Pull2[...]", env!("GO2RUST_PULL2_LINE")),
                    _ => return None,
                };
                Some(GoFrame { function, file: f.file, line: go_line(line), takes_arguments: true })
            }),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Created {
    pub(crate) by: StartedBy,
    pub(crate) in_goroutine: u64,
}

fn created() -> Option<Created> {
    crate::sched::local().created.get()
}

fn frame_at(at: &std::panic::Location) -> Option<GoFrame> {
    let table = sources().files.get(key::as_compiled(std::path::Path::new(at.file())).as_str())?;
    let column = source::column(Some(at.column().into()));
    let i = table.runs.partition_point(|r| (r.rust_line, r.rust_column) <= (at.line(), column));
    go_frame(table, table.runs.get(i.checked_sub(1)?)?).filter(|f| !f.function.is_empty())
}

const PRINTED_AT_EACH_END: usize = 50;

fn is_hidden(function: &str) -> bool {
    function.strip_prefix("runtime.").is_some_and(|name| {
        let (receiver, name) = name.rsplit_once('.').unwrap_or(("", name));
        let receiver = receiver.strip_prefix("(*").and_then(|r| r.strip_suffix(')')).unwrap_or(receiver);
        let exported = |name: &str| name.starts_with(|c: char| c.is_ascii_uppercase());
        !(exported(name) && (receiver.is_empty() || exported(receiver)))
    })
}

fn printed(f: &GoFrame) -> String {
    let name = if f.function == "runtime.gopanic" { "panic" } else { f.function };
    let arguments = if f.takes_arguments { "..." } else { "" };
    format!("{name}({arguments})\n{}", place(f))
}

fn place(f: &GoFrame) -> String {
    format!("\t{}:{}\n", if f.line == 0 { "?" } else { f.file }, f.line)
}

pub fn traceback() -> String {
    let mut frames = stack();
    let everything = frames.clone();
    let mut first = true;
    frames.retain(|f| {
        let shown = !is_hidden(f.function) || (f.function == "runtime.gopanic" && !first);
        first &= !shown;
        shown
    });
    printed_stack(if frames.is_empty() { &everything } else { &frames })
}

pub fn traceback_with_the_runtime() -> String {
    printed_stack(&stack())
}

fn printed_stack(frames: &[GoFrame]) -> String {
    let mut text = format!("goroutine {} [running{}]{}:\n", crate::sched::local().id.get(), if crate::sched::is_locked_to_its_thread() { ", locked to thread" } else { "" }, crate::labels::of_this_goroutine());
    let hidden = frames.len().saturating_sub(2 * PRINTED_AT_EACH_END);
    let (inner, outer) = frames.split_at(if hidden == 0 { 0 } else { PRINTED_AT_EACH_END });
    inner.iter().for_each(|f| text.push_str(&printed(f)));
    if hidden > 0 {
        text.push_str(&format!("...{hidden} frames elided...\n"));
    }
    outer[hidden..].iter().for_each(|f| text.push_str(&printed(f)));
    if let Some((created, by)) = created().filter(|_| !frames.is_empty()).and_then(|c| Some((c, c.by.frame(frames)?))) {
        let goroutine = if created.in_goroutine == 0 { String::new() } else { format!(" in goroutine {}", created.in_goroutine) };
        text.push_str(&format!("created by {}{goroutine}\n{}", by.function, place(&by)));
    }
    text
}

pub(crate) fn panic_traceback() -> String {
    explain_missing_lines(traceback())
}

pub fn explain_missing_lines(text: String) -> String {
    #[cfg(windows)]
    if text.lines().any(|line| line == "\t?:0") {
        return text + "go2rust: ?:0 means the Go line is unknown. Windows omits column numbers, so calls on the same Rust line can be hard to tell apart.\n";
    }
    text
}

pub(crate) const MAIN: u64 = 1;

/// Marks the running goroutine as main.
pub fn set_main() {
    crate::sched::local().id.set(MAIN);
}

/// Whether the running goroutine is main.
pub fn is_main() -> bool {
    crate::sched::local().id.get() == MAIN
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
    if path.ends_with("{{closure}}") {
        return None;
    }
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
        return go_frame(t, r);
    }
    None
}

/// The entry frame of the function literal whose Rust starts at a line of
/// the file its closure's path names: the first body to start after it.
pub fn literal_at(path: &str, line: u32) -> Option<GoFrame> {
    let mut segs = path.trim_start_matches('<').split("::");
    let krate = segs.next()?;
    let file = format!("{}.rs", segs.next()?);
    let mut tables = sources().files.iter().filter(|(key, t)| t.krate == krate && key.rsplit('/').next() == Some(&file));
    let (_, t) = tables.next()?;
    let r = t.runs.iter().filter(|r| r.entry && r.rust_line > line).min_by_key(|r| r.rust_line)?;
    go_frame(t, r)
}

/// The entry frame of a declared function by its Go name.
fn func_named(function: &str) -> Option<GoFrame> {
    sources().files.values().find_map(|t| {
        let f = t.funcs.iter().position(|n| *n == function)?;
        go_frame(t, t.runs.iter().find(|r| r.entry && r.func == Some(f as u16))?)
    })
}

/// Text that is kept for good, once however often it is asked for.
pub(crate) fn kept(text: String) -> &'static str {
    static KEPT: Mutex<std::collections::BTreeSet<&'static str>> = Mutex::new(std::collections::BTreeSet::new());
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(t) = kept.get(text.as_str()) {
        return t;
    }
    let text = Box::leak(text.into_boxed_str());
    kept.insert(text);
    text
}

const AUTOGENERATED: &str = "<autogenerated>";

fn autogenerated(function: String) -> GoFrame {
    GoFrame { function: kept(function), file: AUTOGENERATED, line: 1, takes_arguments: true }
}

/// The assembly function that starts the functions reflect makes, by its
/// place in crate::func::REFLECT_STUBS.
pub fn reflect_stub(stub: usize) -> Option<GoFrame> {
    let (function, line) = match stub {
        0 => ("reflect.makeFuncStub", go_line(env!("GO2RUST_MAKE_FUNC_STUB_LINE"))),
        1 => ("reflect.methodValueCall", go_line(env!("GO2RUST_METHOD_VALUE_CALL_LINE"))),
        _ => return None,
    };
    let file = kept(format!("{}/src/reflect/asm_{}.s", env!("GO2RUST_GOROOT"), crate::platform::GOARCH));
    Some(GoFrame { function, file, line, takes_arguments: false })
}

/// The function gc writes for a method value: one that calls the method
/// on the receiver it holds.
pub fn method_value(of: &'static crate::iface::Type, method: &str) -> GoFrame {
    autogenerated(method_symbol(of, method) + "-fm")
}

/// The function a method expression is: the method itself, or one gc
/// writes to call a method the type has from another.
pub fn method_expression(of: &'static crate::iface::Type, method: &str) -> GoFrame {
    let name = method_symbol(of, method);
    func_named(&name).unwrap_or_else(|| autogenerated(name))
}

/// A function's name as Func.Name gives it, with "[...]" for all from its
/// first bracket to its last (runtime.funcNameForPrint).
fn without_arguments(name: String) -> String {
    match (name.find('['), name.rfind(']')) {
        (Some(from), Some(to)) if from < to => format!("{}[...]{}", &name[..from], &name[to + 1..]),
        _ => name,
    }
}

/// A method's name as gc's linker has it (ir.MethodSym).
fn method_symbol(of: &'static crate::iface::Type, method: &str) -> String {
    use crate::iface::Kind;
    let (pointer, t) = match (of.kind, of.elem) {
        (Kind::Pointer, Some(elem)) if of.named.is_empty() => (true, elem()),
        _ => (false, of),
    };
    let home = match (t.pkg_path, t.name) {
        ("", "error") => "go:builtin",
        ("", _) => "go",
        (path, _) => path,
    };
    let mut receiver = match (t.named, t.named.split_once('[')) {
        ("", _) => without_arguments(crate::go::link_name_of(t)),
        (_, Some((generic, _))) => format!("{generic}[...]{}", t.number),
        (named, None) => format!("{named}{}", t.number),
    };
    if pointer {
        receiver = format!("(*{receiver})");
    }
    let separator = if home == "go" { ':' } else { '.' };
    let method = match method.rsplit_once('.') {
        Some((package, method)) if package != t.pkg_path => format!("{}.{method}", crate::go::path_prefix(package)),
        Some((_, method)) => method.to_string(),
        None => method.to_string(),
    };
    format!("{}{separator}{receiver}.{method}", crate::go::path_prefix(home))
}

/// The line a function starts at: its body's, from its tables.
pub fn entry_line(function: &str, file: &str) -> u32 {
    if file == AUTOGENERATED {
        return 1;
    }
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
