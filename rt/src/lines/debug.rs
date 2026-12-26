use super::key::key;
use super::{GoFrame, Native, source, sources};
use std::path::Path;
use std::sync::Arc;

pub type Trace = Arc<std::backtrace::Backtrace>;
pub fn collect() -> Trace {
    Arc::new(std::backtrace::Backtrace::force_capture())
}

pub(super) fn natives(trace: &Trace) -> Vec<Native> {
    parse(&format!("{trace:#}"))
        .into_iter()
        .map(|n| {
            let go = go_frame_of(&n);
            let runtime = |source: &str, name: &str| {
                let file = n.file.as_deref().map(Path::new);
                let without_type_arguments = n.name.split('<').next().unwrap_or_default();
                go.is_none() && without_type_arguments.contains(name) && file.is_some_and(|f| f.ends_with(source))
            };
            let rust_function = n.name.split('<').next().unwrap_or_default().trim_end_matches("::").rsplit("::").next().unwrap_or_default();
            let calls_go = source::call_into_go(rust_function).filter(|_| source::FILES_CALLING_INTO_GO.iter().any(|file| runtime(file, rust_function)));
            Native {
                go,
                closure: n.closure,
                stands_for: calls_go.map_or(&[], |i| super::frames_of_runtime(source::CALLS_INTO_GO[i as usize])),
                through_method: runtime("src/func.rs", "through_method_"),
            }
        })
        .collect()
}

struct RustFrame {
    name: String,
    closure: bool,
    file: Option<String>,
    line: u32,
    column: u16,
}

fn go_frame_of(n: &RustFrame) -> Option<GoFrame> {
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
    let i = t.runs.partition_point(|r| (r.rust_line, r.rust_column) <= (n.line, n.column));
    let r = t.runs.get(i.checked_sub(1)?)?;
    super::go_frame(t, r)
}

fn parse(text: &str) -> Vec<RustFrame> {
    let mut out: Vec<RustFrame> = Vec::new();
    for line in text.lines().map(str::trim) {
        let place = line.strip_prefix("at ").and_then(file_line_column);
        if let (Some((file, line, column)), Some(n)) = (place, out.last_mut().filter(|n| n.file.is_none())) {
            (n.file, n.line, n.column) = (Some(file.to_owned()), line, column);
            continue;
        }
        let name = line.split_once(" - ").map_or(line, |(_, name)| name);
        out.push(RustFrame {
            closure: name.contains("{closure") || name.contains("::closure$"),
            name: name.to_owned(),
            file: None,
            line: 0,
            column: source::WHOLE_LINE,
        });
    }
    out
}

fn file_line_column(place: &str) -> Option<(&str, u32, u16)> {
    let (rest, last) = place.rsplit_once(':')?;
    let last: u32 = last.parse().ok()?;
    if let Some((file, line)) = rest.rsplit_once(':') {
        if let Ok(line) = line.parse() {
            return Some((file, line, source::column(Some(last.into()))));
        }
    }
    Some((rest, last, source::WHOLE_LINE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_call_into_go_exists_and_stands_for_go_frames() {
        let runtime = [include_str!("../panic.rs"), include_str!("../sched.rs"), include_str!("../native/sync.rs")];
        for name in source::CALLS_INTO_GO {
            assert!(!super::super::frames_of_runtime(name).is_empty(), "{name}");
            assert!(runtime.iter().any(|text| text.matches(name).count() > 1), "{name}");
        }
    }

    #[test]
    fn a_frame_has_its_place_with_or_without_a_column() {
        let frames = parse(
            "   7:        0x1047 - a::b::closure$0\n                    at D:\\tmp\\run\\new.rs:8\n                    c::d\n   8:        0x1048 - at::e\n                    at /tmp/run/new.rs:9:31\n   9:        0x1049 - f\n",
        );
        let places: Vec<_> = frames.iter().map(|f| (f.name.as_str(), f.closure, f.file.as_deref(), f.line, f.column)).collect();
        assert_eq!(
            places,
            [
                ("a::b::closure$0", true, Some(r"D:\tmp\run\new.rs"), 8, source::WHOLE_LINE),
                ("c::d", false, None, 0, source::WHOLE_LINE),
                ("at::e", false, Some("/tmp/run/new.rs"), 9, 31),
                ("f", false, None, 0, source::WHOLE_LINE),
            ]
        );
    }
}
