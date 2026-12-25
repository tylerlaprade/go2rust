//! The Go toolchain the program is translated with: runtime.GOROOT and
//! runtime.Version report it, as a Go binary reports the toolchain that
//! built it. And the collector, Boehm GC (libgc), linked in.

#[path = "positions/flags.rs"]
mod flags;

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(go_debug)");
    if std::env::var("PROFILE").unwrap() == "debug" {
        println!("cargo:rustc-cfg=go_debug");
    } else if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        for bound in ["go2rust_positions", "go2rust_positions_end"] {
            println!("cargo:rustc-link-arg=/ALTERNATENAME:{bound}=__ImageBase");
        }
    }
    println!("cargo:rustc-check-cfg=cfg(go_positions_withheld)");
    if !flags::missing_here().is_empty() {
        println!("cargo:rustc-cfg=go_positions_withheld");
    }
    println!("cargo:rustc-check-cfg=cfg(go_reports_skipped_drops)");
    println!("cargo:rerun-if-env-changed=GO2RUST_REPORT_SKIPPED_DROPS");
    if std::env::var_os("GO2RUST_REPORT_SKIPPED_DROPS").is_some() {
        println!("cargo:rustc-cfg=go_reports_skipped_drops");
    }
    let out = Command::new("go").args(["env", "GOROOT", "GOVERSION"]).output();
    let (root, version) = match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout).into_owned();
            let mut lines = text.lines();
            (lines.next().unwrap_or("").to_string(), lines.next().unwrap_or("").to_string())
        }
        _ => (String::new(), String::new()),
    };
    println!("cargo:rustc-env=GO2RUST_GOROOT={root}");
    println!("cargo:rustc-env=GO2RUST_GOVERSION={version}");
    runtime_lines(&root);
    println!("cargo:rerun-if-env-changed=GOROOT");
    println!("cargo:rerun-if-env-changed=PATH");
    link_collector();
}

fn runtime_lines(root: &str) {
    let asm = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "asm_amd64.s",
        Ok("aarch64") => "asm_arm64.s",
        arch => panic!("go2rust: no runtime for {arch:?}"),
    };
    for (var, file, function, offset, statement) in [
        ("GO2RUST_MAIN_LINE", "proc.go", "func main() {", 0, "\tfn()"),
        ("GO2RUST_GOPANIC_LINE", "panic.go", "func gopanic(", 0, "\t\tfn()"),
        ("GO2RUST_GOEXIT_CALLS_LINE", "panic.go", "func Goexit() {", 0, "\t\tfn()"),
        ("GO2RUST_CALLERS_LINE", "extern.go", "func Callers(", 0, "\treturn callers(skip, pc)"),
        ("GO2RUST_GOEXIT_LINE", asm, "TEXT runtime·goexit(SB)", 1, "TEXT runtime·goexit(SB)"),
    ] {
        let path = Path::new(root).join("src/runtime").join(file);
        let line = match std::fs::read_to_string(&path) {
            Ok(text) => {
                let found = text.lines().enumerate().skip_while(|(_, l)| !l.starts_with(function)).find(|(_, l)| l.starts_with(statement));
                found.unwrap_or_else(|| panic!("go2rust: {} has no {statement:?} in {function:?}", path.display())).0 + 1 + offset
            }
            Err(_) => 0,
        };
        println!("cargo:rustc-env={var}={line}");
    }
}

fn link_collector() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let features = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap();
        if !features.split(',').any(|feature| feature == "crt-static") {
            println!("cargo::error=Build from the generated crate directory or add -C target-feature=+crt-static to your Windows Rust flags.");
            return;
        }
        println!("cargo:rerun-if-env-changed=VCPKG_ROOT");
        let triplet = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
            Ok("x86_64") => "x64-windows-gort",
            Ok("aarch64") => "arm64-windows-gort",
            arch => panic!("go2rust: no Windows runtime for {arch:?}"),
        };
        if let Some(root) = std::env::var_os("VCPKG_ROOT") {
            let dir = Path::new(&root).join("installed").join(triplet).join("lib");
            println!("cargo:rustc-link-search=native={}", dir.display());
        } else if cfg!(windows) {
            panic!("go2rust: set VCPKG_ROOT and run vcpkg install --overlay-triplets=rt/triplets bdwgc:{triplet}");
        }
        println!("cargo:rustc-link-lib=static:-bundle=gc");
        return;
    }
    link_unix_collector();
}

#[cfg(windows)]
fn link_unix_collector() {
    panic!("go2rust: cross-linking Unix libgc from Windows needs a Unix linker");
}

#[cfg(unix)]
fn link_unix_collector() {
    if let Ok(out) = Command::new("pkg-config").args(["--libs-only-L", "bdw-gc"]).output() {
        if out.status.success() {
            for flag in String::from_utf8_lossy(&out.stdout).split_whitespace() {
                if let Some(dir) = flag.strip_prefix("-L") {
                    println!("cargo:rustc-link-search=native={dir}");
                }
            }
            println!("cargo:rustc-link-lib=dylib=gc");
            return;
        }
    }
    for dir in ["/opt/homebrew/lib", "/usr/local/lib"] {
        if Path::new(dir).join("libgc.dylib").exists() {
            println!("cargo:rustc-link-search=native={dir}");
            println!("cargo:rustc-link-lib=dylib=gc");
            return;
        }
    }
    for dir in ["/usr/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu", "/usr/lib64", "/usr/lib"] {
        let lib = Path::new(dir).join("libgc.so.1");
        if lib.exists() {
            // Link through a development link of our own.
            let out = std::env::var("OUT_DIR").unwrap();
            let link = Path::new(&out).join("libgc.so");
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(&lib, &link).expect("go2rust: cannot link libgc");
            println!("cargo:rustc-link-search=native={out}");
            println!("cargo:rustc-link-lib=dylib=gc");
            return;
        }
    }
    panic!("go2rust: the runtime needs Boehm GC (libgc); install it with `apt install libgc-dev` or `brew install bdw-gc`");
}
