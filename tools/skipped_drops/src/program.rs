use object::macho::MachHeader64;
use object::read::macho::{MachHeader, MachOFile64, Section as _};
use object::{LittleEndian, Object, ObjectSection, ObjectSymbol};
use std::collections::BTreeMap;

pub struct Program {
    functions: BTreeMap<u64, String>,
    named: BTreeMap<String, u64>,
    stubs: BTreeMap<u64, String>,
    sections: Vec<(u64, Vec<u8>)>,
}

type Error = Box<dyn std::error::Error>;

fn stubs(file: &[u8]) -> Result<BTreeMap<u64, String>, Error> {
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

impl Program {
    pub fn read(path: &str) -> Result<Program, Error> {
        let file = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let object = MachOFile64::<LittleEndian>::parse(&*file)?;
        if object.architecture() != object::Architecture::Aarch64 {
            return Err(format!("{path}: only ARM programs can be read").into());
        }
        let mut functions = BTreeMap::new();
        let mut named = BTreeMap::new();
        for symbol in object.symbols().filter(|s| s.is_definition()) {
            let name = symbol.name()?;
            named.insert(name.trim_start_matches('_').to_string(), symbol.address());
            if symbol.kind() == object::SymbolKind::Text {
                functions.insert(symbol.address(), format!("{:#}", rustc_demangle::demangle(name.strip_prefix('_').unwrap_or(name))));
            }
        }
        let sections = object.sections().filter_map(|s| Some((s.address(), s.data().ok()?.to_vec()))).collect();
        Ok(Program { functions, named, stubs: stubs(&file)?, sections })
    }

    pub fn address_of(&self, name: &str) -> Result<u64, Error> {
        self.named.get(name).copied().ok_or_else(|| format!("the program has no {name}").into())
    }

    pub fn bytes_at(&self, address: u64) -> Result<&[u8], Error> {
        let holds = |(start, data): &&(u64, Vec<u8>)| address >= *start && address < start + data.len() as u64;
        let (start, data) = self.sections.iter().find(holds).ok_or_else(|| format!("nothing at {address:#x}"))?;
        Ok(&data[(address - start) as usize..])
    }

    pub fn instruction_at(&self, address: u64) -> Result<u32, Error> {
        let word = self.bytes_at(address)?.first_chunk().ok_or("a cut instruction")?;
        Ok(u32::from_le_bytes(*word))
    }

    pub fn function_holding(&self, address: u64) -> Result<(u64, u64, &str), Error> {
        let (&start, name) = self.functions.range(..=address).next_back().ok_or_else(|| format!("no function at {address:#x}"))?;
        let end = self.functions.range(address + 1..).next().map_or(u64::MAX, |(&next, _)| next);
        Ok((start, end, name))
    }

    pub fn name_of_callee(&self, address: u64) -> Result<&str, Error> {
        match self.stubs.get(&address) {
            Some(name) => Ok(name),
            None => Ok(self.function_holding(address)?.2),
        }
    }
}
