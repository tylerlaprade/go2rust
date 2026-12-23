use crate::{Index, Result, Sources, dwarf};
use object::{Object, ObjectSymbol};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

type Symbols<'a> = HashMap<&'a [u8], (u64, u64)>;

pub fn read(bytes: &[u8], index: &mut Index, sources: &Sources) -> Result<()> {
    let image = object::File::parse(bytes)?;
    let map = image.object_map();
    let mut files = BTreeMap::new();
    for sym in map.symbols() {
        if sym.size() == 0 || sym.address() < index.text || sym.address() >= index.end {
            continue;
        }
        let obj = sym.object(&map);
        let path = Path::new(std::str::from_utf8(obj.path())?);
        let members = files.entry(path).or_insert_with(BTreeMap::new);
        let symbols = members.entry(obj.member()).or_insert_with(Symbols::new);
        symbols.insert(sym.name(), (sym.address(), sym.size()));
    }
    for (path, mut members) in files {
        let bytes = fs::read(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
        if let Some(symbols) = members.remove(&None) {
            read_object(&bytes, &symbols, index, sources)?;
        } else {
            let archive = object::read::archive::ArchiveFile::parse(&*bytes)?;
            for member in archive.members() {
                let member = member?;
                if let Some(symbols) = members.remove(&Some(member.name())) {
                    read_object(member.data(&*bytes)?, &symbols, index, sources)?;
                }
            }
        }
        if !members.is_empty() {
            return Err(format!("missing object in {}", path.display()).into());
        }
    }
    Ok(())
}

fn read_object(
    bytes: &[u8],
    symbols: &Symbols,
    index: &mut Index,
    sources: &Sources,
) -> Result<()> {
    let object = object::File::parse(bytes)?;
    if object.section_by_name(".debug_line").is_none() {
        return Ok(());
    }
    let mut addresses = Vec::new();
    for sym in object.symbols() {
        if !sym.is_definition() {
            continue;
        }
        let name = sym.name()?;
        let key = match name.rsplit_once(".llvm.") {
            Some((base, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => base,
            _ => name,
        };
        if let Some(&(address, len)) = symbols.get(key.as_bytes()) {
            addresses.push((sym.address(), address, len));
        }
    }
    addresses.sort_unstable();
    let resolve = |pc: u64| {
        let n = addresses.partition_point(|a| a.0 <= pc);
        let &(start, addr, size) = addresses.get(n.checked_sub(1)?)?;
        (pc - start < size).then(|| addr + pc - start)
    };
    dwarf::read(bytes, index, sources, resolve)
}
