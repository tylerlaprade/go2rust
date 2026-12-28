use super::key::as_compiled;
use super::whole::whole;
use super::{GoFrame, Native, source, sources};
use std::path::Path;
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};

pub(super) fn natives(pcs: &[usize]) -> Vec<Native> {
    static KNOWN: OnceLock<Mutex<HashMap<usize, Vec<Native>>>> = OnceLock::new();
    let mut known = KNOWN.get_or_init(Mutex::default).lock().unwrap_or_else(|e| e.into_inner());
    if pcs.iter().any(|pc| !known.contains_key(pc)) {
        learn(&mut known, pcs, &format!("{:#}", std::backtrace::Backtrace::force_capture()));
    }
    pcs.iter().filter_map(|pc| known.get(pc)).flatten().copied().collect()
}

fn learn(known: &mut HashMap<usize, Vec<Native>>, pcs: &[usize], walk: &str) {
    let walked = parse(walk);
    if runtime_has_places(&walked) {
        super::A_PLACE_WAS_READ.store(true, Ordering::Relaxed);
    }
    let passed = pcs.iter().rposition(|pc| walked.iter().any(|(reached, _)| reached == pc)).map_or(0, |last| last + 1);
    for (pc, frames) in walked {
        known.insert(pc, frames.iter().map(native).collect());
    }
    for pc in &pcs[..passed] {
        known.entry(*pc).or_default();
    }
}

fn runtime_has_places(walked: &[(usize, Vec<RustFrame>)]) -> bool {
    walked.iter().any(|(_, frames)| frames.iter().any(|f| f.name.starts_with("gort::") && f.file.is_some()))
}

fn native(n: &RustFrame) -> Native {
    let go = go_frame_of(n);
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
}

struct RustFrame {
    name: String,
    closure: bool,
    file: Option<String>,
    line: u32,
    column: u16,
}

fn go_frame_of(n: &RustFrame) -> Option<GoFrame> {
    let path = Path::new(n.file.as_ref()?);
    let sources = sources();
    let t = match sources.whole.get(&whole(path)) {
        Some(file) => sources.files.get(file)?,
        None if path.is_absolute() => return None,
        None => sources.files.get(as_compiled(path).as_str())?,
    };
    let i = t.runs.partition_point(|r| (r.rust_line, r.rust_column) <= (n.line, n.column));
    let r = t.runs.get(i.checked_sub(1)?)?;
    super::go_frame(t, r)
}

fn parse(text: &str) -> Vec<(usize, Vec<RustFrame>)> {
    let mut out: Vec<(usize, Vec<RustFrame>)> = Vec::new();
    for line in text.lines().map(str::trim) {
        let place = line.strip_prefix("at ").and_then(file_line_column);
        let last = out.last_mut().and_then(|(_, frames)| frames.last_mut());
        if let (Some((file, line, column)), Some(n)) = (place, last.filter(|n| n.file.is_none())) {
            (n.file, n.line, n.column) = (Some(file.to_owned()), line, column);
            continue;
        }
        let name = match numbered(line) {
            Some((after, name)) => {
                out.push((after.saturating_sub(1), Vec::new()));
                name
            }
            None => line,
        };
        let Some((_, frames)) = out.last_mut() else { continue };
        frames.push(RustFrame {
            closure: name.contains("{closure") || name.contains("::closure$"),
            name: name.to_owned(),
            file: None,
            line: 0,
            column: source::WHOLE_LINE,
        });
    }
    out
}

fn numbered(line: &str) -> Option<(usize, &str)> {
    let (place, name) = line.split_once(" - ")?;
    let (_, address) = place.split_once(':')?;
    Some((usize::from_str_radix(address.trim().strip_prefix("0x")?, 16).ok()?, name))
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
    fn a_walk_that_stops_early_leaves_the_callers_it_missed_to_the_next_one() {
        let trace = [0x1046, 0x1047, 0x1048, 0x1049];
        let mut known = HashMap::new();
        learn(&mut known, &trace, "0: 0x1047 - inner\n 1: 0x1049 - middle\n");
        let found = |known: &HashMap<usize, Vec<Native>>| trace.map(|pc| known.get(&pc).map(Vec::len));
        assert_eq!(found(&known), [Some(1), Some(0), Some(1), None]);
        learn(&mut known, &trace, "0: 0x1047 - inner\n 1: 0x1049 - middle\n 2: 0x104a - outer\n");
        assert_eq!(found(&known), [Some(1), Some(0), Some(1), Some(1)]);
    }

    #[test]
    fn without_the_build_folder_only_rust_s_own_library_has_places() {
        let library = " 1: 0x1049 - std::rt::lang_start\n at /rustc/0/library/std/src/rt.rs:9:31\n";
        assert!(!runtime_has_places(&parse(&format!("0: 0x1047 - gort::lines::stack\n{library}"))));
        assert!(runtime_has_places(&parse(&format!("0: 0x1047 - gort::lines::stack\n at /tmp/rt/src/lines.rs:9:31\n{library}"))));
    }

    #[test]
    fn a_frame_has_its_place_with_or_without_a_column() {
        let frames = parse(
            "   7:        0x1047 - a::b::closure$0\n                    at D:\\tmp\\run\\new.rs:8\n                    c::d\n   8:        0x1048 - at::e\n                    at /tmp/run/new.rs:9:31\n   9:        0x1049 - f\n",
        );
        let places: Vec<_> = frames.iter().flat_map(|(pc, frames)| frames.iter().map(move |f| (*pc, f.name.as_str(), f.closure, f.file.as_deref(), f.line, f.column))).collect();
        assert_eq!(
            places,
            [
                (0x1046, "a::b::closure$0", true, Some(r"D:\tmp\run\new.rs"), 8, source::WHOLE_LINE),
                (0x1046, "c::d", false, None, 0, source::WHOLE_LINE),
                (0x1047, "at::e", false, Some("/tmp/run/new.rs"), 9, 31),
                (0x1048, "f", false, None, 0, source::WHOLE_LINE),
            ]
        );
    }
}
