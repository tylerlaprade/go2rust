use object::{Object, ObjectSection, ObjectSegment, ObjectSymbol, SymbolKind};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Instant;

mod dwarf;
mod flags;
mod linker;
mod strip;
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
#[path = "../src/lines/key.rs"]
mod key;
#[path = "../src/lines/whole.rs"]
mod whole;
#[path = "../src/lines/source.rs"]
pub mod source;
use source::{CALLS_GO, CLOSURE, HEADER, INDEX, METHOD, NO_FUNCTION, RUNTIME};

#[derive(Default)]
struct Sources {
    files: HashMap<u64, usize>,
    rows: Vec<Vec<(u32, u16, u32)>>,
    functions: usize,
}

impl Sources {
    fn read(data: &[u8]) -> Result<Self> {
        let mut sources = Self::default();
        sources.rows.push(Vec::new());
        let mut id = 0;
        for (file, table) in source::tables(data) {
            sources.functions += table.funcs.len();
            let mut rows = Vec::new();
            for r in table.runs {
                id += 1;
                if id == NO_FUNCTION {
                    return Err("too many Go locations".into());
                }
                rows.push((r.rust_line, r.rust_column, if r.func.is_some() { id } else { NO_FUNCTION }));
            }
            for path in [file.whole, whole::whole(Path::new(file.as_compiled))] {
                sources.files.insert(path, sources.rows.len());
            }
            sources.rows.push(rows);
        }
        Ok(sources)
    }
    fn lookup(&self, file: usize, line: u64, column: Option<u64>) -> u32 {
        let Some(rows) = self.rows.get(file) else {
            return 0;
        };
        let end = rows.partition_point(|r| (u64::from(r.0), r.1) <= (line, source::column(column)));
        rows[..end].last().map_or(0, |r| r.2)
    }
}

type Frame = [u32; 3];
struct Index {
    base: u64,
    text: u64,
    end: u64,
    frames: Vec<Frame>,
    ids: HashMap<Frame, u32>,
    spans: Vec<(u32, u32, u32)>,
}

impl Index {
    fn part(&self) -> Self {
        Index {
            base: self.base,
            text: self.text,
            end: self.end,
            frames: vec![[0; 3]],
            ids: HashMap::new(),
            spans: Vec::new(),
        }
    }

    fn absorb(&mut self, part: Self) {
        let mut ids = vec![0; part.frames.len()];
        for (old, &[source, parent, entry]) in part.frames.iter().enumerate().skip(1) {
            ids[old] = self.id([source, ids[parent as usize], entry]);
        }
        self.spans.extend(
            part.spans
                .into_iter()
                .map(|(start, end, id)| (start, end, ids[id as usize])),
        );
    }

    fn collect<T: Sync>(
        &mut self,
        items: &[T],
        read: impl Fn(&T, &mut Index) -> Result<()> + Sync,
    ) -> Result<()> {
        let next = AtomicUsize::new(0);
        let (send, parts) = mpsc::channel();
        let empty = &*self;
        let mut parts = std::thread::scope(|s| {
            for _ in 0..std::thread::available_parallelism()
                .map_or(1, usize::from)
                .min(8)
                .min(items.len())
            {
                let send = send.clone();
                let (next, read) = (&next, &read);
                s.spawn(move || {
                    while let Some((n, item)) = {
                        let n = next.fetch_add(1, Ordering::Relaxed);
                        items.get(n).map(|item| (n, item))
                    } {
                        let mut part = empty.part();
                        let read = read(item, &mut part);
                        if send.send((n, read.map(|()| part))).is_err() {
                            break;
                        }
                    }
                });
            }
            drop(send);
            parts.into_iter().collect::<Vec<_>>()
        });
        parts.sort_unstable_by_key(|p| p.0);
        for (_, part) in parts {
            self.absorb(part?);
        }
        Ok(())
    }

    fn id(&mut self, frame: Frame) -> u32 {
        *self.ids.entry(frame).or_insert_with(|| {
            self.frames.push(frame);
            self.frames.len() as u32 - 1
        })
    }

