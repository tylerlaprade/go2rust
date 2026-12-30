package plain

import (
	"go/constant"
	"go/token"
	"regexp"
	"strings"
	"testing"

	"go2rust/rules"
)

var valued = regexp.MustCompile("«(\".*?\"|[0-9]+)»")

var marks = strings.NewReplacer("«copy»", rules.CopyMark, "«text»", rules.TextMark, "«map»", rules.MapMark, "«divide»", rules.DivideMark)

func marked(rust string) string {
	return marks.Replace(valued.ReplaceAllStringFunc(rust, func(mark string) string {
		value := strings.Trim(mark, "«»")
		return rules.ValueMark(constant.MakeFromLiteral(value, map[bool]token.Token{true: token.STRING, false: token.INT}[value[0] == '"'], 0))
	}))
}

func swapped(t *testing.T, statement string) (string, string) {
	t.Helper()
	files := []File{{Module: "main_go", Main: true, Rust: marked("// Translated from Go by go2rust.\n\nuse go_fmt as fmt;\nuse gort::prelude::*;\n\npub fn main_go() { " + statement + " }\n")}}
	names := map[string]bool{"a": true, "b": true, "s": true, "l": true, "m": true, "n": true, "x": true, "k": true, "main": true, "T": true}
	if left := Swap(files, names); left != "" {
		return "", left
	}
	_, body, found := strings.Cut(files[0].Rust, "fn main() { ")
	if !found {
		t.Fatalf("no main in\n%s", files[0].Rust)
	}
	return strings.TrimSuffix(body, " }\n"), ""
}

func spaceless(rust string) string { return strings.ReplaceAll(rust, " ", "") }

