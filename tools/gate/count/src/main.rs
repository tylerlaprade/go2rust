use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use std::ops::Range;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

fn main() {
    let mut paths = std::env::args().skip(1).peekable();
    let includes = paths.peek().is_some_and(|arg| arg == "--includes");
    if includes {
        paths.next();
    }
    for path in paths {
        let read = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        if includes {
            let stream = std::str::from_utf8(&read).unwrap().parse().unwrap();
            assert!(checked_includes(stream, false), "{path} includes metadata or an unknown file as Rust");
            continue;
        }
        match std::str::from_utf8(&read).ok().and_then(count) {
            Some(counted) => {
                println!("tokens\t{}", counted.tokens);
                println!("literals\t{}", counted.literal_bytes);
                for name in counted.names {
                    println!("name\t{name}");
                }
                for comment in counted.comments {
                    println!("comment\t{comment}");
                }
            }
            None => println!("data\t{}", read.len()),
        }
    }
}

fn source_file(tokens: TokenStream) -> bool {
    if let Ok(file) = syn::parse2::<syn::LitStr>(tokens.clone()) {
        let name = file.value();
        let leaf = name.rsplit(['/', '\\']).next().unwrap();
        return !leaf.eq_ignore_ascii_case(".go2rust-files")
            && leaf
                .rsplit_once('.')
                .is_none_or(|(_, ext)| !ext.eq_ignore_ascii_case("lines"));
    }
    let Ok(call) = syn::parse2::<syn::Macro>(tokens) else {
        return false;
    };
    let Some(TokenTree::Literal(end)) = call.tokens.into_iter().last() else {
        return false;
    };
    let Ok(tail) = syn::parse_str::<syn::LitStr>(&end.to_string()) else {
        return false;
    };
    call.path.is_ident("concat")
        && std::path::Path::new(&tail.value())
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
}

fn checked_includes(stream: TokenStream, attribute: bool) -> bool {
    let tokens: Vec<_> = stream.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
        if let TokenTree::Group(group) = token {
            let attr = group.delimiter() == Delimiter::Bracket
                && index > 0
                && matches!(&tokens[index-1], TokenTree::Punct(p) if matches!(p.as_char(), '#' | '!'));
            if !checked_includes(group.stream(), attribute || attr) {
                return false;
            }
        }
        let [TokenTree::Ident(name), TokenTree::Punct(mark), value, ..] = &tokens[index..] else {
            continue;
        };
        if mark.as_char() == '!' && (name == "include" || name == "r#include") {
            let TokenTree::Group(args) = value else {
                return false;
            };
            if !source_file(args.stream()) {
                return false;
            }
        }
        if attribute
            && mark.as_char() == '='
            && name == "path"
            && !source_file(value.clone().into())
        {
            return false;
        }
    }
    true
}

struct Counted {
    tokens: usize,
    literal_bytes: usize,
    names: Vec<String>,
    comments: Vec<String>,
}

fn count(text: &str) -> Option<Counted> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let stream: TokenStream = text.parse().ok()?;
    let mut leaves = Leaves { text, tokens: 0, literal_bytes: 0, covered: Vec::new(), documentation: Vec::new() };
    leaves.walk(stream.clone());
    let mut comments = Vec::new();
    let mut end = 0;
    for span in &leaves.covered {
        comments.extend(comment_lines(&text[end..span.start]));
        end = span.end;
    }
    comments.extend(comment_lines(&text[end..]));
    for span in &leaves.documentation {
        comments.extend(comment_lines(&text[span.clone()]));
    }
    let mut names = Names(Vec::new());
    names.stream(stream);
    Some(Counted { tokens: leaves.tokens, literal_bytes: leaves.literal_bytes, names: names.0, comments })
}

struct Leaves<'a> {
    text: &'a str,
    tokens: usize,
    literal_bytes: usize,
    covered: Vec<Range<usize>>,
    documentation: Vec<Range<usize>>,
}

