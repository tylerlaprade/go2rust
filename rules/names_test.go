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
	if want := "set!(self.width = v__.width)"; !strings.Contains(rust, want) {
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
		use := regexp.MustCompile(`^pub use (?:\w+::)+(?:\{([\w\s,]+)\}|(\w+)(?: as _)?)$`).FindStringSubmatch(statement)
		if use == nil {
			t.Fatalf("this test cannot read the prelude's %q", statement)
		}
		if strings.HasSuffix(statement, " as _") {
			continue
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

func TestNoTwoShortPathsShareACrate(t *testing.T) {
	taken := map[string]string{}
	var try func(path string, more int)
	try = func(path string, more int) {
		if path != "" {
			name := CrateName(path)
			if other, ok := taken[name]; ok {
				t.Errorf("%s and %s are both the crate %s", other, path, name)
			}
			taken[name] = path
		}
		if more > 0 {
			for _, next := range "aA1./-_" {
				try(path+string(next), more-1)
			}
		}
	}
	try("", 6)
}

func TestNoTwoPathsShareACrate(t *testing.T) {
	long := strings.Repeat("deep/", 30)
	paths := []string{
		"a/b", "a-b", "a_b", "a.b", "a~b", "a+b", "a/b_", "a/b-", "_a/b",
		"github.com/x", "github/com/x", "github-com/x", "github.com", "github/com", "sub.github.com/x", "sub/github.com/x",
		"github/com-x", "github-com/x-y", "a.b/c-d", "a.b/c--d", "a.b/c/d", "a.b/c/-d", "a.b/c-/d", "a.b/-c/d", "a.b/c/d-", "a.b/c_d", "a.b/c__d", "a-a.b/c", "a/b-c/d", "a/b/c-d",
		"github.com/Sirupsen/logrus", "github.com/sirupsen/logrus", "GitHub.com/sirupsen/logrus",
		"a.b/c", "a.b/c/v2", "a.b/c-v2", "a.b/c.v2", "a.b/c_v2", "a.b/cv2", "gopkg.in/yaml.v3", "gopkg.in/yaml/v3", "gopkg.in/yaml-v3", "gopkg-in/yaml.v3", "gopkg.in-yaml/v3",
		"a.b/1", "a.b/-1", "a.b/c1/2", "a.b/c/12", "a.b/c-1/2", "a.b/c/1-2", "a1.b/c", "a.1b/c",
		long + "one", long + "two", "example.com/" + long + "one", "example.com/" + long + "one/two",
	}
	for _, path := range paths[:len(paths):len(paths)] {
		if name := CrateName(path); strings.HasPrefix(name, "go__") {
			paths = append(paths, strings.TrimLeft(strings.TrimPrefix(name, "go_"), "_"), strings.ReplaceAll(strings.TrimPrefix(name, "go__"), "_", "/"))
		}
	}
	taken := map[string]string{}
	for _, path := range paths {
		name := CrateName(path)
		if other, ok := taken[name]; ok {
			t.Errorf("%s and %s are both the crate %s", other, path, name)
		}
		taken[name] = path
		if len(name) > longestCrateName || !token.IsIdentifier(name) {
			t.Errorf("the crate of %s is %s", path, name)
		}
	}
}

func TestPlainPathsKeepTheirWordsInTheirCrates(t *testing.T) {
	for path, want := range map[string]string{
		"fmt":                          "go_fmt",
		"internal/runtime/maps":        "go_internal_runtime_maps",
		"github.com/google/uuid":       "go_github_com__google_uuid",
		"sigs.k8s.io/yaml":             "go_sigs_k8s_io__yaml",
		"github.com/gin-gonic/gin":     "go_github_com__gin__gonic_gin",
		"github.com/redis/go-redis/v9": "go_github_com__redis_go__redis_v9",
		"k8s.io/client-go/rest":        "go_k8s_io__client__go_rest",
	} {
		if got := CrateName(path); got != want {
			t.Errorf("the crate of %s is %s, not %s", path, got, want)
		}
	}
	if got := CrateName("gopkg.in/yaml.v3"); !strings.HasPrefix(got, "go__gopkg_in_yaml_v3_") {
		t.Errorf("the crate is %s", got)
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
		{"package p\n" + function, []string{"let n:", "let n__: isize = 5", "n.store("}},
		{"package p\nconst n = 3\n" + function, []string{"let n__:", "let n_inner_: isize = 5", "n__.store("}},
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
		"char", "str", "u128", "i128", "core", "alloc", "Map", "Func", "Slice", "Empty",
	} {
		if got := ident(name); got != name {
			t.Errorf("ident(%q) = %q, and a Go name stays as it is", name, got)
		}
		if rust := emitTypes(t, "package p\ntype "+name+" struct{ n int }\n"); !strings.Contains(rust, "pub struct "+name+" {") {
			t.Errorf("the Go type %s is not the Rust struct %s:\n%s", name, name, rust)
		}
	}
}

func TestMembersKeepGoNames(t *testing.T) {
	names := slices.Concat(caseNames(t, "isRuntimeName"), caseNames(t, "isRustName"), caseNames(t, "isEmitterName"),
		[]string{"String", "Ok", "Err", "GoString", "error", "Map", "Slice", "Func", "Empty", "go_type", "go_hash", "go_div", "main_go", "_types", "clone", "eq", "zero", "load", "is_nil"})
	slices.Sort(names)
	for _, name := range slices.Compact(names) {
		if token.IsKeyword(name) {
			continue
		}
		rust := emitTypes(t, strings.ReplaceAll(`package p
type S[T any] struct { NAME int }
type N int
func (n N) NAME() {}
type P int
func (p *P) NAME() {}
type I interface { NAME() }
func f(s S[int], n N, p *P, i I) { n.NAME(); p.NAME(); i.NAME(); s.NAME++ }
`, "NAME", name))
		ofPointer, ofInterface := name, name
		if isMethodOfPtr(name) {
			ofPointer += "_"
		}
		if isMethodOfIface(name) {
			ofInterface += "_"
		}
		for _, want := range []string{"pub " + name + ": isize", "pub fn " + name + "(self)", "\nfn " + ofPointer + "(self)", "pub fn " + ofInterface + "(&self)", "n." + name + "(", "p." + ofPointer + "(", "i." + ofInterface + "(", "s." + name + " +=", "value " + name + "("} {
			if !strings.Contains(rust, want) {
				t.Errorf("missing %q for %s", want, name)
			}
		}
	}
}

func TestLocalsKeepTypeAndCrateNames(t *testing.T) {
	names := slices.Concat(caseNames(t, "isRustName"), caseNames(t, "isRuntimeName"), []string{"str", "String", "Map", "Slice", "Func", "Empty", "file_go", "_types"})
	for _, name := range names {
		switch name {
		case "Some", "None", "Variadic", "error", "copy_string", "nil", "defer_scope", "select":
			continue
		}
		rust := emitTypes(t, strings.ReplaceAll(`package p
func param(NAME int) int { return NAME }
func local() int { NAME := 1; return NAME }
`, "NAME", name))
		for _, want := range []string{"param(" + name + ": isize)", "let " + name + ": isize", "\n" + name + "\n"} {
			if !strings.Contains(rust, want) {
				t.Errorf("missing %q for %s", want, name)
			}
		}
	}
}

func TestLocalNameConflictsWithValues(t *testing.T) {
	for _, name := range []string{"Ok", "Err", "Some", "None", "Variadic", "error", "copy_string", "nil", "defer_scope", "go_print", "defers", "main_go"} {
		rust := emitTypes(t, "package p\nfunc f("+name+" int) int {return "+name+"}")
		if !strings.Contains(rust, "("+name+"_: isize") {
			t.Errorf("unprotected value %s in %s", name, rust)
		}
	}
	rust := emitTypes(t, `package p
type Point struct{}
type Alias = int
type Number int
type Reader interface{ Read() }
func f(Point, Alias, Number, Reader int) {
	type Pair struct{}
	type ID string
	{
		Pair, ID := 1, 2
		_, _ = Pair, ID
	}
}
`)
	for _, want := range []string{"(Point: isize", " Alias: isize", " Number__: isize", " Reader__: isize", "(Pair, ID__): (isize, isize)"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in %s", want, rust)
		}
	}
}

func TestMembersKeepKeywordAndUnderscoreEscapes(t *testing.T) {
	rust := emitTypes(t, `package p
type S[T any] struct { _types, _types_, self, match int }
func (s S[T]) loop() {}
func (s S[T]) self_() {}
`)
	for _, want := range []string{"pub _types: isize", "pub _types___: isize", "pub _types_: std::marker::PhantomData", "pub self_: isize", "pub r#match: isize", "pub fn r#loop(", "pub fn self___("} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in %s", want, rust)
		}
	}
}