func TestEachSwap(t *testing.T) {
	for _, swap := range []struct{ name, from, to string }{
		{"text", `x = GoString::lit("a");`, `x = "a".to_string();`},
		{"empty text", `x = GoString::new();`, `x = String::new();`},
		{"text type", `let mut s: GoString = a«copy»;`, `let mut s: String = a.clone();`},
		{"text joined to a variable", `x = a«copy» +«text» b«copy»;`, `x = a.clone() + &b;`},
		{"text joined to text", `x = a«copy» +«text» GoString::lit("b");`, `x = a.clone() + "b";`},
		{"text joined to itself", `x = x +«text» x«copy»;`, `x = x.clone() + &x;`},
		{"text equal", `x = a«copy» == GoString::lit("b");`, `x = a == "b";`},
		{"text ordered against text", `x = a«copy» < GoString::lit("b");`, `x = a.as_str() < "b";`},
		{"text ordered against a variable", `x = a«copy» < b«copy»;`, `x = a < b;`},
		{"length", `n = a«copy».len();`, `n = a.len() as isize;`},
		{"dividing by a fixed number", `n = go_div(a, 3isize«3»);`, `n = a / 3isize;`},
		{"dividing by zero", `n = go_div(a, 0isize«0»);`, `n = a.wrapping_div(0isize);`},
		{"dividing by minus one", `n = go_div(a, -1isize);`, `n = a.wrapping_div(-1isize);`},
		{"dividing by a variable", `n = go_div(a, b);`, `n = a.wrapping_div(b);`},
		{"dividing without a sign", `n = go_div(«divide»a, b);`, `n = a / b;`},
		{"remainder by a fixed number", `n = go_rem(a, 3isize«3»);`, `n = a % 3isize;`},
		{"remainder by a variable", `n = go_rem(a + 1isize«1», b);`, `n = (a + 1isize).wrapping_rem(b);`},
		{"shift left", `n = go_shl(a, 3usize);`, `n = a << 3usize;`},
		{"shift of a length", `n = go_shl(l.len(), 3usize);`, `n = (l.len() as isize) << 3usize;`},
		{"shift of an or", `n = go_shl(a | b, 3usize);`, `n = (a | b) << 3usize;`},
		{"shift of a negated number", `n = go_shr(-a, 3usize);`, `n = -a >> 3usize;`},
		{"sum divided by a fixed number", `n = go_div(a + b, 3isize«3»);`, `n = (a + b) / 3isize;`},
		{"shift right", `n = go_shr(a, 3usize) + b;`, `n = (a >> 3usize) + b;`},
		{"array element", `n = a[go_index(b, 3)];`, `n = a[b as usize];`},
		{"array element at a fixed place", `n = a[go_index(2isize«2», 3)];`, `n = a[2];`},
		{"list", `let mut l: gort::Slice<isize> = gort::Slice::from(vec![1isize]);`, `let mut l: Vec<isize> = vec![1isize];`},
		{"empty list", `let mut l: gort::Slice<isize> = gort::Slice::nil();`, `let mut l: Vec<isize> = Vec::new();`},
		{"list element", `n = get!(l[b + 1isize]);`, `n = l[(b + 1isize) as usize];`},
		{"list element of text", `s = get!(l[b])«copy»;`, `s = l[b as usize].clone();`},
		{"map", `let mut m: gort::Map<GoString, isize> = gort::Map::from(vec![(GoString::lit("a"), 1isize)]);`, `let mut m: HashMap<String, isize> = HashMap::from([("a".to_string(), 1isize)]);`},
		{"empty map", `let mut m: gort::Map<bool, isize> = gort::Map::<bool, isize>::new();`, `let mut m: HashMap<bool, isize> = HashMap::<bool, isize>::new();`},
		{"map read", `n = get!(m[k«copy»])«map»;`, `n = m.get(&k).copied().unwrap_or_default();`},
		{"map read of text", `s = get!(m[GoString::lit("k")])«map»«copy»;`, `s = m.get("k").cloned().unwrap_or_default();`},
		{"map read with whether it was there", `let (x, b) = m.get_ok(&k«copy»);`, `let (x, b) = m.get(&k).map_or_else(Default::default, |v| (v.clone(), true));`},
		{"zero", `x = <T as Zero>::zero();`, `x = Default::default();`},
		{"zero number", `x = <isize as Zero>::zero();`, `x = 0;`},
		{"zero of any type", `x = Zero::zero();`, `x = Default::default();`},
		{"array of zeros", `x = { let mut a1 = [0isize; 3]; a1 };`, `x = [0isize; 3];`},
		{"array of empty text", `x = [GoString::new(); 3];`, `x = std::array::from_fn::<_, 3, _>(|_| String::new());`},
		{"missing return", `unreachable!("go2rust: missing return")`, `unreachable!()`},
		{"range over a list", `for (mut n, mut x) in l.range() {}`, `for (mut n, mut x) in (0isize..).zip(l.iter().cloned()) {}`},
		{"range over a list's elements", `for (_, mut x) in l.range() {}`, `for mut x in l.iter().cloned() {}`},
		{"range over a list's places", `for (mut n, _) in l.range() {}`, `for mut n in 0..l.len() as isize {}`},
		{"range over a map", `for (mut k, mut x) in m.range()«map» {}`, `for (mut k, mut x) in m.clone() {}`},
		{"range over text", `for (mut n, mut x) in s«copy».runes() {}`, `for (mut n, mut x) in s.char_indices().map(|(i, c)| (i as isize, c as i32)) {}`},
		{"range over text's letters", `for (_, mut x) in s«copy».runes() {}`, `for mut x in s.chars().map(|c| c as i32) {}`},
		{"range over text's places", `for (mut n, _) in s«copy».runes() {}`, `for mut n in s.char_indices().map(|(i, _)| i as isize) {}`},
		{"Println", `fmt::Println(args![GoString::lit("{a}")«"{a}"», 3isize«3», s«copy», n]);`, `println!("{{a}} 3 {} {}", s, n);`},
		{"Println of nothing", `fmt::Println(Variadic(gort::Slice::nil()));`, `println!();`},
		{"Printf", `fmt::Printf(GoString::lit("%s %d%%\n")«"%s %d%%\n"», args![s«copy», n]);`, `println!("{} {}%", s, n);`},
		{"Printf of a line", `fmt::Printf(GoString::lit("%-5s|%5s|%05d|%+d|%3d\n")«"%-5s|%5s|%05d|%+d|%3d\n"», args![s«copy», s«copy», n, n, n]);`, `println!("{:<5}|{:>5}|{:05}|{:+}|{:3}", s, s, n, n, n);`},
		{"Sprintf", `s = fmt::Sprintf(GoString::lit("%v")«"%v"», args![n]);`, `s = format!("{}", n);`},
		{"Printf of a named pattern", `fmt::Printf(s«"ok %d\n"», args![n]);`, `println!("ok {}", n);`},
		{"Sprintf of braces and a backslash before an n", `s = fmt::Sprintf(GoString::lit("{}\\n")«"{}\\n"», args![]);`, `s = format!("{{}}\\n");`},
		{"Printf of nothing", `fmt::Printf(GoString::new()«""», args![]); n = 1;`, `n = 1;`},
		{"Sprintf of nothing", `s = fmt::Sprintf(GoString::new()«""», args![]);`, `s = String::new();`},
		{"Println of a named constant", `fmt::Println(args![s«"a"», n«3»]);`, `println!("{} {}", s, n);`},
		{"named text kept", `x = s«"a"»;`, `x = s.to_string();`},
		{"named text before other text", `x = s«"a"» +«text» a«copy»;`, `x = s.to_string() + &a;`},
		{"named text after other text", `x = a«copy» +«text» s«"a"»;`, `x = a.clone() + s;`},
		{"named text compared", `x = a«copy» == s«"a"»;`, `x = a == s;`},
		{"named text ordered", `x = a«copy» < s«"a"»;`, `x = a.as_str() < s;`},
		{"named text as a key", `n = get!(m[s«"a"»])«map»;`, `n = m.get(s).copied().unwrap_or_default();`},
		{"dividing by a named number", `n = go_div(a, k«3»);`, `n = a / k;`},
		{"dividing by a named zero", `n = go_div(a, k«0»);`, `n = a.wrapping_div(k);`},
		{"array element at a named place", `n = a[go_index(k«2», 3)];`, `n = a[k as usize];`},
		{"Sqrt", `x = math::Sqrt(x + 1.0f64);`, `x = (x + 1.0f64).sqrt();`},
		{"Abs", `x = math::Abs(x);`, `x = x.abs();`},
		{"Floor", `x = math::Floor(x);`, `x = x.floor();`},
		{"Ceil", `x = math::Ceil(x);`, `x = x.ceil();`},
		{"Trunc", `x = math::Trunc(x);`, `x = x.trunc();`},
		{"Pi", `x = math::Pi;`, `x = std::f64::consts::PI;`},
		{"E", `x = math::E;`, `x = std::f64::consts::E;`},
		{"MaxInt", `n = math::MaxInt;`, `n = isize::MAX;`},
		{"MinInt8", `n = math::MinInt8;`, `n = i8::MIN as isize;`},
		{"MaxUint16", `n = math::MaxUint16;`, `n = u16::MAX as isize;`},
		{"Itoa", `s = strconv::Itoa(n);`, `s = n.to_string();`},
		{"Contains", `x = strings::Contains(a«copy», b«copy»);`, `x = a.contains(&b);`},
		{"HasPrefix", `x = strings::HasPrefix(a«copy», GoString::lit("b"));`, `x = a.starts_with("b");`},
		{"HasSuffix", `x = strings::HasSuffix(a«copy», b«copy»);`, `x = a.ends_with(&b);`},
		{"TrimSpace", `s = strings::TrimSpace(a«copy»);`, `s = a.trim().to_string();`},
	} {
		if got, left := swapped(t, swap.from); spaceless(got) != spaceless(swap.to) {
			t.Errorf("%s:\n%s\nbecomes\n%s%s\nand not\n%s", swap.name, swap.from, got, left, swap.to)
		}
	}
}

func TestWhatIsLeftOfTheLibraryIsFound(t *testing.T) {
	for _, statement := range []string{
		`x = gort::now();`, `go_shy(a);`, `let mut x: Ptr<T> = a;`, `x = get2!(l[1]);`, `x = os::Args();`, `x = Box::new(a);`,
	} {
		if got, left := swapped(t, statement); left == "" {
			t.Errorf("%s passes as\n%s", statement, got)
		}
	}
}
