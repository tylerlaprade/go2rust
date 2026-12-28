use std::path::{Component, Path};

pub fn as_compiled(file: &Path) -> String {
    let mut names: Vec<String> = Vec::new();
    for part in file.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if names.last().is_some_and(|name| name != "..") => {
                names.pop();
            }
            Component::RootDir => names.push(String::new()),
            Component::ParentDir | Component::Prefix(_) | Component::Normal(_) => names.push(part.as_os_str().to_string_lossy().into_owned()),
        }
    }
    names.join("/")
}
