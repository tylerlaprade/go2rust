use crate::{Index, Result, Sources, dwarf};
use object::read::archive::ArchiveFile;
use object::read::macho::{LoadCommandVariant, MachHeader};
use object::{Endianness, Object, ObjectSymbol, ReadCache, ReadRef, macho};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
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
        let symbols = members
            .entry(obj.member().map(<[u8]>::to_vec))
            .or_insert_with(Symbols::new);
        symbols.insert(sym.name(), (sym.address(), sym.size()));
    }
    let mut objects = Vec::new();
    for (path, mut members) in files {
        let file = File::open(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
        if let Some(symbols) = members.remove(&None) {
            objects.push((path, (0, file.metadata()?.len()), symbols));
        } else {
            let file = ReadCache::new(file);
            let archive = ArchiveFile::parse(&file)?;
            for member in archive.members() {
                let member = member?;
                if let Some(symbols) = members.remove(&Some(member.name().to_vec())) {
                    objects.push((path, member.file_range(), symbols));
                }
            }
        }
        if !members.is_empty() {
            return Err(format!("missing object in {}", path.display()).into());
        }
    }
    index.collect(&objects, |(path, (start, size), symbols), part| {
        let file = ReadCache::new(File::open(path)?);
        read_object(file.range(*start, *size), symbols, part, sources)
    })
}

fn read_object<'a, R: ReadRef<'a>>(
    data: R,
    symbols: &Symbols,
    index: &mut Index,
    sources: &Sources,
) -> Result<()> {
    let object = object::File::parse(data)?;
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
    let dwarf = dwarf::load(&object)?;
    let mut units = dwarf.units();
    while let Some(header) = units.next()? {
        dwarf::read_unit(&dwarf, header, index, sources, resolve)?;
    }
    Ok(())
}

fn number(bytes: &[u8], at: usize) -> Option<usize> {
    let word = bytes.get(at..at + 4)?.try_into().ok()?;
    usize::try_from(u32::from_be_bytes(word)).ok()
}

pub fn signature(image: &[u8], at: usize, data: &[u8]) -> Result<Vec<(usize, Vec<u8>)>> {
    const DIRECTORY: usize = 0xfade_0c02;
    const SHA256: u8 = 2;
    let header = macho::MachHeader64::<Endianness>::parse(image, 0)?;
    let endian = header.endian()?;
    let mut commands = header.load_commands(endian, image, 0)?;
    let mut start = None;
    while let Some(command) = commands.next()? {
        if let LoadCommandVariant::LinkeditData(c) = command.variant()? {
            if c.cmd.get(endian) == macho::LC_CODE_SIGNATURE {
                start = Some(c.dataoff.get(endian) as usize);
            }
        }
    }
    let Some(start) = start else {
        return Ok(vec![]);
    };
    let read = || {
        let blobs = number(image, start + 8)?;
        let mut changes = Vec::new();
        for blob in 0..blobs {
            let directory = start + number(image, start + 12 + 8 * blob + 4)?;
            if number(image, directory)? != DIRECTORY {
                continue;
            }
            let hashes = directory + number(image, directory + 16)?;
            let limit = number(image, directory + 32)?;
            let &[size, kind, _, page] = image.get(directory + 36..directory + 40)? else {
                return None;
            };
            if kind != SHA256 || size != 32 {
                return None;
            }
            let end = at + data.len();
            for n in at >> page..=(end - 1) >> page {
                let from = n << page;
                let to = (from + (1 << page)).min(limit);
                let mut bytes = image.get(from..to)?.to_vec();
                let (first, last) = (at.max(from), end.min(to));
                bytes[first - from..last - from].copy_from_slice(&data[first - at..last - at]);
                changes.push((hashes + 32 * n, sha256(&bytes).to_vec()));
            }
        }
        (!changes.is_empty()).then_some(changes)
    };
    read().ok_or_else(|| "unknown code signature in the linker's output".into())
}

#[cfg(target_os = "macos")]
fn sha256(data: &[u8]) -> [u8; 32] {
    extern "C" {
        fn CC_SHA256(data: *const u8, len: u32, digest: *mut u8) -> *mut u8;
    }
    let mut digest = [0; 32];
    unsafe { CC_SHA256(data.as_ptr(), data.len() as u32, digest.as_mut_ptr()) };
    digest
}

#[cfg(not(target_os = "macos"))]
fn sha256(_: &[u8]) -> [u8; 32] {
    unreachable!("only a Mac fills in a Mac program's positions")
}
