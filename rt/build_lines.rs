#[path = "positions/flags.rs"]
mod flags;

use std::path::Path;

pub fn prepare() {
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
}

pub fn read_from(root: &str) {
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
