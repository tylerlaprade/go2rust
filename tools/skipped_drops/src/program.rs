use crate::stubs::stubs;
use object::{Object, ObjectSection, ObjectSymbol};
use std::collections::BTreeMap;

pub struct Program {
    functions: BTreeMap<u64, String>,
    named: BTreeMap<String, u64>,
    stubs: BTreeMap<u64, String>,
    sections: Vec<(u64, Vec<u8>)>,
}

type Error = Box<dyn std::error::Error>;

impl Program {
    pub fn read(path: &str) -> Result<Program, Error> {
        let file = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let object = object::File::parse(&*file)?;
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
        Ok(Program { functions, named, stubs: stubs(&file, &object)?, sections })
    }

    #[cfg(test)]
    pub fn made_of(functions: &[(&str, u32)]) -> Program {
        let at = |i: usize| 4 * i as u64;
        Program {
            functions: functions.iter().enumerate().map(|(i, (name, _))| (at(i), name.to_string())).collect(),
            named: BTreeMap::new(),
            stubs: BTreeMap::new(),
            sections: vec![(0, functions.iter().flat_map(|(_, instruction)| instruction.to_le_bytes()).collect())],
        }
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
