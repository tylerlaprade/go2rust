use proc_macro::{Literal, TokenStream, TokenTree};
use std::fs;
use std::path::{Path, PathBuf};

#[path = "../src/lines/key.rs"]
mod key;
#[path = "../src/lines/whole.rs"]
mod whole;

const HASH: std::ops::Range<usize> = 4..12;

fn fnv1a_without_carriage_returns(text: &[u8]) -> u64 {
    whole::fnv1a(text.iter().copied().filter(|b| *b != b'\r'))
}

fn describes(table: &[u8], rust: &[u8]) -> bool {
    table.get(HASH) == Some(&fnv1a_without_carriage_returns(rust).to_le_bytes())
}

fn head(as_compiled: &str, whole: u64, current: bool) -> Vec<u8> {
    let mut head = vec![0; (8 - (20 + as_compiled.len()) % 8) % 8];
    head.extend_from_slice(b"GOL5");
    head.extend_from_slice(&u32::from(current).to_le_bytes());
    head.extend_from_slice(&whole.to_le_bytes());
    head.extend_from_slice(&(as_compiled.len() as u32).to_le_bytes());
    head.extend_from_slice(as_compiled.as_bytes());
    head
}

fn file_names(input: TokenStream) -> (Literal, Option<Literal>) {
    let mut tokens = input.into_iter().map(literal);
    match (tokens.next(), tokens.next(), tokens.next()) {
        (Some(table), rust, None) => (table, rust),
        _ => panic!("checked_table! takes the name of one table of Go lines, and its Rust file's when that is in another folder"),
    }
}

fn literal(token: TokenTree) -> Literal {
    match token {
        TokenTree::Literal(name) => name,
        TokenTree::Group(group) => literal(group.stream().into_iter().next().expect("a file's name")),
        TokenTree::Ident(_) | TokenTree::Punct(_) => panic!("checked_table! takes the names of files"),
    }
}

fn beside(name: &Literal) -> Option<PathBuf> {
    Some(name.span().local_file()?.with_file_name(written(name)))
}

fn written(name: &Literal) -> String {
    name.to_string().trim_matches('"').to_string()
}

fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[proc_macro]
pub fn checked_table(input: TokenStream) -> TokenStream {
    let (name, elsewhere) = file_names(input);
    let table = beside(&name).unwrap_or_else(|| panic!("{name}: the compiler gives no path for the file that names it"));
    let rust = elsewhere.as_ref().and_then(beside).unwrap_or_else(|| table.with_extension("rs"));
    let current = describes(&read(&table), &read(&rust));
    let below = elsewhere.as_ref().map_or_else(|| Path::new(&written(&name)).with_extension("rs"), |rust| PathBuf::from(written(rust)));
    let as_compiled = Path::new(&name.span().file()).with_file_name(below);
    let head = Literal::byte_string(&head(&key::as_compiled(&as_compiled), whole::whole(&std::env::current_dir().unwrap_or_default().join(&rust)), current));
    let kept = if current { "" } else { ".split_at(0).0" };
    format!("[{head} as &[u8], (include_bytes!({name}) as &[u8]){kept}]").parse().expect("Rust tokens")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_of(rust: &[u8]) -> Vec<u8> {
        [b"GOL5".as_slice(), &fnv1a_without_carriage_returns(rust).to_le_bytes(), b"the rest"].concat()
    }

    #[test]
    fn a_table_describes_only_the_rust_it_was_made_from() {
        let table = table_of(b"fn f() {}\nfn g() {}\n");
        assert!(describes(&table, b"fn f() {}\nfn g() {}\n"));
        assert!(describes(&table, b"fn f() {}\r\nfn g() {}\r\n"));
        for moved in [b"\nfn f() {}\nfn g() {}\n".as_slice(), b"fn f() {}fn\n g() {}\n", b""] {
            assert!(!describes(&table, moved));
        }
        assert!(!describes(b"GOL5", b""));
    }

    #[test]
    fn a_head_ends_on_a_pointer_boundary() {
        for key in ["a/b.rs", "ab/c.rs", "program/main_go.rs"] {
            let head = head(key, 1, true);
            assert_eq!(head.len() % 8, 0);
            assert!(head.ends_with(key.as_bytes()));
        }
    }
}