impl Leaves<'_> {
    fn is_comment(&self, span: &Range<usize>) -> bool {
        let text = &self.text[span.clone()];
        text.starts_with("//") || text.starts_with("/*")
    }

    fn walk(&mut self, stream: TokenStream) {
        let mut trees = stream.into_iter().peekable();
        while let Some(tree) = trees.next() {
            let span = tree.span().byte_range();
            if self.is_comment(&span) {
                if self.documentation.last() != Some(&span) {
                    self.covered.push(span.clone());
                    self.documentation.push(span);
                }
                continue;
            }
            match tree {
                TokenTree::Group(group) => {
                    self.covered.push(group.span_open().byte_range());
                    self.tokens += if group.delimiter() == Delimiter::None { 0 } else { 2 };
                    self.walk(group.stream());
                    self.covered.push(group.span_close().byte_range());
                }
                TokenTree::Punct(mark) if mark.as_char() == ',' && trees.peek().is_none() => self.covered.push(span),
                TokenTree::Ident(word) if word == "true" || word == "false" => {
                    self.tokens += 1;
                    self.literal_bytes += span.len();
                    self.covered.push(span);
                }
                TokenTree::Punct(_) | TokenTree::Ident(_) => {
                    self.tokens += 1;
                    self.covered.push(span);
                }
                TokenTree::Literal(_) => {
                    self.tokens += 1;
                    self.literal_bytes += span.len();
                    self.covered.push(span);
                }
            }
        }
    }
}

fn comment_lines(gap: &str) -> impl Iterator<Item = String> + '_ {
    gap.lines()
        .map(|line| {
            let line = line.trim();
            for marker in ["///", "//!", "//"] {
                if let Some(body) = line.strip_prefix(marker) {
                    return body.trim();
                }
            }
            let body = line.strip_prefix("/*").unwrap_or(line);
            body.strip_suffix("*/").unwrap_or(body).trim()
        })
        .filter(|line| !line.is_empty())
        .map(|line| line.replace('\t', " "))
}

struct Names(Vec<String>);

impl Names {
    fn add(&mut self, name: &proc_macro2::Ident) {
        self.0.push(name.to_string());
    }

    fn stream(&mut self, stream: TokenStream) {
        if let Ok(file) = syn::parse2::<syn::File>(stream.clone()) {
            self.visit_file(&file);
        } else if let Ok(values) = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated.parse2(stream.clone()) {
            for value in &values {
                self.visit_expr(value);
            }
        } else if let Ok(statements) = syn::Block::parse_within.parse2(stream.clone()) {
            for statement in &statements {
                self.visit_stmt(statement);
            }
        } else {
            self.unparsed(stream);
        }
    }

    fn unparsed(&mut self, stream: TokenStream) {
        const DECLARES: [&str; 11] =
            ["let", "mut", "ref", "fn", "struct", "enum", "trait", "type", "const", "static", "mod"];
        let mut declares = false;
        let mut lifetime = false;
        for tree in stream {
            match tree {
                TokenTree::Ident(name) => {
                    let keyword = DECLARES.contains(&name.to_string().as_str());
                    if declares && !keyword && !lifetime {
                        self.add(&name);
                    }
                    declares = keyword;
                    lifetime = false;
                }
                TokenTree::Punct(mark) => {
                    declares = mark.as_char() == '|';
                    lifetime = mark.as_char() == '\'' && mark.spacing() == Spacing::Joint;
                }
                TokenTree::Group(group) => {
                    self.stream(group.stream());
                    declares = false;
                }
                TokenTree::Literal(_) => declares = false,
            }
        }
    }
}

impl<'ast> Visit<'ast> for Names {
    fn visit_macro(&mut self, i: &'ast syn::Macro) {
        self.stream(i.tokens.clone());
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        self.add(&i.sig.ident);
        visit::visit_item_fn(self, i);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if i.trait_.is_none() {
            for part in &i.items {
                match part {
                    syn::ImplItem::Fn(method) => self.add(&method.sig.ident),
                    syn::ImplItem::Const(value) => self.add(&value.ident),
                    syn::ImplItem::Type(named) => self.add(&named.ident),
                    syn::ImplItem::Macro(_) | syn::ImplItem::Verbatim(_) => {}
                    other => panic!("a kind of item this doesn't know, in an impl: {other:?}", other = std::mem::discriminant(other)),
                }
            }
        }
        visit::visit_item_impl(self, i);
    }

    fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
        self.add(&i.sig.ident);
        visit::visit_trait_item_fn(self, i);
    }

    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        self.add(&i.ident);
        visit::visit_item_struct(self, i);
    }

    fn visit_item_union(&mut self, i: &'ast syn::ItemUnion) {
        self.add(&i.ident);
        visit::visit_item_union(self, i);
    }

    fn visit_item_enum(&mut self, i: &'ast syn::ItemEnum) {
        self.add(&i.ident);
        visit::visit_item_enum(self, i);
    }

    fn visit_variant(&mut self, i: &'ast syn::Variant) {
        self.add(&i.ident);
        visit::visit_variant(self, i);
    }

    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) {
        self.add(&i.ident);
        visit::visit_item_trait(self, i);
    }

    fn visit_item_type(&mut self, i: &'ast syn::ItemType) {
        self.add(&i.ident);
        visit::visit_item_type(self, i);
    }

    fn visit_item_const(&mut self, i: &'ast syn::ItemConst) {
        self.add(&i.ident);
        visit::visit_item_const(self, i);
    }

    fn visit_item_static(&mut self, i: &'ast syn::ItemStatic) {
        self.add(&i.ident);
        visit::visit_item_static(self, i);
    }

    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        self.add(&i.ident);
        visit::visit_item_mod(self, i);
    }

    fn visit_item_macro(&mut self, i: &'ast syn::ItemMacro) {
        if let Some(name) = &i.ident {
            self.add(name);
        }
        visit::visit_item_macro(self, i);
    }

    fn visit_use_rename(&mut self, i: &'ast syn::UseRename) {
        self.add(&i.rename);
    }

    fn visit_field(&mut self, i: &'ast syn::Field) {
        if let Some(name) = &i.ident {
            self.add(name);
        }
        visit::visit_field(self, i);
    }

    fn visit_generic_param(&mut self, i: &'ast syn::GenericParam) {
        match i {
            syn::GenericParam::Lifetime(lifetime) => self.add(&lifetime.lifetime.ident),
            syn::GenericParam::Type(named) => self.add(&named.ident),
            syn::GenericParam::Const(value) => self.add(&value.ident),
        }
        visit::visit_generic_param(self, i);
    }

    fn visit_label(&mut self, i: &'ast syn::Label) {
        self.add(&i.name.ident);
    }

    fn visit_pat_ident(&mut self, i: &'ast syn::PatIdent) {
        let may_be_a_constant = i.by_ref.is_none() && i.mutability.is_none() && i.subpat.is_none();
        if !may_be_a_constant || !i.ident.to_string().starts_with(char::is_uppercase) {
            self.add(&i.ident);
        }
        visit::visit_pat_ident(self, i);
    }
}

#[cfg(test)]
mod tests {
    use super::count;

    fn tokens(text: &str) -> usize {
        count(text).expect("Rust tokens").tokens
    }

    fn names(text: &str) -> Vec<String> {
        count(text).expect("Rust tokens").names
    }

    #[test]
    fn a_trailing_comma_is_no_token() {
        assert_eq!(tokens("f(a, b);"), tokens("f(\n    a,\n    b,\n);"));
        assert_eq!(tokens("f(a, b);") + 2, tokens("f(a, b, c);"));
    }

    #[test]
    fn a_longer_way_to_write_a_literal_counts() {
        let literals = |text: &str| count(text).expect("Rust tokens").literal_bytes;
        assert_eq!(literals("/// Of f\nfn f() { g(\"H\", 1u8) }"), 6);
        assert_eq!(literals("fn f() { g(\"\\u{000048}\", 1u8) }"), 15);
        assert_eq!(literals(&format!("fn f() {{ g(\"{}\") }}", "a".repeat(60_000))), 60_002);
    }

    #[test]
    fn comments_are_counted_apart_from_tokens() {
        let counted = count("//! Of the file\n/// Of f\n// Plain\nfn f() { /* inside */ g(\"// text\") }").expect("Rust tokens");
        assert_eq!(counted.tokens, tokens("fn f() { g(\"// text\") }"));
        let mut comments = counted.comments;
        comments.sort();
        assert_eq!(comments, ["Of f", "Of the file", "Plain", "inside"]);
    }

    #[test]
    fn names_are_those_the_text_declares() {
        assert_eq!(
            names("fn f<'a, T>(x: &'a T) { let (y, mut z) = g(x); 'l: loop { h(|w| w + y) } }"),
            ["f", "a", "T", "x", "y", "z", "l", "w"]
        );
        assert_eq!(names("struct S { a: u8 } impl S { fn m(&self) {} } impl Drop for S { fn drop(&mut self) {} }"), ["S", "a", "m"]);
        assert_eq!(names("fn f() { match x { None => 1, other => 2 } }"), ["f", "other"]);
    }

    #[test]
    fn names_inside_macro_calls_count() {
        assert_eq!(names("fn f() { println!(\"{}\", { let hidden = 1; hidden }); }"), ["f", "hidden"]);
        assert_eq!(names("fn f() { odd!(let hidden => 1); odd!(a => |hidden_2| 3) }"), ["f", "hidden", "hidden_2"]);
    }

    #[test]
    fn what_is_not_rust_has_no_tokens() {
        assert!(count("an 'unfinished \" string").is_none());
    }
}
