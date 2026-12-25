use object::macho::MachHeader64;
use object::read::macho::{MachHeader, Section as _};
use object::{BinaryFormat, LittleEndian, Object, ObjectSection, ObjectSymbol, ObjectSymbolTable, RelocationTarget};
use std::collections::BTreeMap;

type Error = Box<dyn std::error::Error>;

fn of_mach_o(file: &[u8]) -> Result<BTreeMap<u64, String>, Error> {
    let header = MachHeader64::<LittleEndian>::parse(file, 0)?;
    let endian = LittleEndian;
    let (mut symbols, mut indirect, mut found) = (None, Vec::new(), BTreeMap::new());
    let mut commands = header.load_commands(endian, file, 0)?;
    while let Some(command) = commands.next()? {
        if let Some(table) = command.symtab()? {
            symbols = Some(table.symbols::<MachHeader64<_>, _>(endian, file)?);
        }
        if let Some(table) = command.dysymtab()? {
            let start = table.indirectsymoff.get(endian) as usize;
            let entries = &file[start..start + 4 * table.nindirectsyms.get(endian) as usize];
            indirect = entries.as_chunks::<4>().0.iter().map(|w| u32::from_le_bytes(*w)).collect();
        }
    }
    let symbols = symbols.ok_or("no symbol table")?;
    let mut commands = header.load_commands(endian, file, 0)?;
    while let Some(command) = commands.next()? {
        let Some((segment, data)) = command.segment_64()? else { continue };
        for section in object::read::macho::Segment::sections(segment, endian, data)? {
            if section.name() != b"__stubs" {
                continue;
            }
            let (first, size) = (section.reserved1.get(endian) as usize, u64::from(section.reserved2.get(endian)));
            for i in 0..section.size.get(endian) / size {
                let symbol = symbols.symbol(object::SymbolIndex(indirect[first + i as usize] as usize))?;
                let name = object::read::macho::Nlist::name(symbol, endian, symbols.strings())?;
                found.insert(section.addr.get(endian) + i * size, String::from_utf8_lossy(name).into_owned());
            }
        }
    }
    Ok(found)
}

const PAGE: u64 = 4096;

fn page_loaded(at: u64, instruction: u32) -> Option<u64> {
    let pages = i64::from(((instruction >> 5 & 0x7_ffff) << 2 | instruction >> 29 & 3) << 11) << 32 >> 43;
    (instruction & 0x9f00_0000 == 0x9000_0000).then(|| (at & !(PAGE - 1)).wrapping_add_signed(pages * PAGE as i64))
}

fn offset_loaded(instruction: u32) -> Option<u64> {
    (instruction & 0xffc0_0000 == 0xf940_0000).then_some(u64::from(instruction >> 10 & 0xfff) * 8)
}

fn of_elf(object: &object::File) -> Result<BTreeMap<u64, String>, Error> {
    let symbols = object.dynamic_symbol_table().ok_or("no table of dynamic symbols")?;
    let mut slots = BTreeMap::new();
    for (slot, relocation) in object.dynamic_relocations().ok_or("no dynamic relocations")? {
        if let RelocationTarget::Symbol(index) = relocation.target() {
            slots.insert(slot, symbols.symbol_by_index(index)?.name()?.to_string());
        }
    }
    let mut found = BTreeMap::new();
    for section in object.sections().filter(|s| s.name().is_ok_and(|name| name.starts_with(".plt"))) {
        let words = section.data()?.as_chunks::<4>().0;
        for (i, pair) in words.windows(2).enumerate() {
            let [first, second] = [pair[0], pair[1]].map(u32::from_le_bytes);
            let at = section.address() + 4 * i as u64;
            let slot = page_loaded(at, first).zip(offset_loaded(second)).map(|(page, offset)| page + offset);
            if let Some(name) = slot.and_then(|slot| slots.get(&slot)) {
                found.insert(at, name.clone());
            }
        }
    }
    Ok(found)
}

pub fn stubs(file: &[u8], object: &object::File) -> Result<BTreeMap<u64, String>, Error> {
    match object.format() {
        BinaryFormat::MachO => of_mach_o(file),
        BinaryFormat::Elf => of_elf(object),
        other => Err(format!("a program in the {other:?} format").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stub_loads_the_slot_its_two_instructions_name() {
        for (at, first, second, slot) in [
            (0x10_020, 0xb000_0110, 0xf942_0a11, 0x31_410),
            (0x10_020, 0xf0ff_fff0, 0xf940_0211, 0xf_000),
            (0x10_020, 0x9000_0010, 0xf947_fe11, 0x10_ff8),
        ] {
            assert_eq!(page_loaded(at, first).zip(offset_loaded(second)).map(|(page, offset)| page + offset), Some(slot));
        }
        assert_eq!(page_loaded(0, 0xd503_201f), None);
    }
}
