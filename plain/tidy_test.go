package plain

import (
	"strings"
	"testing"
)

func translatedFrom(items string) (rust string, overflows bool, left string) {
	files := []File{{Module: "main_go", Main: true, Rust: marked("// Translated from Go by go2rust.\n\nuse gort::prelude::*;\n\n" + items + "\n")}}
	names := map[string]bool{}
	for _, name := range strings.Fields("a b c d f g l n p s t x y T X P main") {
		names[name] = true
	}
	overflows, left = Swap(files, names)
	rust = strings.TrimSpace(strings.TrimPrefix(files[0].Rust, "// Translated from Go by go2rust."))
	return rust, overflows, left
}

func TestASmallProgramIsTidy(t *testing.T) {
	for _, tidy := range []struct{ name, from, to string }{
		{"a variable that never changes", `let mut a: isize = 1isize; f(a);`, `let a: isize = 1isize; f(a);`},
		{"a variable that changes", `let mut a: isize = 1isize; a = 2isize; f(a);`, `let mut a: isize = 1isize; a = 2isize; f(a);`},
		{"a field that changes", `let mut p: P = b; p.x = 2isize; f(p.x);`, `let mut p: P = b; p.x = 2isize; f(p.x);`},
		{"one name for two variables", `let mut a: isize = 1isize; { let mut a: isize = 2isize; a += 1isize; f(a); } f(a);`, `let a: isize = 1isize; { let mut a: isize = 2isize; a += 1isize; f(a); } f(a);`},
		{"a pair where one changes", `let (mut a, mut b): (isize, isize) = g(); a += 1isize; f(a + b);`, `let (mut a, b): (isize, isize) = g(); a += 1isize; f(a + b);`},
		{"spare parentheses", `let mut a: isize = (b); if (a == 1isize) { f((a)); }`, `let a: isize = b; if a == 1isize { f(a); }`},
		{"parentheses that group", `let mut a: bool = (b == c) == d; f(a);`, `let a: bool = (b == c) == d; f(a);`},
		{"a counter nobody reads", `for (k1, v2) in l.into_iter().enumerate() { f(v2); }`, `for v2 in l.into_iter() { f(v2); }`},
		{"a loop that only counts", `for (k1, v2) in l.into_iter().enumerate() { f(a); }`, `for _ in l.into_iter() { f(a); }`},
		{"text read for its length", `for (k1, v2) in l.char_indices().map(b) { f(a); }`, `for (_, _) in l.char_indices().map(b) { f(a); }`},
		{"a copy that only changes", `for (k1, mut x) in l.into_iter().enumerate() { x.y = b; }`, `for mut x in l.into_iter() { x.y = b; }`},
		{"a counter somebody reads", `for (k1, v2) in l.into_iter().enumerate() { f(k1, v2); }`, `for (k1, v2) in l.into_iter().enumerate() { f(k1, v2); }`},
	} {
		got, _, left := translatedFrom("pub fn main_go() { " + tidy.from + " }")
		if want := "fn main() { " + tidy.to + " }"; strings.Join(strings.Fields(got), " ") != want || left != "" {
			t.Errorf("%s:\n%s%s\nand not\n%s", tidy.name, got, left, want)
		}
	}
}

func TestAFunctionEndsInItsResult(t *testing.T) {
	for from, to := range map[string]string{
		`return a;`:                    `a`,
		`f(a); return (a, b);`:         `f(a); (a, b)`,
		`f(a); return;`:                `f(a);`,
		`if a { return b; } return c;`: `if a { return b; } c`,
		`if a { return b; } else { return c; } unreachable!();`: `if a { b } else { c }`,
		`{ f(a); return b; }`: `{ f(a); b }`,
		`loop { return a; }`:  `loop { return a; }`,
		`return { f(a); b };`: `return { f(a); b };`,
	} {
		got, _, left := translatedFrom("pub fn g(a: T, b: T, c: T) -> T { " + from + " } pub fn main_go() { g(a, b, c); }")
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
		if _, overflows, left := translatedFrom("pub fn main_go() { " + statement + " }"); overflows != needed || left != "" {
			t.Errorf("%s: %v %s", statement, overflows, left)
		}
	}
}
