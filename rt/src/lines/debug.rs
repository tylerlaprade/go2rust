use super::{GoFrame, Native, source, sources};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

pub type Trace = Arc<std::backtrace::Backtrace>;
pub fn collect() -> Trace {
    Arc::new(std::backtrace::Backtrace::force_capture())
}

pub(super) fn natives(trace: &Trace) -> Vec<Native> {
    parse(&format!("{trace:?}")).into_iter().map(native).collect()
}

fn native(n: RustFrame) -> Native {
    Native {
        go: go_frame(&n),
        closure: n.flags & source::CLOSURE != 0,
        defers: n.flags & source::DEFER != 0,
        panicking: n.flags & source::PANIC != 0,
    }
}

fn key(p: &Path) -> String {
    let p = normalize(p);
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dir = p
        .parent()
        .and_then(|d| d.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!("{dir}/{name}")
}

fn normalize(p: &Path) -> PathBuf {
    let p = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

struct RustFrame {
    name: String,
    flags: u32,
    file: Option<String>,
    line: u32,
}

fn go_frame(n: &RustFrame) -> Option<GoFrame> {
    let file = n.file.as_ref()?;
    let path = Path::new(file);
    let tables = &sources().files;
    let t = if path.is_relative() && path.components().count() == 1 {
        let (krate, _) = n.name.split_once("::")?;
        let name = path.file_name()?.to_str()?;
        tables
            .iter()
            .find(|(k, t)| t.krate == krate && k.rsplit('/').next() == Some(name))
            .map(|(_, t)| t)?
    } else {
        tables.get(key(path).as_str())?
    };
    let i = t.runs.partition_point(|r| r.rust_line <= n.line);
    let r = t.runs.get(i.checked_sub(1)?)?;
    let f = r.func?;
    let file = t.files.get(r.file as usize).copied().unwrap_or(t.go_file);
    Some(GoFrame {
        function: t.funcs[f as usize],
        file,
        line: r.go_line,
    })
}

fn parse(text: &str) -> Vec<RustFrame> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("{ fn: ") {
        rest = &rest[i + 6..];
        let Some((name, after)) = quoted(rest) else {
            break;
        };
        rest = after;
        let mut n = RustFrame {
            flags: source::frame_flags(&name),
            name,
            file: None,
            line: 0,
        };
        if let Some(after) = rest.strip_prefix(", file: ") {
            if let Some((file, after)) = after.strip_prefix('"').and_then(|s| s.split_once('"')) {
                rest = after;
                if let Some(after) = rest.strip_prefix(", line: ") {
                    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
                    n.line = digits.parse().unwrap_or(0);
                    rest = &after[digits.len()..];
                    n.file = Some(file.to_owned());
                }
            }
        }
        out.push(n);
    }
    out
}

fn quoted(s: &str) -> Option<(String, &str)> {
    let mut chars = s.strip_prefix('"')?.char_indices();
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 2..])),
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                c => out.push(c),
            },
            c => out.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_go_names_are_not_runtime_frames() {
        let names = ["main::main_go::closure", "main::main_go::enclosure()", "main::main_go::run_defers", "main::main_go::run_defers_panicking_now"];
        for name in names {
            let trace = parse(&format!("Backtrace [{{ fn: {name:?} }}]"));
            assert_eq!(trace.len(), 1);
            let frame = native(trace.into_iter().next().unwrap());
            assert!(!frame.closure && !frame.defers && !frame.panicking, "{name}");
        }
    }

    #[test]
    fn runtime_frames_use_the_complete_symbol() {
        assert_eq!(source::frame_flags("gort::panic::run_defers()"), source::DEFER);
        assert_eq!(source::frame_flags("gort::panic::run_defers_panicking"), source::DEFER | source::PANIC);
        assert_eq!(source::frame_flags("main::main_go::closure::closure$0()"), source::CLOSURE);
        assert_eq!(source::frame_flags("main::main_go::f::{{closure}}"), source::CLOSURE);
    }

    #[test]
    fn windows_file_names_are_literal() {
        let frames = parse(r#"Backtrace [{ fn: "a::b::closure$0", file: "D:\tmp\run\new.rs", line: 8 }]"#);
        assert_eq!(frames[0].flags, source::CLOSURE);
        assert_eq!(frames[0].file.as_deref(), Some(r"D:\tmp\run\new.rs"));
        assert_eq!(frames[0].line, 8);
    }
}
