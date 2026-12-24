use super::{Architecture, Index, Link, OsString, Path, PathBuf, Result, Sources, Target, env, fs};
use crate::{CLOSURE, DEFER, PANIC};
use pdb_addr2line::{
    ContextPdbData,
    pdb::{FallibleIterator, PDB, SymbolData},
};
use std::collections::BTreeMap;

pub fn install(dir: &Path) -> Result<()> {
    let target = env::var("TARGET")?;
    let tool = find_msvc_tools::find_tool(&target, "link.exe").ok_or("MSVC linker not found")?;
    let mut path = env::var_os("PATH").ok_or("missing PATH")?;
    for (k, v) in tool.env() {
        if k.eq_ignore_ascii_case("PATH") {
            path.clone_from(v);
        } else if k.eq_ignore_ascii_case("LIB") {
            println!("cargo:rustc-env=LIB={}", v.to_string_lossy());
        }
    }
    let path = env::join_paths(std::iter::once(dir.to_owned()).chain(env::split_paths(&path)))?;
    println!("cargo:rustc-env=PATH={}", path.to_string_lossy());
    println!(
        "cargo:rustc-env=VCINSTALLDIR={}",
        tool.path().parent().unwrap().display()
    );
    println!(
        "cargo:rustc-env=VSCMD_ARG_TGT_ARCH={}",
        match env::var("CARGO_CFG_TARGET_ARCH")?.as_str() {
            "x86_64" => "x64",
            "x86" => "x86",
            "aarch64" => "arm64",
            _ => return Err("unsupported MSVC architecture".into()),
        }
    );
    println!("cargo:rustc-env=GO2RUST_LINK_EXE={}", tool.path().display());
    println!("cargo:rustc-link-arg-bins=/INCLUDE:go2rust_missing_position_table");
    Ok(())
}

fn out(s: &str) -> Option<PathBuf> {
    let s = s.trim().trim_matches('"');
    let (key, value) = s.split_once(':')?;
    if !key.eq_ignore_ascii_case("/out") {
        return None;
    }
    Some(PathBuf::from(value.trim_matches('"')))
}
pub fn requested(arch: Architecture, args: Vec<OsString>) -> Result<Link> {
    let command = PathBuf::from(env::var_os("GO2RUST_LINK_EXE").ok_or("missing MSVC linker")?);
    for arg in &args {
        let arg = arg.to_string_lossy();
        let output = if let Some(path) = arg.strip_prefix('@') {
            let data = fs::read(path)?;
            let units: Vec<_> = data
                .as_chunks::<2>()
                .0
                .iter()
                .copied()
                .map(u16::from_le_bytes)
                .collect();
            String::from_utf16(&units)?.lines().find_map(out)
        } else {
            out(&arg)
        };
        if let Some(output) = output {
            return Ok(Link {
                target: Target::Windows,
                arch,
                command,
                args,
                output,
            });
        }
    }
    Err("missing MSVC /OUT argument".into())
}

pub fn positions(exe: &Path, index: &mut Index, sources: &Sources) -> Result<()> {
    let base = index.base;
    let mut pdb = PDB::open(fs::File::open(exe.with_extension("pdb"))?)?;
    let map = pdb.address_map()?;
    let info = pdb.debug_information()?;
    let mut modules = info.modules()?;
    let mut rows = Vec::new();
    let mut add_row = |line: pdb_addr2line::pdb::LineInfo| {
        if let Some(rva) = line.offset.to_rva(&map) {
            rows.push(rva.0);
            if let Some(n) = line.length {
                rows.push(rva.0.saturating_add(n));
            }
        }
    };
    while let Some(module) = modules.next()? {
        let Some(data) = pdb.module_info(&module)? else {
            continue;
        };
        let program = data.line_program()?;
        let mut lines = program.lines();
        while let Some(line) = lines.next()? {
            add_row(line);
        }
        let sites: BTreeMap<_, _> = data
            .inlinees()?
            .map(|item| Ok((item.index(), item)))
            .collect()?;
        if sites.is_empty() {
            continue;
        }
        let mut proc = None;
        let mut symbols = data.symbols()?;
        while let Some(symbol) = symbols.next()? {
            let parsed = symbol.parse();
            if let Ok(SymbolData::Procedure(p)) = parsed {
                proc = Some((p.offset, p.end));
            } else if let Ok(SymbolData::InlineSite(site)) = parsed {
                let Some((offset, end)) = proc else { continue };
                if symbol.index() >= end {
                    continue;
                }
                if let Some(info) = sites.get(&site.inlinee) {
                    let mut lines = info.lines(offset, &site);
                    while let Some(line) = lines.next()? {
                        add_row(line);
                    }
                }
            }
        }
    }
    rows.sort_unstable();
    rows.dedup();
    use std::io::Write;
    let mut log = fs::File::create(PathBuf::from(env::var_os("TRACE_DIR").unwrap()).join("frames.txt"))?;
    let data = ContextPdbData::try_from_pdb(pdb)?;
    let ctx = data.make_context()?;
    for (i, &start) in rows.iter().enumerate() {
        let Some(loc) = ctx.find_frames(start)? else {
            continue;
        };
        let mut id = 0;
        for frame in loc.frames.iter().rev() {
            let Some(name) = frame.file.as_deref() else {
                continue;
            };
            let file = Path::new(name);
            let (Some(dir), Some(name)) =
                (file.parent().and_then(Path::file_name), file.file_name())
            else {
                continue;
            };
            let key = format!("{}/{}", dir.to_string_lossy(), name.to_string_lossy());
            let source = sources
                .files
                .get(&key)
                .map_or(0, |&n| sources.lookup(n, frame.line.unwrap_or(0).into()));
            let name = frame.function.as_deref().unwrap_or("");
            if key.contains("methods_with") || key.contains("call_stacks") || key.ends_with("/main_go.rs") {
                writeln!(log, "{:x} {:x} {} {} {} {}", start, loc.end_rva.unwrap_or(start), key, frame.line.unwrap_or(0), source, name)?;
            }
            let flags = if name.contains("run_defers_panicking") {
                PANIC | DEFER
            } else if name.contains("run_defers") {
                DEFER
            } else if name.contains("closure") {
                CLOSURE
            } else {
                0
            };
            id = index.frame(
                source,
                flags,
                id,
                (base + u64::from(loc.start_rva)).wrapping_sub(index.text) as u32,
            );
        }
        let next = rows.get(i + 1).copied().unwrap_or(u32::MAX);
        let end = next.min(loc.end_rva.unwrap_or(next));
        if end > start {
            index.span(base + u64::from(start), base + u64::from(end), id);
        }
    }
    Ok(())
}