    fn frame(&mut self, source: u32, flags: u32, parent: u32, entry: u32) -> u32 {
        let source = if source == NO_FUNCTION && flags & CLOSURE == 0 { 0 } else { source };
        let flags = if source == 0 { flags & !CLOSURE } else { flags & CLOSURE };
        if source == 0 && flags == 0 {
            let in_a_closure = self.frames[parent as usize][0] & CLOSURE != 0;
            return if parent == 0 || in_a_closure { self.id([RUNTIME, parent, 0]) } else { parent };
        }
        self.id([source | flags, parent, entry])
    }
    fn span(&mut self, start: u64, end: u64, id: u32) {
        if id != 0 && self.frames[id as usize] != [RUNTIME, 0, 0] && start >= self.text && end <= self.end {
            self.spans
                .push(((start - self.text) as u32, (end - self.text) as u32, id));
        }
    }
    fn encode(&mut self) -> Result<Option<Vec<u8>>> {
        if self.end - self.base > u64::from(u32::MAX) {
            return Err("code exceeds 32-bit image offsets".into());
        }
        if !self
            .spans
            .iter()
            .any(|&(_, _, id)| self.frames[id as usize][0] & CALLS_GO == 0 && !matches!(self.frames[id as usize][0] & INDEX, 0 | NO_FUNCTION))
        {
            return Ok(None);
        }
        self.spans.sort_unstable();
        let mut data = source::MAGIC.to_vec();
        let mut put = |v: u32| data.extend_from_slice(&v.to_le_bytes());
        put((self.text - self.base) as u32);
        put(self.frames.len() as u32);
        put(0);
        for frame in &self.frames {
            for v in frame {
                put(*v);
            }
        }
        let (mut prev, mut last) = (0, 0);
        for &(pc, end, id) in &self.spans {
            if pc > prev && last != 0 {
                put(prev);
                put(0);
            }
            if pc != prev || id != last {
                put(pc);
                put(id);
            }
            prev = end;
            last = id;
        }
        put(prev);
        put(0);
        let runs = (data.len() - HEADER - 12 * self.frames.len()) / 8;
        data[12..HEADER].copy_from_slice(&(runs as u32).to_le_bytes());
        Ok(Some(data))
    }
}

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        return Err(format!("{}: {status}", Path::new(cmd.get_program()).display()).into());
    }
    Ok(())
}

fn symbols<'a>(image: &'a object::File<'a>) -> impl Iterator<Item = (u64, &'a [u8])> {
    image
        .symbols()
        .filter(|s| s.kind() == SymbolKind::Text && s.is_definition())
        .map(|s| (s.address(), s.name_bytes().unwrap_or_default()))
}

fn section<'a>(image: &'a object::File<'a>, name: &str) -> Result<&'a [u8]> {
    Ok(image
        .section_by_name(name)
        .ok_or_else(|| format!("missing {name} section"))?
        .data()?)
}

fn room(len: usize) -> usize {
    len.next_multiple_of((len.next_power_of_two() / 32).max(4096))
}

fn reservation(output: &Path) -> PathBuf {
    let mut name = output.as_os_str().to_owned();
    name.push(".positions-size");
    name.into()
}

fn relink(
    linker: &linker::Link,
    dir: &Path,
    data: &[u8],
    size: usize,
    image: &object::File,
    lines: &[u8],
) -> Result<()> {
    let mut table = data.to_vec();
    table.resize(size, 0);
    linker.link(dir, &table)?;
    let second = fs::read(&linker.output)?;
    let final_image = object::File::parse(&*second)?;
    if final_image
        .section_by_name(".text")
        .map(|s| (s.address(), s.size()))
        != image
            .section_by_name(".text")
            .map(|s| (s.address(), s.size()))
        || !symbols(image).eq(symbols(&final_image))
        || lines != section(&final_image, "go_lines")?
    {
        return Err("linking the Go position table changed the code or source layout".into());
    }
    let section = final_image
        .section_by_name("go_pc")
        .ok_or("position section missing after linking")?;
    let at = section
        .data()?
        .windows(data.len())
        .position(|part| part == data)
        .ok_or("position table missing after linking")?;
    if final_image.format() == object::BinaryFormat::Pe {
        let width = final_image
            .architecture()
            .address_size()
            .ok_or("unknown PE pointer width")?
            .bytes();
        if !(section.address() + at as u64).is_multiple_of(u64::from(width)) {
            return Err("unaligned COFF position table".into());
        }
    }
    Ok(())
}

