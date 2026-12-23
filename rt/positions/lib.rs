use object::{Object, ObjectSection, ObjectSegment, ObjectSymbol, SymbolKind};
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

mod dwarf;
mod linker;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[path = "../src/lines/source.rs"]
pub mod source;
use source::{CLOSURE, DEFER, PANIC};

#[derive(Default)]
struct Sources {
    files: HashMap<String, usize>,
    rows: Vec<Vec<(u32, u32)>>,
    functions: usize,
}

impl Sources {
    fn read(data: &[u8]) -> Result<Self> {
        let mut sources = Self::default();
        sources.rows.push(Vec::new());
        let mut id = 0;
        for (key, table) in source::tables(data) {
            sources.functions += table.funcs.len();
            let mut rows = Vec::new();
            for r in table.runs {
                id += 1;
                if id >= PANIC {
                    return Err("too many Go locations".into());
                }
                rows.push((r.rust_line, if r.func.is_some() { id } else { 0 }));
            }
            sources.files.insert(key.to_owned(), sources.rows.len());
            sources.rows.push(rows);
        }
        Ok(sources)
    }
    fn lookup(&self, file: usize, line: u64) -> u32 {
        let Some(rows) = self.rows.get(file) else {
            return 0;
        };
        let end = rows.partition_point(|r| u64::from(r.0) <= line);
        rows[..end].last().map_or(0, |r| r.1)
    }
}

type Frame = [u32; 3];
struct Index {
    indexing: std::time::Duration,
    base: u64,
    text: u64,
    end: u64,
    frames: Vec<Frame>,
    ids: HashMap<Frame, u32>,
    spans: Vec<(u32, u32, u32)>,
}

impl Index {
    fn frame(&mut self, source: u32, flags: u32, parent: u32, entry: u32) -> u32 {
        if source == 0 && flags & DEFER == 0 {
            return parent;
        }
        let frame = [source | flags, parent, entry];
        *self.ids.entry(frame).or_insert_with(|| {
            self.frames.push(frame);
            self.frames.len() as u32 - 1
        })
    }
    fn span(&mut self, start: u64, end: u64, id: u32) {
        if id != 0 && start >= self.text && end <= self.end {
            self.spans
                .push(((start - self.text) as u32, (end - self.text) as u32, id));
        }
    }
    fn encode(&mut self) -> Result<Vec<u8>> {
        if self.end - self.base > u64::from(u32::MAX) {
            return Err("code exceeds 32-bit image offsets".into());
        }
        if !self
            .spans
            .iter()
            .any(|&(_, _, id)| self.frames[id as usize][0] & (PANIC - 1) != 0)
        {
            return Err("no Go source positions found. Build with line-tables-only or more debug information and strip only after linking".into());
        }
        self.spans.sort_unstable();
        let mut data = source::MAGIC.to_vec();
        let mut put = |v: u32| data.extend_from_slice(&v.to_le_bytes());
        put((self.text - self.base) as u32);
        put(self.frames.len() as u32);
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
        Ok(data)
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

fn link(dir: &Path) -> Result<()> {
    let linker = linker::Link::requested()?;
    let output = &linker.output;
    let start = Instant::now();
    linker.link(dir, &[0])?;
    let linked = Instant::now();
    let first = fs::read(output)?;
    let image = object::File::parse(&*first)?;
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
        indexing: std::time::Duration::ZERO,
        base,
        text: text.address(),
        end: text.address() + text.size(),
        frames: vec![[0; 3]],
        ids: HashMap::new(),
        spans: Vec::new(),
    };
    let lines = section(&image, "go_lines")?;
    let sources = Sources::read(lines)?;
    let reading = Instant::now();
    linker.positions(&first, &mut index, &sources)?;
    let sorting = Instant::now();
    let data = index.encode()?;
    let encoded = Instant::now();
    linker.link(dir, &data)?;
    let verifying = Instant::now();
    let second = fs::read(output)?;
    let final_image = object::File::parse(&*second)?;
    if final_image
        .section_by_name(".text")
        .is_none_or(|s| s.address() != index.text || s.size() != index.end - index.text)
        || !symbols(&image).eq(symbols(&final_image))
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
    let finished = Instant::now();
    if let Some(stats) = std::env::var_os("GO2RUST_LINK_STATS") {
        fs::write(
            stats,
            format!(
                "first {:?}, open image and source records {:?}, DWARF metadata and rows {:?}, assemble spans {:?}, sort and encode {:?}, second link {:?}, verify {:?}, {} bytes for {} frames, {} PC runs, {} source bytes for {} functions\n",
                linked - start,
                reading - linked,
                sorting - reading - index.indexing,
                index.indexing,
                encoded - sorting,
                verifying - encoded,
                finished - verifying,
                data.len(),
                index.frames.len(),
                (data.len() - 12 - 12 * index.frames.len()) / 8,
                lines.len(),
                sources.functions
            ),
        )?;
    }
    Ok(())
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

    fn index() -> Index {
        Index {
            indexing: std::time::Duration::ZERO,
            base: 0x1_0000_3000,
            text: 0x1_0000_4000,
            end: 0x1_0000_8000,
            frames: vec![[0; 3]],
            ids: HashMap::new(),
            spans: vec![],
        }
    }

    #[test]
    fn require_source_positions_even_when_symbols_survive() {
        let mut idx = index();
        let runner = idx.frame(0, DEFER | PANIC, 0, 0);
        idx.span(idx.text, idx.text + 16, runner);
        assert!(idx.encode().is_err());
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
        let data = idx.encode().unwrap();
        assert_eq!(&data[..4], b"GOP1");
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
