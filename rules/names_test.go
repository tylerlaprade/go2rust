package rules

import (
	"go/ast"
	"go/parser"
	"go/token"
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func TestTrailingUnderscoresKeepNamesApart(t *testing.T) {
	for _, name := range []struct{ goName, rust, hiding string }{
		{"x", "x", "x__"},
		{"_x", "_x", "_x__"},
		{"x_", "x___", "x____"},
		{"x__", "x_____", "x______"},
		{"v", "v", "v__"},
		{"v_", "v___", "v____"},
		{"this_", "this___", "this____"},
		{"__", "_____", "______"},
		{"defers", "defers_", "defers__"},
		{"defers_", "defers___", "defers____"},
		{"self", "self_", "self__"},
		{"self_", "self___", "self____"},
		{"match", "r#match", "match__"},
		{"match_", "match___", "match____"},
		{"go_div", "go_div_", "go_div__"},
		{"go_div_", "go_div___", "go_div____"},
		{"main_go", "main_go_", "main_go__"},
		{"error", "error_", "error__"},
		{"usize", "usize_", "usize__"},
	} {
		if got := ident(name.goName); got != name.rust {
			t.Errorf("ident(%q) = %q, want %q", name.goName, got, name.rust)
		}
		if got := hidingName(name.goName); got != name.hiding {
			t.Errorf("hidingName(%q) = %q, want %q", name.goName, got, name.hiding)
		}
	}
	if got := ident("_"); got != "_" {
		t.Errorf("ident(%q) = %q, want %q", "_", got, "_")
	}
}

func TestHidingLocalIsNotTheClosureParameter(t *testing.T) {
	rust := emitTypes(t, `package p
const v = 3
type box struct{ width int }
func (b *box) copy(v box) { b.width = v.width }
`)
	if want := "with_mut(|v_| v_.width = v__.width)"; !strings.Contains(rust, want) {
		t.Fatalf("missing %q in:\n%s", want, rust)
	}
}

func TestRuntimeNamesAreThePreludes(t *testing.T) {
	exports := preludeExports(t)
	for _, name := range exports {
		if !isReservedName(name) {
			t.Errorf("rt/src/go.rs's prelude exports %s, which a Go name can take: add it to isRuntimeName", name)
		}
	}
	for _, name := range caseNames(t, "isRuntimeName") {
		if !slices.Contains(exports, name) {
			t.Errorf("isRuntimeName has %s, which rt/src/go.rs's prelude does not export: take it out", name)
		}
	}
}

func preludeExports(t *testing.T) []string {
	t.Helper()
	files, err := filepath.Glob("../rt/src/*.rs")
	if err != nil {
		t.Fatal(err)
	}
	macros := map[string]bool{}
	for _, file := range files {
		text, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		for _, macro := range regexp.MustCompile(`#\[macro_export\]\s+macro_rules! (\w+)`).FindAllStringSubmatch(string(text), -1) {
			macros[macro[1]] = true
		}
	}
	text, err := os.ReadFile("../rt/src/go.rs")
	if err != nil {
		t.Fatal(err)
	}
	_, prelude, found := strings.Cut(string(text), "\npub mod prelude {\n")
	prelude, _, closed := strings.Cut(prelude, "\n}\n")
	if !found || !closed {
		t.Fatal("rt/src/go.rs has no prelude")
	}
	prelude = regexp.MustCompile(`(?m)^\s*//.*$`).ReplaceAllString(prelude, "")
	names := map[string]bool{}
	for _, statement := range strings.Split(prelude, ";") {
		statement = strings.TrimSpace(statement)
		if statement == "" {
			continue
		}
		use := regexp.MustCompile(`^pub use (?:\w+::)+(?:\{([\w\s,]+)\}|(\w+))$`).FindStringSubmatch(statement)
		if use == nil {
			t.Fatalf("this test cannot read the prelude's %q", statement)
		}
		for _, name := range strings.Split(use[1]+use[2], ",") {
			if name = strings.TrimSpace(name); name != "" && !macros[name] {
				names[name] = true
			}
		}
	}
	return slices.Sorted(maps.Keys(names))
}

func caseNames(t *testing.T, function string) []string {
	t.Helper()
	file, err := parser.ParseFile(token.NewFileSet(), "emitter.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, d := range file.Decls {
		if f, ok := d.(*ast.FuncDecl); ok && f.Name.Name == function {
			ast.Inspect(f, func(n ast.Node) bool {
				if literal, ok := n.(*ast.BasicLit); ok && literal.Kind == token.STRING {
					name, err := strconv.Unquote(literal.Value)
					if err != nil {
						t.Fatal(err)
					}
					names = append(names, name)
				}
				return true
			})
		}
	}
	if len(names) == 0 {
		t.Fatalf("emitter.go has no names in %s", function)
	}
	return names
}

func TestCrateNamesAreReserved(t *testing.T) {
	for _, path := range []string{"fmt", "internal/runtime/maps", "example.com/a-b/c.v2"} {
		if crate := CrateName(path); !strings.HasPrefix(crate, "go_") || !isReservedName(crate) {
			t.Errorf("the crate of %s is %s, which a Go name can take", path, crate)
		}
	}
}

func TestCratesOfPathsEndingInUnderscoresAreNotGoNames(t *testing.T) {
	if crate := CrateName("example.com/kit_"); crate == ident("go_example_com_kit") {
		t.Errorf("the crate of example.com/kit_ is %s, which is also the Go name go_example_com_kit", crate)
	}
}

func TestInitializersAreNotGoNames(t *testing.T) {
	rust := emitTypes(t, `package p
var v_, v___, init_v_, match = 1, 2, 3, 4
func init_match() {}
func init() {}
func init() {}
`)
	for _, item := range []string{
		"fn init_v____()", "fn init_v________()", "fn init_init_v____()", "fn init_match_()",
		"fn init_match()", "fn init_1_()", "fn init_2_()",
	} {
		if strings.Count(rust, item) != 1 {
			t.Errorf("not one %q in:\n%s", item, rust)
		}
	}
}

func TestLocalHidingAResultHasItsOwnName(t *testing.T) {
	const function = `
func f() (n int) {
	defer func() { n++ }()
	{
		n := 5
		return n
	}
}
`
	for _, program := range []struct {
		source string
		want   []string
	}{
		{"package p\n" + function, []string{"let n:", "let mut n__: isize = 5isize", "n.store("}},
		{"package p\nconst n = 3\n" + function, []string{"let n__:", "let mut n_inner_: isize = 5isize", "n__.store("}},
	} {
		rust := emitTypes(t, program.source)
		for _, want := range program.want {
			if !strings.Contains(rust, want) {
				t.Errorf("missing %q in:\n%s", want, rust)
			}
		}
	}
}

func TestNamesGeneratedCodeWritesInFullStayAsTheyAre(t *testing.T) {
	for _, name := range []string{
		"Option", "Result", "Ok", "Err", "Box", "Vec", "String", "ToString", "ToOwned", "Clone", "Copy", "Sized",
		"Unpin", "Drop", "FnMut", "FnOnce", "AsRef", "AsMut", "Into", "From", "Default", "Iterator", "Extend",
		"IntoIterator", "DoubleEndedIterator", "ExactSizeIterator", "Eq", "PartialEq", "Ord", "PartialOrd",
		"TryFrom", "TryInto", "FromIterator", "Hash", "Debug", "Arc", "drop", "clone", "copy", "recover",
		"char", "str", "u128", "i128", "core", "alloc",
	} {
		if got := ident(name); got != name {
			t.Errorf("ident(%q) = %q, and a Go name stays as it is", name, got)
		}
		if rust := emitTypes(t, "package p\ntype "+name+" struct{ n int }\n"); !strings.Contains(rust, "pub struct "+name+" {") {
			t.Errorf("the Go type %s is not the Rust struct %s:\n%s", name, name, rust)
		}
	}
}
