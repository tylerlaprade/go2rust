use super::{Index, Result, Sources, dwarf, run};
use object::{Architecture, BinaryFormat, Endianness, SectionKind};
use std::ffi::OsString;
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
            if !clang {
                install("coordinate")?;
                println!("cargo:rustc-link-arg-bins=-wrapper");
                println!(
                    "cargo:rustc-link-arg-bins={}",
                    dir.join("coordinate").display()
                );
            } else if os == "linux" {
                let linker = flags
                    .split('\u{1f}')
                    .filter_map(|v| v.split_once("-fuse-ld=").map(|(_, n)| n))
                    .next_back()
                    .unwrap_or("lld");
                let name = if Path::new(linker).is_absolute() {
                    linker.to_owned()
                } else {
                    format!("ld.{linker}")
                };
                install("coordinate-clang")?;
                println!("cargo:rustc-env=GO2RUST_CLANG_LD={name}");
                println!(
                    "cargo:rustc-link-arg-bins=--ld-path={}",
                    dir.join("coordinate-clang").display()
                );
            } else {
                install("ld")?;
                println!("cargo:rustc-link-arg-bins=-B{}", dir.display());
            }
            println!("cargo:rustc-link-arg-bins=-Wl,{REQUIRED}");
        }
        #[cfg(windows)]
        "windows" => {
            install("link.exe")?;
            windows::install(&dir)?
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
        let output = args
            .windows(2)
            .find(|p| p[0] == "-o")
            .map(|p| PathBuf::from(&p[1]))
            .ok_or("linker did not specify output")?;
        let command = match exe.file_name().and_then(|s| s.to_str()) {
            Some("coordinate") => PathBuf::from(args.remove(0)),
            Some("coordinate-clang") => {
                PathBuf::from(env::var_os("GO2RUST_CLANG_LD").ok_or("missing clang linker")?)
            }
            Some("ld") => PathBuf::from("ld"),
            name => return Err(format!("unknown linker {name:?}").into()),
        };
        Ok(Self {
            target,
            arch,
            command,
            args,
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
        let section = o.add_section(vec![], name.as_bytes().to_vec(), SectionKind::Data);
        o.set_section_data(section, data, 1);
        if format == BinaryFormat::Coff {
            cmd.arg("/INCREMENTAL:NO");
            o.set_mangling(object::write::Mangling::None);
            o.add_symbol(object::write::Symbol {
                name: b"go2rust_missing_position_table".to_vec(),
                value: 0,
                size: data.len() as u64,
                kind: object::SymbolKind::Data,
                scope: object::SymbolScope::Linkage,
                weak: false,
                section: object::write::SymbolSection::Section(section),
                flags: object::SymbolFlags::None,
            });
        }
        if format == BinaryFormat::Elf {
            use object::elf;
            o.section_mut(section).flags = object::SectionFlags::Elf {
                sh_type: elf::SHT_PROGBITS,
                sh_flags: elf::SHF_ALLOC | elf::SHF_WRITE | elf::SHF_GNU_RETAIN,
            };
            o.add_section(vec![], b".note.GNU-stack".to_vec(), SectionKind::Other);
        }
        fs::write(&path, o.write()?)?;
        run(cmd.arg(path))
    }

    pub fn positions(
        &self,
        _dir: &Path,
        bytes: &[u8],
        _base: u64,
        index: &mut Index,
        sources: &Sources,
    ) -> Result<()> {
        match self.target {
            Target::Darwin => darwin::read(bytes, index, sources),
            Target::Linux => dwarf::read(bytes, index, sources, Some),
            #[cfg(windows)]
            Target::Windows => windows::positions(&self.output, _base, index, sources),
        }
    }
}
