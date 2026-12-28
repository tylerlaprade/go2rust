use super::{Index, Result, Sources, dwarf, run, strip};
use object::{Architecture, BinaryFormat, Endianness, SectionKind};
use std::ffi::OsString;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

mod darwin;
#[cfg(windows)]
mod windows;

pub enum Target {
    Darwin,
    Linux,
    #[cfg(windows)]
    Windows,
}

const REQUIRED: &str = "go2rust-missing-position-table.o";

pub fn install() -> Result<()> {
    let os = env::var("CARGO_CFG_TARGET_OS")?;
    let arch = env::var("CARGO_CFG_TARGET_ARCH")?;
    let out = env::var_os("OUT_DIR").unwrap();
    let dir = Path::new(&out).join(&arch).join(&os);
    fs::create_dir_all(&dir)?;
    let script = env::current_exe()?;
    let install = |name: &str| -> Result<()> {
        let link = dir.join(name);
        if link.is_file() {
            fs::remove_file(&link)?;
        }
        fs::hard_link(&script, link)?;
        Ok(())
    };
    match os.as_str() {
        "macos" | "linux" => {
            let flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
            let driver = flags
                .split('\u{1f}')
                .rev()
                .find_map(|s| {
                    s.strip_prefix("-Clinker=")
                        .or_else(|| s.strip_prefix("linker="))
                })
                .map(OsString::from)
                .or_else(|| env::var_os("RUSTC_LINKER"))
                .unwrap_or_else(|| "cc".into());
            let clang = os == "macos"
                || Command::new(&driver)
                    .arg("--version")
                    .output()?
                    .stdout
                    .windows(5)
                    .any(|s| s == b"clang");
            if clang {
                for name in ["ld", "ld.lld", "ld.bfd", "ld.gold", "ld.mold"] {
                    install(name)?;
                }
                println!("cargo:rustc-link-arg-bins=-B{}", dir.display());
            } else {
                install("coordinate")?;
                println!("cargo:rustc-link-arg-bins=-wrapper");
                println!(
                    "cargo:rustc-link-arg-bins={}",
                    dir.join("coordinate").display()
                );
            }
            println!("cargo:rustc-link-arg-bins=-Wl,{REQUIRED}");
        }
        #[cfg(windows)]
        "windows" => {
            install("link.exe")?;
            windows::install(&dir)?;
        }
        _ if env::var("TARGET")? != env::var("HOST")? => {
            println!("cargo:rustc-link-arg-bins={REQUIRED}");
        }
        _ => return Err(format!("no position linker for {os}/{arch}").into()),
    }
    Ok(())
}

pub struct Link {
    target: Target,
    arch: Architecture,
    command: PathBuf,
    args: Vec<OsString>,
    strip: Vec<OsString>,
    pub output: PathBuf,
}

impl Link {
    pub fn requested() -> Result<Self> {
        let exe = env::current_exe()?;
        let mut args: Vec<_> = env::args_os().skip(1).collect();
        let dir = exe.parent().ok_or("missing linker directory")?;
        let arch = match dir
            .parent()
            .and_then(Path::file_name)
            .and_then(|a| a.to_str())
        {
            Some("x86_64") => Architecture::X86_64,
            Some("aarch64") => Architecture::Aarch64,
            Some("x86") => Architecture::I386,
            Some("arm") => Architecture::Arm,
            other => return Err(format!("unsupported architecture {other:?}").into()),
        };
        let target = match dir.file_name().and_then(|s| s.to_str()) {
            Some("macos") => Target::Darwin,
            Some("linux") => Target::Linux,
            #[cfg(windows)]
            Some("windows") => return windows::requested(arch, args),
            other => return Err(format!("unknown linker target {other:?}").into()),
        };
        let marker = args
            .iter()
            .position(|s| s == REQUIRED)
            .ok_or("missing go2rust linker arguments")?;
        args.remove(marker);
        let strip = match target {
            Target::Linux => args.extract_if(.., |a| a == "--strip-all" || a == "-s").collect(),
            Target::Darwin => vec![],
            #[cfg(windows)]
            Target::Windows => vec![],
        };
        let output = args
            .windows(2)
            .find(|p| p[0] == "-o")
            .map(|p| PathBuf::from(&p[1]))
            .ok_or("linker did not specify output")?;
        let command = match exe.file_name().and_then(|s| s.to_str()) {
            Some("coordinate") => PathBuf::from(args.remove(0)),
            Some(name @ ("ld" | "ld.lld" | "ld.bfd" | "ld.gold" | "ld.mold")) => {
                PathBuf::from(name)
            }
            name => return Err(format!("unknown linker {name:?}").into()),
        };
        Ok(Self {
            target,
            arch,
            command,
            args,
            strip,
            output,
        })
    }

