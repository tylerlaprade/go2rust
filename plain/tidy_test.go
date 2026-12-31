package plain

import (
	"slices"
	"strings"
	"testing"
)

func translatedFrom(items string) (rust, lints string, overflows bool, left string) {
	files := []File{{Main: true, start: fileStart, Rust: items + "\n"}}
	overflows = finish(files)
	rust = strings.TrimSpace(strings.TrimPrefix(files[0].Rust, "// Translated from Go by go2rust."))
	if rest, found := strings.CutPrefix(rust, "#![allow("); found {
		lints, rust, _ = strings.Cut(rest, `)]`)
	}
	return strings.TrimSpace(rust), lints, overflows, left
}

func TestMacroDoesNotUseConstant(t *testing.T) {
	_, lints, _, _ := translatedFrom(`const format: &str = "%d"; fn main() { println!("{}", format!("{:03}", 1)); }`)
	if !strings.Contains(lints, "dead_code") {
		t.Fatal(lints)
	}
}

func TestASmallProgramIsTidy(t *testing.T) {
	for _, tidy := range []struct{ name, from, to, lints string }{
		{"a variable that never changes", `let mut a: isize = 1isize; f(a);`, `let a: isize = 1isize; f(a);`, ""},
		{"a variable that changes", `let mut a: isize = 1isize; a = 2isize; f(a);`, `let mut a: isize = 1isize; a = 2isize; f(a);`, "unused_assignments"},
		{"a field that changes", `let mut p: P = b; p.x = 2isize; f(p.x);`, `let mut p: P = b; p.x = 2isize; f(p.x);`, "unused_assignments"},
		{"one name for two variables", `let mut a: isize = 1isize; { let mut a: isize = 2isize; a += 1isize; f(a); } f(a);`, `let a: isize = 1isize; { let mut a: isize = 2isize; a += 1isize; f(a); } f(a);`, "arithmetic_overflow, unused_assignments"},
		{"a pair where one changes", `let (mut a, mut b): (isize, isize) = g(); a += 1isize; f(a + b);`, `let (mut a, b): (isize, isize) = g(); a += 1isize; f(a + b);`, "unused_assignments"},
		{"spare parentheses", `let mut a: isize = (b); if (a == 1isize) { f((a)); }`, `let a: isize = b; if a == 1 { f(a); }`, ""},
		{"parentheses that group", `let mut a: bool = (b == c) == d; f(a);`, `let a: bool = (b == c) == d; f(a);`, ""},
		{"a counter nobody reads", `for (k1, v2) in l.into_iter().enumerate() { f(v2); }`, `for v2 in l.into_iter() { f(v2); }`, ""},
		{"a loop that only counts", `for (k1, v2) in l.into_iter().enumerate() { f(a); }`, `for _ in l.into_iter() { f(a); }`, ""},
		{"text read for its length", `for (k1, v2) in l.char_indices().map(b) { f(a); }`, `for (_, _) in l.char_indices().map(b) { f(a); }`, ""},
		{"a copy that only changes", `for (k1, mut x) in l.into_iter().enumerate() { x.y = b; }`, `for mut x in l.into_iter() { x.y = b; }`, "unused_assignments, unused_variables"},
		{"a counter somebody reads", `for (k1, v2) in l.into_iter().enumerate() { f(k1, v2); }`, `for (k1, v2) in l.into_iter().enumerate() { f(k1, v2); }`, ""},
	} {
		got, lints, _, left := translatedFrom("fn main() { " + tidy.from + " }")
		if want := "fn main() { " + tidy.to + " }"; strings.Join(strings.Fields(got), " ") != want || lints != tidy.lints || left != "" {
			t.Errorf("%s:\n%s\nallowing %q%s\nand not\n%s\nallowing %q", tidy.name, got, lints, left, want, tidy.lints)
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
		got, _, _, _ := translatedFrom("fn main() { f(" + from + "); }")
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
		got, _, _, left := translatedFrom("pub fn g(a: T, b: T, c: T) -> T { " + from + " } fn main() { g(a, b, c); }")
		if want := "pub fn g(a: T, b: T, c: T) -> T { " + to + " } fn main() { g(a, b, c); }"; strings.Join(strings.Fields(got), " ") != want || left != "" {
			t.Errorf("%s becomes\n%s%s\nand not\n%s", from, got, left, want)
		}
	}
}

func TestEachLintIsNamedWhereItCanFire(t *testing.T) {
	quiet := map[string]string{
		"arithmetic_overflow":                `f(a + b * 2isize, 1isize + 2isize * a);`,
		"clippy::absurd_extreme_comparisons": `f(a + 0u8 >= b);`,
		"clippy::assign_op_pattern":          `a = a + b == c;`,
		"clippy::manual_range_contains":      `f(a > b, c && d < b);`,
		"clippy::eq_op":                      `f(a + b == b, a - b * a, a == a + b, 10i8 - 1);`,
		"clippy::identity_op":                `f(a * 0isize + b, a / 1isize.pow(b));`,
	}
	for lint, statements := range quiet {
		list, _ := parse("fn main() { " + statements + " }")
		list, variables := settled(list)
		if p := (&program{files: [][]*node{list}, variables: variables}); slices.Contains(p.named(), lint) {
			t.Errorf("%s is named for\n%s", lint, statements)
		}
	}
	fires := map[string]string{
		"arithmetic_overflow":                 `let a: i8 = 120; f(a * 2);`,
		"clippy::absurd_extreme_comparisons":  `f(a <= 0u8);`,
		"clippy::almost_swapped":              `a = b; b = a;`,
		"clippy::approx_constant":             `f(3.14f64);`,
		"clippy::assign_op_pattern":           `a = a / 2isize;`,
		"clippy::bad_bit_mask":                `f((a | 1isize) == 2isize);`,
		"clippy::ineffective_bit_mask":        `f((a | 1isize) > 3isize);`,
		"clippy::manual_checked_ops":          `if b != 0usize { f(a / b); }`,
		"clippy::manual_is_multiple_of":       `f((a % b) == 0usize);`,
		"clippy::modulo_one":                  `f(a % 1isize);`,
		"clippy::bool_comparison":             `f(a == true);`,
		"clippy::collapsible_if":              `if a { if b { f(c); } }`,
		"clippy::comparison_to_empty":         `f(a == "");`,
		"clippy::eq_op":                       `f((10i8 - 10) / c);`,
		"clippy::erasing_op":                  `f(a & 0isize);`,
		"clippy::field_reassign_with_default": `let mut a: T = Default::default(); a.x = 1isize; f(a);`,
		"clippy::format_in_format_args":       `println!("{}", format!("{:3}", a));`,
		"clippy::identity_op":                 `f(a | 0isize);`,
		"clippy::if_same_then_else":           `if a { f(c); } else if b { f(c); }`,
		"clippy::implicit_saturating_sub":     `if a > b { a -= b; }`,
		"clippy::len_zero":                    `f(l.len() == 0isize);`,
		"clippy::manual_div_ceil":             `f((a + 7usize) / 8usize);`,
		"clippy::manual_range_contains":       `f((a > 1isize) && (a < b));`,
		"clippy::manual_swap":                 `let mut t: T = a; a = b; b = t;`,
		"clippy::needless_bool":               `if a { f(b); } else { true }`,
		"clippy::needless_else":               `if a { f(b); } else { }`,
		"clippy::needless_ifs":                `if a { }`,
		"clippy::neg_multiply":                `f(a * -1);`,
		"clippy::never_loop":                  `loop { f(a); break; }`,
		"clippy::same_item_push":              `for _ in 0..3 { a.push(7); }`,
		"clippy::unnecessary_to_owned":        `for x in l.iter().cloned() { f(x); }`,
		"clippy::useless_format":              `f(format!("{}", a));`,
		"clippy::useless_vec":                 `f(vec![a]);`,
		"clippy::vec_init_then_push":          `let mut l: T = Vec::new(); l.push(a);`,
		"unconditional_panic":                 `f(a / b);`,
		"unreachable_code":                    `return; f(a);`,
		"unused_assignments":                  `let mut a: isize = 1isize; a = 2isize; f(a);`,
		"unused_comparisons":                  `f(a > 255u8);`,
		"unused_variables":                    `let mut a: isize = 1isize;`,
	}
	whole := map[string]string{
		"clippy::needless_return":        `pub fn g() -> T { return { f(a); b }; }`,
		"clippy::should_implement_trait": `impl P { pub fn add(self) -> T { b } }`,
		"clippy::too_many_arguments":     `pub fn g(a: T, b: T, c: T, d: T, l: T, n: T, p: T, s: T) { }`,
		"clippy::upper_case_acronyms":    `struct HTTP { port: usize }`,
		"clippy::wrong_self_convention":  `impl P { pub fn to_x(self) -> T { b } }`,
		"dead_code":                      `pub fn g() { }`,
		"non_camel_case_types":           `pub struct p { }`,
		"non_snake_case":                 `pub fn G() { }`,
		"non_upper_case_globals":         `pub const g: T = b;`,
		"unused_imports":                 `use super::*;`,
	}
	for _, lint := range lints {
		statements, inMain := fires[lint.name]
		items, given := whole[lint.name]
		if inMain == given {
			t.Errorf("%s has no example that sets it off", lint.name)
			continue
		}
		list, _ := parse(items + " fn main() { " + statements + " }")
		list, variables := settled(list)
		if p := (&program{files: [][]*node{list}, variables: variables}); !slices.Contains(p.named(), lint.name) {
			t.Errorf("%s isn't named for\n%s%s", lint.name, statements, items)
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
		if _, _, overflows, left := translatedFrom("fn main() { " + statement + " }"); overflows != needed || left != "" {
			t.Errorf("%s: %v %s", statement, overflows, left)
		}
	}
}

func TestWarningsForNestedCollections(t *testing.T) {
	_, lints, _, _ := translatedFrom(`fn sum(items: &[Vec<Vec<usize>>], costs: &HashMap<String, usize>) -> usize {
        let mut total: usize = 0;
        let mut found = false;
        for item in items {
            if !item.is_empty() {
                total += costs.len();
                found = true;
            }
        }
        if found { total } else { costs.len() }
    }
    fn main() { sum(&[], &HashMap::new()); }`)
	if lints != "" {
		t.Fatalf("unexpected lint names: %s", lints)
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
