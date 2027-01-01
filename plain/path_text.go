package plain

const pathVolume = `
fn volume(path: &str) -> usize {
    let flat = path.replace('/', "\\").to_ascii_uppercase();
    if !cfg!(windows) {
        return 0;
    }
    if path.as_bytes().get(1) == Some(&b':') {
        return 2;
    }
    let (start, names) = match flat.get(..3) {
        Some(r"\\." | r"\\?" | r"\??") if matches!(flat.as_bytes().get(3), None | Some(b'\\')) => {
            match flat.get(4..).and_then(|name| name.split('\\').next()) {
                Some("UNC") => (8, 2),
                _ => (4, 1),
            }
        }
        _ if flat.starts_with(r"\\") => (2, 2),
        _ => return 0,
    };
    let mut ends = flat
        .match_indices('\\')
        .map(|(at, _)| at)
        .filter(|at| *at >= start);
    let end = ends.nth(names - 1).unwrap_or(flat.len());
    if flat[..end].split('\\').any(|name| name == "..") {
        0
    } else {
        end
    }
}
`

const tidyPath = `
fn clean(path: &str) -> String {
    use std::path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR, is_separator};
    let (volume, rest) = path.split_at(volume(path));
    let native = volume.replace('/', MAIN_SEPARATOR_STR);
    if rest.is_empty() {
        return if native.starts_with(r"\\") {
            native
        } else {
            format!("{path}.")
        };
    }
    let root = usize::from(rest.starts_with(is_separator));
    let mut clean = MAIN_SEPARATOR_STR[..root].to_string();
    let (mut names, mut changed, mut removed) = (0, false, Vec::new());
    for name in rest
        .split(is_separator)
        .filter(|name| !matches!(*name, "" | "."))
    {
        if name == ".." && names > 0 {
            names -= 1;
            let end = clean.rfind(MAIN_SEPARATOR).unwrap_or(0).max(root);
            let last = clean.split_off(end);
            if changed {
                removed.splice(..0, last.into_bytes());
            }
        } else if name != ".." || root == 0 {
            names += usize::from(name != "..");
            let start = clean.len();
            if start > root {
                clean.push(MAIN_SEPARATOR);
            }
            clean.push_str(name);
            removed.drain(..removed.len().min(clean.len() - start));
            changed |= !rest.starts_with(&clean);
        }
    }
    if clean.is_empty() {
        clean.push('.');
        removed.drain(..removed.len().min(1));
    }
    if cfg!(windows) && volume.is_empty() && changed {
        let written = [clean.as_bytes(), &removed].concat();
        if written
            .split(|b| *b == b'\\')
            .next()
            .is_some_and(|name| name.contains(&b':'))
        {
            clean.insert_str(0, r".\");
        } else if written.starts_with(br"\??") {
            clean.insert_str(0, r"\.");
        }
    }
    native + &clean
}
`

const textFolder = `
pub(super) fn folder(path: &str) -> String {
    let (volume, rest) = path.split_at(volume(path));
    let end = rest.rfind(std::path::is_separator).map_or(0, |at| at + 1);
    let volume = volume.replace('/', std::path::MAIN_SEPARATOR_STR);
    let parent = clean(&rest[..end]);
    if parent == "." && volume.len() > 2 {
        volume
    } else {
        volume + &parent
    }
}
`

const textJoin = `
pub(super) fn join(parts: &[&str]) -> String {
    use std::path::{MAIN_SEPARATOR, is_separator};
    let mut path = String::new();
    for &part in parts {
        let mut part = part;
        if path.ends_with(is_separator) {
            part = part.trim_start_matches(is_separator);
            if cfg!(windows) && path.len() == 1 && part.split(is_separator).next() == Some("??") {
                path.push_str(r".\");
            }
        } else if !path.is_empty() && !(cfg!(windows) && path.ends_with(':')) {
            path.push(MAIN_SEPARATOR);
        }
        path.push_str(part);
    }
    if path.is_empty() { path } else { clean(&path) }
}
`
