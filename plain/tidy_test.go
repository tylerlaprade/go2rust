package plain

import (
	"strings"
	"testing"
)

func translatedFrom(items string) (rust string, overflows bool, left string) {
	files := []File{{Main: true, header: fileStart, Rust: items + "\n"}}
	overflows = finish(files)
	rust = strings.TrimSpace(strings.TrimPrefix(files[0].Rust, "// Translated from Go by go2rust."))
	return strings.TrimSpace(rust), overflows, left
}

func TestASmallProgramIsTidy(t *testing.T) {
	for _, tidy := range []struct{ name, from, to string }{
		{"a variable that never changes", `let mut a: isize = 1isize; f(a);`, `let a: isize = 1isize; f(a);`},
		{"a variable that changes", `let mut a: isize = 1isize; a = 2isize; f(a);`, `let mut a: isize = 1isize; a = 2isize; f(a);`},
		{"a field that changes", `let mut p: P = b; p.x = 2isize; f(p.x);`, `let mut p: P = b; p.x = 2isize; f(p.x);`},
		{"one name for two variables", `let mut a: isize = 1isize; { let mut a: isize = 2isize; a += 1isize; f(a); } f(a);`, `let a: isize = 1isize; { let mut a: isize = 2isize; a += 1isize; f(a); } f(a);`},
		{"a pair where one changes", `let (mut a, mut b): (isize, isize) = g(); a += 1isize; f(a + b);`, `let (mut a, b): (isize, isize) = g(); a += 1isize; f(a + b);`},
		{"spare parentheses", `let mut a: isize = (b); if (a == 1isize) { f((a)); }`, `let a: isize = b; if a == 1 { f(a); }`},
		{"parentheses around a lent record", `f(&(Step { n: 1 })); f(Some(&(a::Step { n: 1 })), 2);`, `f(&Step { n: 1 }); f(Some(&a::Step { n: 1 }), 2);`},
		{"parentheses around a record before a block", `for a in &(Step { n: b }) { f(a); }`, `for a in &(Step { n: b }) { f(a); }`},
		{"parentheses that group", `let mut a: bool = (b == c) == d; f(a);`, `let a: bool = (b == c) == d; f(a);`},
		{"a counter nobody reads", `for (k1, v2) in l.into_iter().enumerate() { f(v2); }`, `for v2 in l.into_iter() { f(v2); }`},
		{"a loop that only counts", `for (k1, v2) in l.into_iter().enumerate() { f(a); }`, `for _ in l.into_iter() { f(a); }`},
		{"text read for its length", `for (k1, v2) in l.char_indices().map(b) { f(a); }`, `for (_, _) in l.char_indices().map(b) { f(a); }`},
		{"a copy that only changes", `for (k1, mut x) in l.into_iter().enumerate() { x.y = b; }`, `for mut x in l.into_iter() { x.y = b; }`},
		{"a counter somebody reads", `for (k1, v2) in l.into_iter().enumerate() { f(k1, v2); }`, `for (k1, v2) in l.into_iter().enumerate() { f(k1, v2); }`},
	} {
		got, _, left := translatedFrom("fn main() { " + tidy.from + " }")
		if want := "fn main() { " + tidy.to + " }"; strings.Join(strings.Fields(got), " ") != want || left != "" {
			t.Errorf("%s:\n%s%s\nand not\n%s", tidy.name, got, left, want)
		}
	}
}

