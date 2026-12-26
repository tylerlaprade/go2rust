// Translated from Go by go2rust.

use super::*;
use go_bufio as bufio;
use go_fmt as fmt;
use go_os as os;
use go_sort as sort;
use go_strings as strings;
use go_unicode as unicode;
use gort::prelude::*;

pub const text: GoString = GoString::lit("The quick brown fox jumps over the lazy dog.\nThe dog sleeps; the fox does not.\n\nCafé, naïve, CAFÉ!");
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Count {
    pub Word: GoString,
    pub Times: isize,
}

pub fn words(mut line: GoString) -> gort::Slice<GoString> {
    return strings::FieldsFunc(
        strings::ToLower(line),
        gort::func!(move |mut r: i32| -> bool {
            return !unicode::IsLetter(r);
        }),
    );
}

pub fn countWords(
    mut scanner: Ptr<bufio::Scanner>,
) -> (
    gort::Map<GoString, isize>,
    gort::Map<isize, gort::Slice<GoString>>,
    error,
) {
    let mut counts: gort::Map<GoString, isize> = gort::Map::<GoString, isize>::new();
    let mut byLength: gort::Map<isize, gort::Slice<GoString>> =
        gort::Map::<isize, gort::Slice<GoString>>::new();
    {
        while bufio::Scanner::Scan(scanner) {
            for (_, mut word) in words(bufio::Scanner::Text(scanner)).range() {
                if get!(counts[word]) == 0isize {
                    let mut n: isize = word.to_runes().len();
                    set!(byLength[n] = get!(byLength[n]).append(&[word]));
                }
                counts.update(word, |old| old + 1isize);
            }
        }
    }
    return (counts, byLength, bufio::Scanner::Err(scanner));
}

pub fn top(mut counts: gort::Map<GoString, isize>, mut n: isize) -> gort::Slice<Count> {
    let ranked: Ptr<gort::Slice<Count>> =
        Ptr::new(gort::Slice::<Count>::make(0isize, counts.len()));
    for (mut word, mut times) in counts.range() {
        ranked.store(ranked.load().append(&[Count {
            Word: word,
            Times: times,
        }]));
    }
    sort::Slice(
        Iface::new(ranked.load()),
        gort::func!(move |mut i: isize, mut j: isize| -> bool {
            if get!(ranked[i].Times) != get!(ranked[j].Times) {
                return get!(ranked[i].Times) > get!(ranked[j].Times);
            }
            return get!(ranked[i].Word) < get!(ranked[j].Word);
        }),
    );
    if ranked.load().len() > n {
        ranked.store(ranked.load().slice(None, Some(n), None));
    }
    return ranked.load();
}

pub fn reverse(mut s: GoString) -> GoString {
    let mut runes: gort::Slice<i32> = s.to_runes();
    {
        let (mut i, mut j): (isize, isize) = (0isize, runes.len() - 1isize);
        while i < j {
            {
                let (v1, v2) = (get!(runes[j]), get!(runes[i]));
                set!(runes[i] = v1);
                set!(runes[j] = v2);
            }
            (i, j) = (i + 1isize, j - 1isize);
        }
    }
    return GoString::from_runes(&runes);
}

pub fn main_go() {
    let (mut counts, mut byLength, mut err): (
        gort::Map<GoString, isize>,
        gort::Map<isize, gort::Slice<GoString>>,
        error,
    ) = countWords(bufio::NewScanner(
        Iface::new(strings::NewReader(text)).to::<go_io::Reader>(),
    ));
    if !err.is_nil() {
        fmt::Fprintln(
            Iface::new(os::Stderr().load()).to::<go_io::Writer>(),
            variadic![err.to_any()],
        );
        os::Exit(1isize);
    }
    for (_, mut c) in top(counts, 4isize).range() {
        fmt::Printf(
            GoString::lit("%-5s %s\n"),
            args![c.Word, strings::Repeat(GoString::lit("*"), c.Times)],
        );
    }
    fmt::Println(args![get!(byLength[5isize]), byLength.len()]);
    counts.delete(&GoString::lit("the"));
    {
        let (_, mut ok): (_, bool) = counts.get_ok(&GoString::lit("the"));
        if !ok {
            fmt::Println(args![
                GoString::lit("the is gone,"),
                counts.len(),
                GoString::lit("words left")
            ]);
        }
    }
    for (mut i, mut r) in GoString::lit("né").runes() {
        fmt::Print(args![
            i,
            GoString::lit(":"),
            GoString::from_rune(r as i64),
            GoString::lit(" ")
        ]);
    }
    fmt::Println(args![reverse(GoString::lit("naïve"))]);
    let mut letters: gort::Slice<GoString> = gort::Slice::from(vec![
        GoString::lit("a"),
        GoString::lit("b"),
        GoString::lit("c"),
        GoString::lit("d"),
        GoString::lit("e"),
    ]);
    let mut middle: gort::Slice<GoString> = letters.slice(Some(1isize), Some(3isize), None);
    middle = middle.append(&[GoString::lit("X")]);
    gort::slice::copy(&letters, &gort::Slice::from(vec![GoString::lit("A")]));
    fmt::Println(args![letters, middle, middle.len(), middle.cap()]);
}
