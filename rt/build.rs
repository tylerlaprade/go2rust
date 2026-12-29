//! The Go toolchain the program is translated with: runtime.GOROOT and
//! runtime.Version report it, as a Go binary reports the toolchain that
//! built it. And the collector, Boehm GC (libgc), linked in.

#[path = "build_lines.rs"]
mod lines;

use std::path::Path;
use std::process::Command;

fn main() {
    lines::prepare();
    println!("cargo:rustc-check-cfg=cfg(go_reports_skipped_drops)");
    println!("cargo:rerun-if-env-changed=GO2RUST_REPORT_SKIPPED_DROPS");
    let reports_skipped_drops = std::env::var_os("GO2RUST_REPORT_SKIPPED_DROPS").is_some();
    if reports_skipped_drops {
        println!("cargo:rustc-cfg=go_reports_skipped_drops");
    }
    println!("cargo:rustc-check-cfg=cfg(go_recovers_by_unwinding)");
    println!("cargo:rerun-if-env-changed=GO2RUST_RECOVER_BY_UNWINDING");
    if reports_skipped_drops || std::env::var_os("GO2RUST_RECOVER_BY_UNWINDING").is_some() {
        println!("cargo:rustc-cfg=go_recovers_by_unwinding");
    }
    let translated_with = std::fs::read_to_string("go-version").ok().map(|version| version.trim().to_string());
    if translated_with.is_some() {
        println!("cargo:rerun-if-changed=go-version");
    }
    let found = match &translated_with {
        Some(version) => toolchain(Command::new("go").env("GOTOOLCHAIN", release(version)).env("GOPROXY", "off"))
            .filter(|(root, _)| is_release(root, version))
            .or_else(|| toolchain(&mut Command::new("go")).filter(|(root, _)| is_release(root, version))),
        None => toolchain(&mut Command::new("go")),
    };
    let (root, installed) = found.unwrap_or_default();
    let version = translated_with.unwrap_or(installed);
    println!("cargo:rustc-env=GO2RUST_GOROOT={root}");
    println!("cargo:rustc-env=GO2RUST_GOVERSION={version}");
    lines::read_from(&root);
    println!("cargo:rerun-if-env-changed=GOROOT");
    println!("cargo:rerun-if-env-changed=PATH");
    link_collector();
}

fn toolchain(go: &mut Command) -> Option<(String, String)> {
    let out = go.args(["env", "GOROOT", "GOVERSION"]).output().ok().filter(|out| out.status.success())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines();
    Some((lines.next()?.to_string(), lines.next()?.to_string()))
}

fn is_release(root: &str, version: &str) -> bool {
    std::fs::read_to_string(Path::new(root).join("VERSION")).is_ok_and(|text| text.lines().next() == Some(release(version)))
}

fn release(version: &str) -> &str {
    let experiments = ["-X:", " X:"].iter().filter_map(|mark| version.find(mark)).min();
    &version[..experiments.unwrap_or(version.len())]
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
        let collector = std::env::var_os("VCPKG_ROOT").map(|root| Path::new(&root).join("installed").join(triplet).join("lib"));
        if cfg!(windows) && !collector.as_ref().is_some_and(|dir| dir.join("gc.lib").exists()) {
            let triplets = Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("triplets");
            println!("cargo::error=The garbage collector is not installed. Set VCPKG_ROOT to the folder that holds vcpkg.exe, and in that folder run: .\\vcpkg.exe install \"--overlay-triplets={}\" bdwgc:{triplet}", triplets.display());
            return;
        }
        if let Some(dir) = collector {
            println!("cargo:rustc-link-search=native={}", dir.display());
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