fn link(dir: &Path) -> Result<()> {
    let linker = linker::Link::requested()?;
    let output = &linker.output;
    let reservation = reservation(output);
    let reserved = fs::read_to_string(&reservation)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let start = Instant::now();
    linker.link(dir, &vec![0; reserved])?;
    let linked = Instant::now();
    let first = fs::read(output)?;
    let image = object::File::parse(&*first)?;
    if image.section_by_name("go_lines").is_none() {
        return linker.link_without_positions();
    }
    let text = image.section_by_name(".text").ok_or("missing code")?;
    let base = if image.format() == object::BinaryFormat::Pe {
        image.relative_address_base()
    } else {
        image
            .segments()
            .find(|s| s.file_range().1 != 0)
            .ok_or("missing load segment")?
            .address()
    };
    let mut index = Index {
        base,
        text: text.address(),
        end: text.address() + text.size(),
        frames: vec![[0; 3]],
        ids: HashMap::new(),
        spans: Vec::new(),
    };
    let lines = section(&image, "go_lines")?;
    let sources = Sources::read(lines)?;
    linker.positions(&first, &mut index, &sources)?;
    let Some(data) = index.encode()? else {
        eprintln!("go2rust: This program's crash reports will leave out Go function names and Go lines, because the linker found none in it. If it still has Rust that go2rust wrote, build with debug = \"line-tables-only\" or more debug information and strip only after linking.");
        return linker.strip();
    };
    let encoded = Instant::now();
    let size = room(data.len());
    let table = image
        .section_by_name("go_pc")
        .and_then(|s| s.file_range())
        .ok_or("missing position section")?;
    let relinked = size != reserved || !linker.can_fill();
    if relinked {
        relink(&linker, dir, &data, size, &image, lines)?;
        fs::write(reservation, size.to_string())?;
    } else {
        linker.fill(&first, table.0 as usize, &data)?;
    }
    linker.strip()?;
    if let Some(stats) = std::env::var_os("GO2RUST_LINK_STATS") {
        fs::write(
            stats,
            format!(
                "first {:?}, table {:?}, {} {:?}, {} bytes for {} frames, {} PC runs, {} source bytes for {} functions\n",
                linked - start,
                encoded - linked,
                if relinked {
                    "relink and verify"
                } else {
                    "fill"
                },
                encoded.elapsed(),
                data.len(),
                index.frames.len(),
                (data.len() - HEADER - 12 * index.frames.len()) / 8,
                lines.len(),
                sources.functions
            ),
        )?;
    }
    Ok(())
}

pub fn withheld() -> bool {
    let Some(withheld) = flags::withheld_here() else {
        return false;
    };
    let why = match withheld {
        flags::Withheld::PathsRewritten => "which are found by the paths that the compiler flag --remap-path-prefix rewrites. To keep them, shorten the paths with trim-paths = \"object\" in the program's Cargo profile instead.".to_owned(),
        flags::Withheld::FlagsMissing(missing) => format!(
            "which could be wrong without these compiler flags: {}. To get them back, run cargo in the program's folder, whose .cargo/config.toml sets the flags. If RUSTFLAGS or your own Cargo configuration replaces them, add them there.",
            missing.join(" ")
        ),
    };
    println!("cargo:warning=This program's crash reports will leave out Go function names and Go lines, {why}");
    true
}

