const LIBRARIES: [&str; 4] = ["std", "core", "alloc", "hashbrown"];

pub const A_CATCH: &str = "__rust_try";

pub fn without_type_arguments(name: &str) -> String {
    let (mut depth, mut plain) = (0, String::new());
    let mut before = ' ';
    for c in name.chars() {
        let opens_arguments = c == '<' && (depth > 0 || before.is_alphanumeric() || before == '_' || before == ':');
        match c {
            _ if opens_arguments => depth += 1,
            '>' if depth > 0 && before != '-' => depth -= 1,
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
        before = c;
    }
    plain.replace("::::", "::").trim_end_matches("::").to_string()
}

pub fn crate_of(function: &str) -> &str {
    let path = function.trim_start_matches(['<', '&', '*']);
    path.split("::").next().unwrap_or(path)
}

fn is_of_a_library(path: &str) -> bool {
    let path = path.strip_prefix("dyn ").unwrap_or(path);
    let first = path.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or(path);
    LIBRARIES.contains(&first) || !path[first.len()..].starts_with("::")
}

fn receiver_and_trait(name: &str) -> Option<(&str, Option<&str>)> {
    let inside = name.strip_prefix('<')?;
    let (mut depth, mut before, mut receiver) = (0, ' ', None);
    for (i, c) in inside.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' if before == '-' => {}
            '>' if depth == 0 => return Some(receiver.map_or((&inside[..i], None), |end| (&inside[..end], Some(&inside[end + " as ".len()..i])))),
            '>' | ')' | ']' => depth -= 1,
            ' ' if depth == 0 && inside[i..].starts_with(" as ") => receiver = Some(i),
            _ => {}
        }
        before = c;
    }
    None
}

pub fn is_rust_library(function: &str) -> bool {
    match receiver_and_trait(function) {
        Some((receiver, of)) => is_of_a_library(receiver) && of.is_none_or(is_of_a_library),
        None => function == A_CATCH || LIBRARIES.contains(&crate_of(function)),
    }
}

pub fn is_drop_glue(name: &str) -> bool {
    ["core::ptr::drop_glue::<", "core::ptr::drop_in_place::<"].iter().any(|glue| name.starts_with(glue))
}

pub fn is_destructor(name: &str) -> bool {
    name.ends_with(" as core::ops::drop::Drop>::drop")
}

pub fn never_returns(name: &str) -> bool {
    name.trim_start_matches('_') == "Unwind_Resume" || name.starts_with("core::panicking::")
}

pub fn only_frees_memory(name: &str) -> bool {
    name.ends_with("::__rust_dealloc")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_leave_out_type_arguments() {
        for (full, plain) in [
            ("core::ptr::drop_glue::<alloc::vec::Vec<u8>>", "core::ptr::drop_glue"),
            ("<alloc::vec::Vec<u8> as core::ops::drop::Drop>::drop", "<alloc::vec::Vec as core::ops::drop::Drop>::drop"),
            ("a::f::<fn(b::C<d>) -> e>::{closure#0}", "a::f::{closure#0}"),
        ] {
            assert_eq!(without_type_arguments(full), plain);
        }
    }

    #[test]
    fn a_frame_belongs_to_the_crate_its_path_starts_with() {
        assert_eq!(crate_of("<gort::chan::Chan>::send"), "gort");
        assert_eq!(crate_of("main_go::f::{closure#0}"), "main_go");
    }

    #[test]
    fn a_library_function_has_a_library_type_and_a_library_trait() {
        for name in [
            "<alloc::vec::Vec<gort::X> as core::ops::drop::Drop>::drop",
            "<alloc::vec::Vec<fn(gort::X) -> gort::Y>>::pop",
            "<*mut gort::X>::add",
            "<[gort::X]>::iter",
            "<usize as core::iter::range::Step>::forward_unchecked",
            "core::mem::take::<gort::X>",
            A_CATCH,
        ] {
            assert!(is_rust_library(name), "{name}");
        }
        for name in ["<gort::X as core::ops::drop::Drop>::drop", "<alloc::vec::Vec<u8> as gort::go::GoType>::zero", "<dyn gort::go::OwnedCase>::run", "gort::go::select", "pthread_mutex_unlock"] {
            assert!(!is_rust_library(name), "{name}");
        }
    }
}
