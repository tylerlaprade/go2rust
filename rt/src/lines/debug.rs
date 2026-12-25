use super::{GoFrame, Native, sources};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

pub type Trace = Arc<std::backtrace::Backtrace>;
pub fn collect() -> Trace {
    Arc::new(std::backtrace::Backtrace::force_capture())
}

pub(super) fn natives(trace: &Trace) -> Vec<Native> {
    parse(&format!("{trace:?}"))
        .into_iter()
        .map(|n| {
            let go = go_frame(&n);
            let runtime = |source: &str, name: &str| {
                let file = n.file.as_deref().map(Path::new);
                go.is_none() && n.name.contains(name) && file.is_some_and(|f| f.ends_with(source))
            };
            Native {
                go,
                closure: n.closure,
                defers: runtime("src/panic.rs", "run_defers"),
                panicking: runtime("src/panic.rs", "run_defers_panicking"),
                through_method: runtime("src/func.rs", "through_method"),
            }
        })
        .collect()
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
    closure: bool,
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
    Some(GoFrame {
        function: t.funcs[f as usize],
        file: t.file(r),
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
            closure: name.contains("{closure") || name.contains("::closure$"),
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
    fn windows_file_names_are_literal() {
        let frames = parse(r#"Backtrace [{ fn: "a::b::closure$0", file: "D:\tmp\run\new.rs", line: 8 }]"#);
        assert!(frames[0].closure);
        assert_eq!(frames[0].file.as_deref(), Some(r"D:\tmp\run\new.rs"));
        assert_eq!(frames[0].line, 8);
    }
}
