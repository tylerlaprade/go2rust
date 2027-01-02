package plain

const tidyPath = `
fn clean(path: &std::path::Path) -> std::path::PathBuf {
    use std::path::{Component, PathBuf};
    let mut result = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if result.file_name().is_some() => { result.pop(); }
            Component::ParentDir if result.has_root() => {}
            Component::Normal(name) if cfg!(windows) && name.as_encoded_bytes().contains(&b':') => {
                if result.as_os_str().is_empty() {
                    result.push(".");
                }
                result.push("");
                result.as_mut_os_string().push(name);
            }
            Component::Normal(_) | Component::ParentDir | Component::RootDir | Component::Prefix(_) => result.push(part),
        }
    }
    if result.as_os_str().is_empty() || cfg!(windows) && !result.has_root() && result.parent().is_none() {
        result.push(".");
    }
    result
}
`

const folderOf = `
pub(super) fn folder_of(path: impl AsRef<std::path::Path>) -> std::path::PathBuf {
    let path = path.as_ref();
    let bytes = path.as_os_str().as_encoded_bytes();
    let end = bytes.strip_suffix(b".").unwrap_or(bytes);
    if end.last().is_some_and(|&b| std::path::is_separator(char::from(b))) {
        clean(path)
    } else {
        clean(path.parent().unwrap_or(path))
    }
}
`

const textFolder = `
pub(super) fn folder(path: &str) -> String {
    folder_of(path).into_os_string().into_string().unwrap()
}
`

const textJoin = `
pub(super) fn join(parts: &[&str]) -> String {
    use std::path::{MAIN_SEPARATOR, Path, is_separator};
    let mut path = String::new();
    for &part in parts {
        if path.ends_with(is_separator) {
            path.push_str(part.trim_start_matches(is_separator));
        } else {
            if !path.is_empty() && !(cfg!(windows) && path.ends_with(':')) {
                path.push(MAIN_SEPARATOR);
            }
            path.push_str(part);
        }
    }
    if path.is_empty() {
        return path;
    }
    clean(Path::new(&path)).into_os_string().into_string().unwrap()
}
`
