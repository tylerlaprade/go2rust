// Translated from Go by go2rust.

use super::*;
use go_bufio as bufio;
use go_fmt as fmt;
use go_os as os;
use go_sort as sort;
use go_strings as strings;
use go_unicode as unicode;
use gort::{prelude::*, Map, Slice};

pub const text: GoString = GoString::lit(
    r"The quick brown fox jumps over the lazy dog.
The dog sleeps; the fox does not.

Café, naïve, CAFÉ!",
);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Count {
    pub Word: GoString,
    pub Times: isize,
}

pub fn words(line: GoString) -> Slice<GoString> {
    strings::FieldsFunc(
        strings::ToLower(line),
        gort::func!(move |r: i32| -> bool {
            !unicode::IsLetter(r)
        }),
    )
}

pub fn countWords(
    scanner: Ptr<bufio::Scanner>,
) -> (Map<GoString, isize>, Map<isize, Slice<GoString>>, error) {
    let counts: Map<GoString, isize> = Map::<GoString, isize>::new();
    let byLength: Map<isize, Slice<GoString>> = Map::<isize, Slice<GoString>>::new();
    while bufio::Scanner::Scan(scanner) {
        for (_, word) in words(bufio::Scanner::Text(scanner)).range() {
            if get!(counts[word]) == 0 {
                let n: isize = word.to_runes().len();
                set!(byLength[n] = get!(byLength[n]).append(&[word]));
            }
            counts.update(word, |old| old + 1);
        }
    }
    (counts, byLength, bufio::Scanner::Err(scanner))
}

pub fn top(counts: Map<GoString, isize>, n: isize) -> Slice<Count> {
    let ranked: Ptr<Slice<Count>> = Ptr::new(Slice::<Count>::make(0, counts.len()));
    for (word, times) in counts.range() {
        ranked.store(ranked.load().append(&[Count {
            Word: word,
            Times: times,
        }]));
    }
    sort::Slice(
        Iface::new(ranked.load()),
        gort::func!(move |i: isize, j: isize| -> bool {
            if get!(ranked[i].Times) != get!(ranked[j].Times) {
                return get!(ranked[i].Times) > get!(ranked[j].Times);
            }
            get!(ranked[i].Word) < get!(ranked[j].Word)
        }),
    );
    if ranked.load().len() > n {
        ranked.store(ranked.load().part(..n));
    }
    ranked.load()
}

pub fn reverse(s: GoString) -> GoString {
    let runes: Slice<i32> = s.to_runes();
    {
        let (mut i, mut j): (isize, isize) = (0, runes.len() - 1);
        while i < j {
            let (v1, v2) = (get!(runes[j]), get!(runes[i]));
            set!(runes[i] = v1);
            set!(runes[j] = v2);
            (i, j) = (i + 1, j - 1);
        }
    }
    GoString::from_runes(&runes)
}

pub fn main_go() {
    let (counts, byLength, err): (Map<GoString, isize>, Map<isize, Slice<GoString>>, error) =
        countWords(bufio::NewScanner(
            Iface::new(strings::NewReader(text)).to::<go_io::Reader>(),
        ));
    if !err.is_nil() {
        fmt::Fprintln(
            Iface::new(os::Stderr.load()).to::<go_io::Writer>(),
            variadic![err.to_any()],
        );
        os::Exit(1);
    }
    for (_, c) in top(counts, 4).range() {
        fmt::Printf(
            GoString::lit("%-5s %s\n"),
            args![c.Word, strings::Repeat(GoString::lit("*"), c.Times)],
        );
    }
    fmt::Println(args![get!(byLength[5]), byLength.len()]);
    counts.delete(&GoString::lit("the"));
    {
        let (_, ok): (_, bool) = counts.get_ok(&GoString::lit("the"));
        if !ok {
            fmt::Println(args![
                GoString::lit("the is gone,"),
                counts.len(),
                GoString::lit("words left")
            ]);
        }
    }
    for (i, r) in GoString::lit("né").runes() {
        fmt::Print(args![
            i,
            GoString::lit(":"),
            GoString::from_rune(r as i64),
            GoString::lit(" ")
        ]);
    }
    fmt::Println(args![reverse(GoString::lit("naïve"))]);
    let letters: Slice<GoString> = Slice::from(vec![
        GoString::lit("a"),
        GoString::lit("b"),
        GoString::lit("c"),
        GoString::lit("d"),
        GoString::lit("e"),
    ]);
    let mut middle: Slice<GoString> = letters.part(1..3);
    middle = middle.append(&[GoString::lit("X")]);
    gort::slice::copy(&letters, &Slice::from(vec![GoString::lit("A")]));
    fmt::Println(args![letters, middle, middle.len(), middle.cap()]);
}