    pub fn link(&self, dir: &Path, data: &[u8]) -> Result<()> {
        let mut cmd = Command::new(&self.command);
        cmd.args(&self.args);
        let path = dir.join("positions.o");
        let (format, name) = match self.target {
            Target::Darwin => {
                fs::write(&path, data)?;
                return run(cmd.args(["-sectcreate", "__DATA", "go_pc"]).arg(path));
            }
            Target::Linux => (BinaryFormat::Elf, "go_pc"),
            #[cfg(windows)]
            Target::Windows => (BinaryFormat::Coff, "go_pc$m"),
        };
        let mut o = object::write::Object::new(format, self.arch, Endianness::Little);
        let section = o.add_section(vec![], name.as_bytes().to_vec(), SectionKind::ReadOnlyData);
        let align = self
            .arch
            .address_size()
            .ok_or("unknown target pointer width")?
            .bytes();
        o.set_section_data(section, data, u64::from(align));
        if format == BinaryFormat::Coff {
            cmd.args(["/INCREMENTAL:NO", "/OPT:NOICF"]);
            o.set_mangling(object::write::Mangling::None);
        } else {
            cmd.arg("--undefined=go2rust_missing_position_table");
        }
        for (name, value) in [
            ("go2rust_missing_position_table", 0),
            ("go2rust_positions", 0),
            ("go2rust_positions_end", data.len() as u64),
        ] {
            if format == BinaryFormat::Coff || name == "go2rust_missing_position_table" {
                o.add_symbol(object::write::Symbol {
                    name: name.as_bytes().to_vec(),
                    value,
                    size: 0,
                    kind: object::SymbolKind::Data,
                    scope: object::SymbolScope::Linkage,
                    weak: false,
                    section: object::write::SymbolSection::Section(section),
                    flags: object::SymbolFlags::None,
                });
            }
        }
        if format == BinaryFormat::Elf {
            use object::elf;
            o.section_mut(section).flags = object::SectionFlags::Elf {
                sh_type: elf::SHT_PROGBITS,
                sh_flags: elf::SHF_ALLOC | elf::SHF_WRITE,
            };
            o.add_section(vec![], b".note.GNU-stack".to_vec(), SectionKind::Other);
        }
        fs::write(&path, o.write()?)?;
        run(cmd.arg(path))
    }

    pub fn link_without_positions(&self) -> Result<()> {
        let mut cmd = Command::new(&self.command);
        cmd.args(&self.args).args(&self.strip);
        match self.target {
            Target::Darwin | Target::Linux => {}
            #[cfg(windows)]
            Target::Windows => {
                cmd.arg("/ALTERNATENAME:go2rust_missing_position_table=__ImageBase");
            }
        }
        run(&mut cmd)
    }

    pub fn can_fill(&self) -> bool {
        match self.target {
            Target::Darwin => cfg!(target_os = "macos"),
            Target::Linux => true,
            #[cfg(windows)]
            Target::Windows => false,
        }
    }

    pub fn fill(&self, image: &[u8], at: usize, data: &[u8]) -> Result<()> {
        let mut changes = vec![(at, data.to_vec())];
        if matches!(self.target, Target::Darwin) {
            changes.extend(darwin::signature(image, at, data)?);
        }
        let mut file = fs::OpenOptions::new().write(true).open(&self.output)?;
        for (at, data) in changes {
            file.seek(SeekFrom::Start(at as u64))?;
            file.write_all(&data)?;
        }
        Ok(())
    }

    pub fn strip(&self) -> Result<()> {
        if !self.strip.is_empty() {
            fs::write(&self.output, strip::loaded(fs::read(&self.output)?)?)?;
        }
        Ok(())
    }

    pub fn positions(&self, bytes: &[u8], index: &mut Index, sources: &Sources) -> Result<()> {
        match self.target {
            Target::Darwin => darwin::read(bytes, index, sources),
            Target::Linux => dwarf::read(bytes, index, sources),
            #[cfg(windows)]
            Target::Windows => windows::positions(&self.output, index, sources),
        }
    }
}
