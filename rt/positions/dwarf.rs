use crate::{CLOSURE, DEFER, Index, PANIC, Result};
use gimli::{AttributeValue, Dwarf, EndianSlice, LittleEndian, Unit, constants as dw};
use object::{Object, ObjectSection};
use std::path::Path;

type Reader<'a> = EndianSlice<'a, LittleEndian>;
struct Scope {
    depth: isize,
    flags: u32,
    parent: u32,
    entry: u32,
    start: u64,
    end: u64,
}

fn files<'a>(
    dwarf: &Dwarf<Reader<'a>>,
    unit: &Unit<Reader<'a>>,
    sources: &crate::Sources,
) -> Result<Vec<usize>> {
    let header = unit.line_program.as_ref().unwrap().header();
    let mut files = vec![0; header.file_names().len() + 1];
    let cwd = unit
        .comp_dir
        .as_ref()
        .map_or_else(Default::default, EndianSlice::to_string_lossy);
    for (id, slot) in files.iter_mut().enumerate() {
        let Some(f) = header.file(id as u64) else {
            continue;
        };
        let name = dwarf.attr_string(unit, f.path_name())?;
        let dir = f
            .directory(header)
            .map(|d| dwarf.attr_string(unit, d))
            .transpose()?;
        let path = Path::new(cwd.as_ref())
            .join(
                dir.as_ref()
                    .map_or_else(Default::default, EndianSlice::to_string_lossy)
                    .as_ref(),
            )
            .join(name.to_string_lossy().as_ref());
        let Some(parent) = path.parent().and_then(Path::file_name) else {
            continue;
        };
        let Some(file) = path.file_name() else {
            continue;
        };
        let key = format!("{}/{}", parent.to_string_lossy(), file.to_string_lossy());
        if let Some(n) = sources.files.get(&key) {
            *slot = *n;
        }
        if key == "src/panic.rs" {
            *slot = usize::MAX;
        }
    }
    Ok(files)
}

pub fn read(
    data: &[u8],
    index: &mut Index,
    sources: &crate::Sources,
    resolve: impl Fn(u64) -> Option<u64>,
) -> Result<()> {
    let obj = object::File::parse(data)?;
    let dwarf = Dwarf::load(|id: gimli::SectionId| -> object::Result<_> {
        let data = obj
            .section_by_name(id.name())
            .map(|s| s.data())
            .transpose()?
            .unwrap_or_default();
        Ok(EndianSlice::new(data, LittleEndian))
    })?;
    let mut units = dwarf.units();
    while let Some(header) = units.next()? {
        let unit = dwarf.unit(header)?;
        let Some(program) = unit.line_program.as_ref() else {
            continue;
        };
        let files = files(&dwarf, &unit, sources)?;
        if files.iter().all(|id| *id == 0) {
            continue;
        }
        let lookup = |file: u64, line: u64| {
            sources.lookup(files.get(file as usize).copied().unwrap_or(0), line)
        };
        let mut scopes: Vec<Scope> = vec![];
        let mut parents: Vec<usize> = Vec::new();
        let mut cursor = unit.entries();
        while let Some(e) = cursor.next_dfs()? {
            let inline = e.tag() == dw::DW_TAG_inlined_subroutine;
            if !inline && e.tag() != dw::DW_TAG_subprogram {
                continue;
            }
            let mut ranges = dwarf.die_ranges(&unit, e)?;
            let Some(mut range) = ranges.next()? else {
                continue;
            };
            while parents
                .last()
                .is_some_and(|i| scopes[*i].depth >= e.depth())
            {
                parents.pop();
            }
            let decl = match e.attr_value(dw::DW_AT_abstract_origin) {
                Some(AttributeValue::UnitRef(off)) => Some(unit.entry(off)?),
                _ => None,
            };
            let mut flags = 0;
            if let Some(attr) = decl.as_ref().unwrap_or(e).attr_value(dw::DW_AT_name) {
                let name = dwarf.attr_string(&unit, attr)?;
                flags = match name.slice() {
                    b"run_defers" => DEFER,
                    b"run_defers_panicking" => DEFER | PANIC,
                    n if n.starts_with(b"{closure") => CLOSURE,
                    _ => 0,
                };
            }
            let mut parent = 0;
            if inline {
                if let Some(&p) = parents.last() {
                    let scope = &scopes[p];
                    let file = match e.attr_value(dw::DW_AT_call_file) {
                        Some(AttributeValue::FileIndex(n)) => n,
                        Some(v) => v.udata_value().unwrap_or(0),
                        None => 0,
                    };
                    let line = e
                        .attr_value(dw::DW_AT_call_line)
                        .and_then(|v| v.udata_value())
                        .unwrap_or(0);
                    parent =
                        index.frame(lookup(file, line), scope.flags, scope.parent, scope.entry);
                }
            }
            let entry = resolve(range.begin)
                .unwrap_or(index.text)
                .wrapping_sub(index.text) as u32;
            parents.push(scopes.len());
            loop {
                scopes.push(Scope {
                    depth: e.depth(),
                    flags,
                    parent,
                    entry,
                    start: range.begin,
                    end: range.end,
                });
                let Some(next) = ranges.next()? else { break };
                range = next;
            }
        }

        let mut rows = program.clone().rows();
        let mut decoded = Vec::new();
        while let Some((_, row)) = rows.next_row()? {
            decoded.push((
                row.address(),
                row.file_index(),
                row.line().map_or(0, std::num::NonZero::get),
                row.end_sequence(),
            ));
        }
        let assembling = std::time::Instant::now();
        scopes.sort_unstable_by_key(|s| (s.start, s.depth));
        let mut active: Vec<&Scope> = Vec::new();
        let mut next = 0;
        let mut prev = None;
        for (address, file, line, end_sequence) in decoded {
            if let Some((mut pc, source)) = prev {
                if next > 0 && scopes[next - 1].start > pc {
                    next = 0;
                    active.clear();
                }
                while pc < address {
                    while next < scopes.len() && scopes[next].start <= pc {
                        active.push(&scopes[next]);
                        next += 1;
                    }
                    while active.last().is_some_and(|s| s.end <= pc) {
                        active.pop();
                    }
                    let mut end = scopes.get(next).map_or(address, |s| s.start.min(address));
                    let id = if let Some(s) = active.last() {
                        end = end.min(s.end);
                        index.frame(source, s.flags, s.parent, s.entry)
                    } else {
                        index.frame(source, 0, 0, 0)
                    };
                    if id != 0 {
                        if let Some(start) = resolve(pc) {
                            index.span(start, start + (end - pc), id);
                        }
                    }
                    pc = end;
                }
            }
            prev = if end_sequence {
                None
            } else {
                Some((address, lookup(file, line)))
            };
        }
        index.indexing += assembling.elapsed();
    }
    Ok(())
}
