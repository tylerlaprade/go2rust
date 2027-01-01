use super::Result;
use object::elf::{FileHeader32, FileHeader64, SHF_ALLOC, SHN_LORESERVE, SHT_NOBITS};
use object::read::elf::{FileHeader, ProgramHeader, SectionHeader};
use object::{Endianness, FileKind};
use std::mem::{offset_of, size_of};

struct Fields {
    sections: usize,
    count: usize,
    names: usize,
    offset: usize,
    word: usize,
}

macro_rules! fields {
    ($header:ident, $section:ident, $word:ty) => {
        Fields {
            sections: offset_of!($header<Endianness>, e_shoff),
            count: offset_of!($header<Endianness>, e_shnum),
            names: offset_of!($header<Endianness>, e_shstrndx),
            offset: offset_of!(object::elf::$section<Endianness>, sh_offset),
            word: size_of::<$word>(),
        }
    };
}

pub fn loaded(image: Vec<u8>) -> Result<Vec<u8>> {
    match FileKind::parse(&*image)? {
        FileKind::Elf64 => {
            cut::<FileHeader64<Endianness>>(image, &fields!(FileHeader64, SectionHeader64, u64))
        }
        FileKind::Elf32 => {
            cut::<FileHeader32<Endianness>>(image, &fields!(FileHeader32, SectionHeader32, u32))
        }
        kind => Err(format!("cannot strip {kind:?}").into()),
    }
}

fn cut<H: FileHeader<Endian = Endianness>>(mut image: Vec<u8>, at: &Fields) -> Result<Vec<u8>> {
    let data = &*image;
    let header = H::parse(data)?;
    let endian = header.endian()?;
    if endian != Endianness::Little {
        return Err("cannot strip a big-endian program".into());
    }
    let sections = header.section_headers(endian, data)?;
    let is_loaded = |s: &H::SectionHeader| s.sh_flags(endian).contains(SHF_ALLOC);
    let kept = 1 + sections.iter().skip(1).take_while(|s| is_loaded(s)).count();
    if sections.iter().skip(kept).any(is_loaded) || kept + 1 >= usize::from(SHN_LORESERVE) {
        return Err("cannot strip a program whose loaded sections are not all first".into());
    }
    let segments = header
        .program_headers(endian, data)?
        .iter()
        .map(|p| p.p_offset(endian).into() + p.p_filesz(endian).into());
    let end = sections[1..kept]
        .iter()
        .filter(|s| s.sh_type(endian) != SHT_NOBITS)
        .map(|s| s.sh_offset(endian).into() + s.sh_size(endian).into())
        .chain(segments)
        .max()
        .ok_or("nothing to load")? as usize;
    let name_index = header.shstrndx(endian, data)? as usize;
    let names = sections
        .get(name_index)
        .ok_or("missing section names")?
        .data(endian, data)?
        .to_vec();
    let entry = size_of::<H::SectionHeader>();
    let table = header.e_shoff(endian).into() as usize;
    let mut headers = data[table..table + kept * entry].to_vec();
    headers.extend(&data[table + name_index * entry..][..entry]);

    let put = |bytes: &mut [u8], at: usize, value: usize, len: usize| {
        bytes[at..at + len].copy_from_slice(&(value as u64).to_le_bytes()[..len]);
    };
    put(&mut headers, kept * entry + at.offset, end, at.word);
    image.truncate(end);
    image.extend(names);
    image.resize(image.len().next_multiple_of(at.word), 0);
    let table = image.len();
    put(&mut image, at.sections, table, at.word);
    put(&mut image, at.count, kept + 1, 2);
    put(&mut image, at.names, kept, 2);
    image.extend(headers);
    Ok(image)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use object::{Object, ObjectSection};
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn a_stripped_program_keeps_its_loaded_sections_and_runs() {
        let whole = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let stripped = loaded(whole.clone()).unwrap();
        let sections = |image: &[u8]| {
            let image = object::File::parse(image).unwrap();
            assert!(image.section_by_name(".text").is_some());
            image
                .sections()
                .filter(|s| s.address() != 0)
                .map(|s| {
                    (
                        s.name().unwrap().to_owned(),
                        s.address(),
                        s.data().unwrap().to_vec(),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert!(sections(&whole) == sections(&stripped));
        let image = object::File::parse(&*stripped).unwrap();
        assert!(image.section_by_name(".debug_line").is_none() && image.symbols().next().is_none());
        assert!(stripped.len() < whole.len() / 2);

        let path = std::env::temp_dir().join(format!("go2rust-stripped-{}", std::process::id()));
        std::fs::write(&path, stripped).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let listed = std::process::Command::new(&path)
            .arg("--list")
            .output()
            .unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(listed.status.success());
        assert!(
            String::from_utf8(listed.stdout)
                .unwrap()
                .contains("a_stripped_program_keeps")
        );
    }
}