func TestParenthesesThatGroupNothingGo(t *testing.T) {
	for from, to := range map[string]string{
		`(a + b) + c`:                       `a + b + c`,
		`a + (b + c)`:                       `a + (b + c)`,
		`a + (b * c)`:                       `a + b * c`,
		`(a + b) * c`:                       `(a + b) * c`,
		`a - (b - c)`:                       `a - (b - c)`,
		`((a * b)) + c`:                     `(a * b) + c`,
		`((a)) + c`:                         `a + c`,
		`((a + b))`:                         `a + b`,
		`(a << 1u32) + b`:                   `(a << 1) + b`,
		`a << (1u32 + b)`:                   `a << (1u32 + b)`,
		`a | (b << 2u32)`:                   `a | b << 2`,
		`(a & b) | c`:                       `a & b | c`,
		`(a & b) == c`:                      `a & b == c`,
		`(a == b) == c`:                     `(a == b) == c`,
		`((a > b) && (b > c)) || d`:         `a > b && b > c || d`,
		`(a || b) && c`:                     `(a || b) && c`,
		`!(a && b)`:                         `!(a && b)`,
		`!(a)`:                              `!a`,
		`-(a + b)`:                          `-(a + b)`,
		`a - (-b)`:                          `a - -b`,
		`(-a) * b`:                          `-a * b`,
		`(-a).abs()`:                        `(-a).abs()`,
		`(a.b).c`:                           `a.b.c`,
		`(a.b)(c)`:                          `(a.b)(c)`,
		`(*a).b`:                            `(*a).b`,
		`(a as usize) < b`:                  `(a as usize) < b`,
		`(a + (b as usize)) < c`:            `(a + b as usize) < c`,
		`(a as usize) << 1u32`:              `(a as usize) << 1`,
		`a < (b as usize)`:                  `a < b as usize`,
		`(a as usize) > b`:                  `a as usize > b`,
		`(a + b) as usize`:                  `(a + b) as usize`,
		`(a as u8) as usize`:                `a as u8 as usize`,
		`(P { x: a }) == b`:                 `(P { x: a }) == b`,
		`l.iter().map(|x| (x + a))`:         `l.iter().map(|x| x + a)`,
		`(0isize..).zip(l)`:                 `(0isize..).zip(l)`,
		`a > (b)`:                           `a > b`,
		`g::<T>((a + b))`:                   `g::<T>(a + b)`,
		`(1isize << a) == 4isize`:           `1isize << a == 4`,
		`a == (5isize.pow(b))`:              `a == 5isize.pow(b)`,
		`a == (-1isize)`:                    `a == -1`,
		`Vec::<Vec<T>>::new()`:              `Vec::<Vec<T>>::new()`,
		`a + (match b { 1 => d })`:          `a + (match b { 1 => d })`,
		`(a.wrapping_div(b)) + (c.d(e, f))`: `a.wrapping_div(b) + c.d(e, f)`,
		`println!("{}", (a + (b * c)))`:     `println!("{}", a + b * c)`,
		`(a + &(b + c)) + &d`:               `a + &(b + c) + &d`,
		`(a, (b + c))`:                      `(a, b + c)`,
	} {
		got, _, _ := translatedFrom("fn main() { f(" + from + "); }")
		if want := "fn main() { f(" + to + "); }"; strings.Join(strings.Fields(got), " ") != want {
			t.Errorf("%s becomes\n%s\nand not\n%s", from, got, want)
		}
	}
}

func TestAFunctionEndsInItsResult(t *testing.T) {
	for from, to := range map[string]string{
		`let x = a * 2; return x;`:     `a * 2`,
		`return a;`:                    `a`,
		`f(a); return (a, b);`:         `f(a); (a, b)`,
		`f(a); return;`:                `f(a);`,
		`if a { return b; } return c;`: `if a { return b; } c`,
		`if a { return b; } else { return c; } unreachable!();`: `if a { b } else { c }`,
		`{ f(a); return b; }`: `{ f(a); b }`,
		`loop { return a; }`:  `loop { return a; }`,
		`return { f(a); b };`: `return { f(a); b };`,
		`match a { 1 => { return b; } _ => { return c; } } unreachable!();`: `match a { 1 => { b } _ => { c } }`,
		`match a { 1 => { return b; } _ => {} } return c;`:                  `match a { 1 => { return b; } _ => {} } c`,
	} {
		got, _, left := translatedFrom("pub fn g(a: T, b: T, c: T) -> T { " + from + " } fn main() { g(a, b, c); }")
		if want := "pub fn g(a: T, b: T, c: T) -> T { " + to + " } fn main() { g(a, b, c); }"; strings.Join(strings.Fields(got), " ") != want || left != "" {
			t.Errorf("%s becomes\n%s%s\nand not\n%s", from, got, left, want)
		}
	}
}

func TestOnlyWholeNumbersThatCanOverflowNeedTheSetting(t *testing.T) {
	for statement, needed := range map[string]bool{
		`f(a);`:                        false,
		`f(-1isize);`:                  false,
		`f(a.clone() + &b);`:           false,
		`f(a.clone() + "b");`:          false,
		`f(a / 2isize);`:               false,
		`f(a << 3usize);`:              false,
		`for x in 0..n { f(x); }`:      false,
		`f(a + b);`:                    true,
		`f(a - 1isize);`:               true,
		`f(a * 2isize);`:               true,
		`f(-a);`:                       true,
		`a += 1isize;`:                 true,
		`a -= 1isize;`:                 true,
		`a *= b;`:                      true,
		`f(l[(n - 1isize) as usize]);`: true,
	} {
		if _, overflows, left := translatedFrom("fn main() { " + statement + " }"); overflows != needed || left != "" {
			t.Errorf("%s: %v %s", statement, overflows, left)
		}
	}
}

func TestOnlyAConstantInAPatternDeniesUnreachablePatterns(t *testing.T) {
	for from, want := range map[string]bool{
		`match a { LIMIT => { f(); } _ => {} }`:              true,
		`match a { 1 | N => { f(); } _ => {} }`:              true,
		`match a { Err(b) => { f(b); } None => {} _ => {} }`: false,
		`match a { b => { f(b); } }`:                         false,
		`match a { 1 => { f(); } _ => {} }`:                  false,
	} {
		files := []File{{Main: true, start: fileStart, Rust: "fn main() { " + from + " }\n"}}
		finish(files)
		if got := strings.Contains(files[0].Rust, "#![deny(unreachable_patterns)]\n"); got != want {
			t.Errorf("%s: %v", from, got)
		}
	}
}