pub fn build() -> Result<()> {
    if std::env::args_os().len() == 1 {
        return linker::install();
    }
    let dir = std::env::temp_dir().join(format!("go2rust-link-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = link(&dir);
    fs::remove_dir_all(dir)?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_go_names_are_not_runtime_frames() {
        for name in ["main::main_go::closure", "main::main_go::enclosure()", "main::main_go::once_calls_", "main::main_go::run_defers_panicking_now"] {
            assert_eq!(source::frame_flags(name, Some("app/main_go.rs")), 0, "{name}");
        }
    }

    #[test]
    fn abbreviated_and_generic_frames() {
        for name in ["{closure#0}<isize>", "m::apply::<(i32, i32)>::{closure#0}", "m::apply::<dyn Fn<(i32, i32)>>::{closure#0}"] {
            assert_eq!(source::frame_flags(name, None), CLOSURE, "{name}");
        }
        assert_eq!(source::frame_flags("run_defers_panicking_", Some("rt/src/panic.rs")), into_go("run_defers_panicking_"));
        assert_eq!(source::frame_flags("run_defers_exiting_", Some(r"rt\src\panic.rs")), into_go("run_defers_exiting_"));
        assert_eq!(source::frame_flags("run_defers_panicking_", Some("app/panic_go.rs")), 0);
    }

    #[test]
    fn a_closure_among_the_type_arguments_does_not_make_a_closure() {
        for (name, marker) in [
            ("gort::native::sync::once_func_runs_<tuple$<>,gort::native::sync::OnceFunc::closure$0::closure_env$0>()", "once_func_runs_"),
            ("gort::native::sync::group_panics_<tuple$<>,gort::native::sync::impl$6::Go::closure$0::closure$0::closure$0::closure_env$0>()", "group_panics_"),
        ] {
            assert_eq!(source::frame_flags(name, Some(r"rt\src\native\sync.rs")), into_go(marker), "{name}");
        }
        let nested = "main::main_go::f::closure$0::closure_env$0";
        assert_eq!(source::frame_flags(&format!("main::main_go::each<{nested}>()"), Some("app/main_go.rs")), 0);
        assert_eq!(source::frame_flags(&format!("main::main_go::each::closure$0<{nested}>()"), Some("app/main_go.rs")), CLOSURE);
    }

    fn into_go(name: &str) -> u32 {
        CALLS_GO | source::call_into_go(name).unwrap()
    }

    #[test]
    fn runtime_frames_use_the_complete_symbol() {
        assert_eq!(source::frame_flags("gort::func::through_method_()", Some("src/func.rs")), METHOD);
        assert_eq!(source::frame_flags("gort::func::through_method_<closure$0>()", Some("src/func.rs")), METHOD);
        assert_eq!(source::frame_flags("through_method_()", Some("app/func_go.rs")), 0);
        assert_eq!(source::frame_flags("gort::panic::run_defers_exiting_()", None), into_go("run_defers_exiting_"));
        assert_eq!(source::frame_flags("run_defers_exiting_", Some("app/main_go.rs")), 0);
        assert_eq!(source::frame_flags("gort::sched::coroutine_starts_<closure$0>()", None), into_go("coroutine_starts_"));
        assert_eq!(source::frame_flags("gort::native::sync::once_calls_<closure$0>()", None), into_go("once_calls_"));
        assert_eq!(source::frame_flags("once_calls_<closure$0>()", Some(r"rt\src\native\sync.rs")), into_go("once_calls_"));
        assert_eq!(source::frame_flags("main::sync::once_calls_()", Some("native/sync.rs")), 0);
        assert_eq!(source::frame_flags("main::main_go::closure::closure$0()", None), source::CLOSURE);
        assert_eq!(source::frame_flags("main::main_go::f::{{closure}}", None), source::CLOSURE);
    }

    fn index() -> Index {
        Index {
            base: 0x1_0000_3000,
            text: 0x1_0000_4000,
            end: 0x1_0000_8000,
            frames: vec![[0; 3]],
            ids: HashMap::new(),
            spans: vec![],
        }
    }

    #[test]
    fn symbols_without_source_positions_make_no_table() {
        let mut idx = index();
        let runner = idx.frame(0, CALLS_GO | 1, 0, 0);
        idx.span(idx.text, idx.text + 16, runner);
        assert!(idx.encode().unwrap().is_none());
    }

    #[test]
    fn inline_chain_and_gap_survive_relocation() {
        let mut idx = index();
        let outer = idx.frame(7, 0, 0, 0);
        let inner = idx.frame(9, CLOSURE, outer, 8);
        let text = idx.text;
        idx.span(text + 32, text + 48, inner);
        idx.span(text + 8, text + 12, inner);
        idx.span(text + 12, text + 16, inner);
        let data = idx.encode().unwrap().unwrap();
        assert_eq!(&data[..4], b"GOP4");
        let words: Vec<_> = data[4..]
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_le_bytes)
            .collect();
        assert_eq!(
            words,
            [
                4096,
                3,
                4,
                0,
                0,
                0,
                7,
                0,
                0,
                CLOSURE | 9,
                outer,
                8,
                8,
                inner,
                16,
                0,
                32,
                inner,
                48,
                0
            ]
        );
    }
}
