// Translated from Go by go2rust.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_mut,
    unused_variables,
    unused_parens,
    unreachable_code,
    arithmetic_overflow,
    unconditional_panic,
    dead_code,
    unused_imports,
    clippy::all
)]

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

pub fn words(mut line: GoString) -> Slice<GoString> {
    return {
        let a1 = strings::ToLower(line);
        let a2 = Func::from(move |mut r: i32| -> bool {
            return !unicode::IsLetter(r);
        });
        strings::FieldsFunc(a1, a2)
    };
}

pub fn countWords(
    mut scanner: Ptr<bufio::Scanner>,
) -> (Map<GoString, isize>, Map<isize, Slice<GoString>>, error) {
    let mut counts: Map<GoString, isize> = Map::<GoString, isize>::new();
    let mut byLength: Map<isize, Slice<GoString>> = Map::<isize, Slice<GoString>>::new();
    {
        while bufio::Scanner::Scan(scanner) {
            for (k1, v2) in words(bufio::Scanner::Text(scanner)).range() {
                let mut word: GoString = v2;
                if counts.get(&word) == 0isize {
                    let mut n: isize = {
                        let t3 = word.to_runes();
                        t3
                    }
                    .len();
                    byLength.insert(n, {
                        let t4 = byLength.get(&n);
                        t4.append(&[word])
                    });
                }
                {
                    let value = (counts.get(&word) + 1isize);
                    counts.insert(word, value)
                };
            }
        }
    }
    return (counts, byLength, bufio::Scanner::Err_(scanner));
}

pub fn top(mut counts: Map<GoString, isize>, mut n: isize) -> Slice<Count> {
    let ranked: Ptr<Slice<Count>> = Ptr::new(Slice::<Count>::make(0isize, counts.len()));
    for (k1, v2) in counts.range() {
        let mut word: GoString = k1;
        let mut times: isize = v2;
        ranked.store({
            let t3 = ranked.load();
            let a4 = Count {
                Word: word,
                Times: times,
            };
            t3.append(&[a4])
        });
    }
    {
        let a5 = Iface::new(ranked.load());
        let a18 = Func::from(move |mut i: isize, mut j: isize| -> bool {
            if ({
                let t6 = ranked.load();
                let t7 = i;
                t6.elem_ptr(t7).with(|v_| v_.Times)
            } != {
                let t8 = ranked.load();
                let t9 = j;
                t8.elem_ptr(t9).with(|v_| v_.Times)
            }) {
                return ({
                    let t10 = ranked.load();
                    let t11 = i;
                    t10.elem_ptr(t11).with(|v_| v_.Times)
                } > {
                    let t12 = ranked.load();
                    let t13 = j;
                    t12.elem_ptr(t13).with(|v_| v_.Times)
                });
            }
            return ({
                let t14 = ranked.load();
                let t15 = i;
                t14.elem_ptr(t15).with(|v_| v_.Word)
            } < {
                let t16 = ranked.load();
                let t17 = j;
                t16.elem_ptr(t17).with(|v_| v_.Word)
            });
        });
        sort::Slice_(a5, a18)
    };
    if ({
        let t19 = ranked.load();
        t19
    }
    .len()
        > n)
    {
        ranked.store({
            let t20 = ranked.load();
            t20.slice(None, Some(n), None)
        });
    }
    return ranked.load();
}

pub fn reverse(mut s: GoString) -> GoString {
    let mut runes: Slice<i32> = s.to_runes();
    {
        let v1 = 0isize;
        let v2 = (runes.len() - 1isize);
        let mut i: isize = v1;
        let mut j: isize = v2;
        while i < j {
            {
                let t3 = runes;
                let t4 = i;
                let t5 = runes;
                let t6 = j;
                let v7 = runes.get(j);
                let v8 = runes.get(i);
                t3.elem_ptr(t4).store(v7);
                t5.elem_ptr(t6).store(v8);
            }
            {
                let v9 = (i + 1isize);
                let v10 = (j - 1isize);
                i = v9;
                j = v10;
            }
        }
    }
    return GoString::from_runes(&runes);
}

pub fn main_go() {
    let (mut counts, mut byLength, mut err): (
        Map<GoString, isize>,
        Map<isize, Slice<GoString>>,
        error,
    ) = countWords(bufio::NewScanner(
        Iface::new(strings::NewReader(text)).to::<go_io::Reader>(),
    ));
    if !err.is_nil() {
        fmt::Fprintln(
            Iface::new(os::Stderr().load()).to::<go_io::Writer>(),
            Variadic(Slice::from(vec![err.to_any()])),
        );
        os::Exit(1isize);
    }
    for (k1, v2) in top(counts, 4isize).range() {
        let mut c: Count = v2;
        {
            let a3 = Iface::new(c.Word);
            let a4 = Iface::new(strings::Repeat(GoString::lit("*"), c.Times));
            fmt::Printf(
                GoString::lit("%-5s %s\n"),
                Variadic(Slice::from(vec![a3, a4])),
            )
        };
    }
    {
        let a5 = Iface::new(byLength.get(&5isize));
        let a6 = Iface::new(byLength.len());
        fmt::Println(Variadic(Slice::from(vec![a5, a6])))
    };
    counts.delete(&GoString::lit("the"));
    {
        let (_, mut ok): (_, bool) = counts.get_ok(&GoString::lit("the"));
        if !ok {
            fmt::Println(Variadic(Slice::from(vec![
                Iface::new(GoString::lit("the is gone,")),
                Iface::new(counts.len()),
                Iface::new(GoString::lit("words left")),
            ])));
        }
    }
    for (k7, v8) in GoString::lit("né").runes() {
        let mut i: isize = k7;
        let mut r: i32 = v8;
        fmt::Print(Variadic(Slice::from(vec![
            Iface::new(i),
            Iface::new(GoString::lit(":")),
            Iface::new(GoString::from_rune(r as i64)),
            Iface::new(GoString::lit(" ")),
        ])));
    }
    fmt::Println(Variadic(Slice::from(vec![Iface::new(reverse(
        GoString::lit("naïve"),
    ))])));
    let mut letters: Slice<GoString> = Slice::from(vec![
        GoString::lit("a"),
        GoString::lit("b"),
        GoString::lit("c"),
        GoString::lit("d"),
        GoString::lit("e"),
    ]);
    let mut middle: Slice<GoString> = letters.slice(Some(1isize), Some(3isize), None);
    middle = {
        let a9 = GoString::lit("X");
        middle.append(&[a9])
    };
    {
        let t10 = Slice::from(vec![GoString::lit("A")]);
        copy(&letters, &t10)
    };
    {
        let a11 = Iface::new(middle.len());
        let a12 = Iface::new(middle.cap());
        fmt::Println(Variadic(Slice::from(vec![
            Iface::new(letters),
            Iface::new(middle),
            a11,
            a12,
        ])))
    };
}

go_struct!(Count { Word, Times } compare { Word: GoString, Times: isize });
impl GoType for Count {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Count",
            "main",
            gort::Kind::Struct,
            24,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "Word",
                        std::mem::offset_of!(Self, Word),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<isize>(
                        "Times",
                        std::mem::offset_of!(Self, Times),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}