func TestSliceDataCallsTheRuntime(t *testing.T) {
	rust := emitTypes(t, `package p
import "unsafe"
type Bytes []byte
func (b Bytes) data() *byte { return &b[1] }
func first(b Bytes) *byte { return unsafe.SliceData(b) }
func second(b Bytes) *byte { return b.data() }
func generic[T ~[]byte](b T) *byte { return unsafe.SliceData(b) }
`)
	for _, want := range []string{"Slice::data(&b.0)", "b.data()", "Slice::data(&GoUnder::under(b))"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in %s", want, rust)
		}
	}
}

func TestImportAliasesCannotCaptureOtherPackages(t *testing.T) {
	rust := emitTypes(t, `package p
import (
	errors "strings"
	real "errors"
)
func Describe() error { return real.New(errors.ToUpper("bad")) }
`)
	if strings.Contains(rust, "use go_strings as errors;") || !strings.Contains(rust, "errors::New(") || !strings.Contains(rust, "strings::ToUpper(") {
		t.Errorf("a file alias changes the meaning of a package path:\n%s", rust)
	}
}

func TestRuntimeTypesGoByName(t *testing.T) {
	for _, c := range []struct{ src, want, not string }{
		{"func f(a []int, m map[int]int, g func()) {}", "use gort::{prelude::*, Func, Map, Slice};", "gort::Map<"},
		{"func f(m map[int]int) {}", "use gort::{prelude::*, Map};", "gort::Map<"},
		{"func f(n int) {}", "use gort::prelude::*;", "gort::{"},
		{"func Map(m map[int]int) {}", "pub fn Map(m: Map<isize, isize>)", "gort::Map<"},
		{"type Map struct{ of map[int]Map }", "pub of: gort::Map<isize, Map>,", "Map};"},
		{"func f[Map any](m map[int]Map) {}", "(m: Map<isize, Map_>)", "gort::Map<"},
		{"func f() { type Slice struct{}; var s []Slice; _ = s }", "Slice<Slice_>", "gort::Slice<"},
	} {
		rust := emitTypes(t, "package p\n"+c.src+"\n")
		if !strings.Contains(rust, c.want) || strings.Contains(rust, c.not) {
			t.Errorf("%s: want %q and no %q in:\n%s", c.src, c.want, c.not, rust)
		}
	}
}
