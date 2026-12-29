use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use std::ops::Range;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

fn main() {
    for path in std::env::args().skip(1) {
        let read = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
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
        .map(|line| line.trim_matches(|c: char| c.is_whitespace() || matches!(c, '/' | '*' | '!')))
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
            values.iter().for_each(|value| self.visit_expr(value));
        } else if let Ok(statements) = syn::Block::parse_within.parse2(stream.clone()) {
            statements.iter().for_each(|statement| self.visit_stmt(statement));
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
    fn visit_macro(&mut self, called: &'ast syn::Macro) {
        self.stream(called.tokens.clone());
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.add(&item.sig.ident);
        visit::visit_item_fn(self, item);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if item.trait_.is_none() {
            for part in &item.items {
                match part {
                    syn::ImplItem::Fn(method) => self.add(&method.sig.ident),
                    syn::ImplItem::Const(value) => self.add(&value.ident),
                    syn::ImplItem::Type(named) => self.add(&named.ident),
                    syn::ImplItem::Macro(_) | syn::ImplItem::Verbatim(_) => {}
                    other => panic!("a kind of item this doesn't know, in an impl: {other:?}", other = std::mem::discriminant(other)),
                }
            }
        }
        visit::visit_item_impl(self, item);
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        self.add(&item.sig.ident);
        visit::visit_trait_item_fn(self, item);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.add(&item.ident);
        visit::visit_item_struct(self, item);
    }

    fn visit_item_union(&mut self, item: &'ast syn::ItemUnion) {
        self.add(&item.ident);
        visit::visit_item_union(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        self.add(&item.ident);
        visit::visit_item_enum(self, item);
    }

    fn visit_variant(&mut self, variant: &'ast syn::Variant) {
        self.add(&variant.ident);
        visit::visit_variant(self, variant);
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        self.add(&item.ident);
        visit::visit_item_trait(self, item);
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        self.add(&item.ident);
        visit::visit_item_type(self, item);
    }

    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.add(&item.ident);
        visit::visit_item_const(self, item);
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.add(&item.ident);
        visit::visit_item_static(self, item);
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.add(&item.ident);
        visit::visit_item_mod(self, item);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if let Some(name) = &item.ident {
            self.add(name);
        }
        visit::visit_item_macro(self, item);
    }

    fn visit_use_rename(&mut self, renamed: &'ast syn::UseRename) {
        self.add(&renamed.rename);
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        if let Some(name) = &field.ident {
            self.add(name);
        }
        visit::visit_field(self, field);
    }

    fn visit_generic_param(&mut self, parameter: &'ast syn::GenericParam) {
        match parameter {
            syn::GenericParam::Lifetime(lifetime) => self.add(&lifetime.lifetime.ident),
            syn::GenericParam::Type(named) => self.add(&named.ident),
            syn::GenericParam::Const(value) => self.add(&value.ident),
        }
        visit::visit_generic_param(self, parameter);
    }

    fn visit_label(&mut self, label: &'ast syn::Label) {
        self.add(&label.name.ident);
    }

    fn visit_pat_ident(&mut self, pattern: &'ast syn::PatIdent) {
        let may_be_a_constant = pattern.by_ref.is_none() && pattern.mutability.is_none() && pattern.subpat.is_none();
        if !may_be_a_constant || !pattern.ident.to_string().starts_with(char::is_uppercase) {
            self.add(&pattern.ident);
        }
        visit::visit_pat_ident(self, pattern);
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
