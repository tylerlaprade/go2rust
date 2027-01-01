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
    if let Some(withheld) = flags::withheld_here() {
        let why = match withheld {
            flags::Withheld::PathsRewritten => "this program was built with the compiler flag --remap-path-prefix, which rewrites the paths they are found by",
            flags::Withheld::FlagsMissing(_) => "this program was optimized without the compiler flags in its .cargo/config.toml, so they could be wrong",
        };
        println!("cargo:rustc-env=GO2RUST_POSITIONS_WITHHELD={why}");
    }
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
    println!("cargo:rustc-check-cfg=cfg(go_1_28)");
    if minor_version(&version).is_some_and(|minor| minor >= 28) {
        println!("cargo:rustc-cfg=go_1_28");
    }
    runtime_lines(&root);
    println!("cargo:rerun-if-env-changed=GOROOT");
    println!("cargo:rerun-if-env-changed=PATH");
    link_collector();
}

fn minor_version(version: &str) -> Option<u32> {
    let rest = version.strip_prefix("go1.")?;
    rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())].parse().ok()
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

fn runtime_lines(root: &str) {
    let (asm, reflect_asm) = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => ("runtime/asm_amd64.s", "reflect/asm_amd64.s"),
        Ok("aarch64") => ("runtime/asm_arm64.s", "reflect/asm_arm64.s"),
        arch => panic!("go2rust: no runtime for {arch:?}"),
    };
    for (var, file, function, offset, statement) in [
        ("GO2RUST_MAIN_LINE", "runtime/proc.go", "func main() {", 0, "\tfn()"),
        ("GO2RUST_CALLERS_LINE", "runtime/extern.go", "func Callers(", 0, "\treturn callers(skip, pc)"),
        ("GO2RUST_GOEXIT_LINE", asm, "TEXT runtime·goexit(SB)", 1, "TEXT runtime·goexit(SB)"),
        ("GO2RUST_MAKE_FUNC_STUB_LINE", reflect_asm, "TEXT ·makeFuncStub(SB)", 0, "TEXT ·makeFuncStub(SB)"),
        ("GO2RUST_METHOD_VALUE_CALL_LINE", reflect_asm, "TEXT ·methodValueCall(SB)", 0, "TEXT ·methodValueCall(SB)"),
        ("GO2RUST_PULL_LINE", "iter/iter.go", "func Pull[", 0, "\tc := newcoro(func(c *coro) {"),
        ("GO2RUST_PULL2_LINE", "iter/iter.go", "func Pull2[", 0, "\tc := newcoro(func(c *coro) {"),
    ] {
        println!("cargo:rustc-env={var}={}", line_of(root, file, function, statement).map_or(0, |line| line + offset));
    }
    let frames: [(&str, CallIntoGo); 3] = [
        ("run_defers_panicking_", ("runtime.gopanic", true, "runtime/panic.go", "func gopanic(", "\t\tfn()")),
        ("run_defers_exiting_", ("runtime.Goexit", false, "runtime/panic.go", "func Goexit() {", "\t\tfn()")),
        ("coroutine_starts_", ("runtime.corostart", false, "runtime/coro.go", "func corostart() {", "\tc.f(c)")),
    ];
    let mut text = format!("static RUNTIME_FRAMES: [(&str, &[GoFrame]); {}] = [\n", frames.len());
    for (marker, (name, takes_arguments, file, function, statement)) in frames {
        let line = line_of(root, file, function, statement).unwrap_or(0);
        let file = format!("{root}/src/{file}");
        text.push_str(&format!("    ({marker:?}, &[GoFrame {{ function: {name:?}, file: {file:?}, line: {line}, takes_arguments: {takes_arguments} }}]),\n"));
    }
    text.push_str("];\n");
    let to = Path::new(&std::env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("runtime_frames.rs");
    std::fs::write(&to, text).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
}

type CallIntoGo = (&'static str, bool, &'static str, &'static str, &'static str);

fn line_of(root: &str, file: &str, function: &str, statement: &str) -> Option<usize> {
    let path = Path::new(root).join("src").join(file);
    let text = std::fs::read_to_string(&path).ok()?;
    let found = text.lines().enumerate().skip_while(|(_, l)| !l.starts_with(function)).find(|(_, l)| l.starts_with(statement));
    Some(found.unwrap_or_else(|| panic!("go2rust: {} has no {statement:?} in {function:?}", path.display())).0 + 1)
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
