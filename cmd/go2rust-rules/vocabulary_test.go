package main

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"unicode"

	"go2rust/facts"
	"go2rust/order"
	"go2rust/rules"
)

const vocabularyFailure = `
This project translates Go's syntax. It is not a compiler. A name of the
runtime, or a pass over the Go, is here because a Go program prints a
wrong answer, crashes, hangs or doesn't build without it. Copying what
the Go compiler does to make a program faster is not a reason: make the
runtime faster instead (AGENTS.md, Operating Rules). If a program does
need the new name or pass, add that program beside it.
`

func translatorSources(t *testing.T) map[string]*ast.File {
	t.Helper()
	files := map[string]*ast.File{}
	for _, dir := range []string{".", "../../rules", "../../order", "../../facts"} {
		paths, err := filepath.Glob(filepath.Join(dir, "*.go"))
		if err != nil {
			t.Fatal(err)
		}
		for _, path := range paths {
			if strings.HasSuffix(path, "_test.go") {
				continue
			}
			file, err := parser.ParseFile(token.NewFileSet(), path, nil, 0)
			if err != nil {
				t.Fatal(err)
			}
			files[path] = file
		}
	}
	return files
}

var (
	preludeItems = regexp.MustCompile(`(?s)\npub mod prelude \{\n(.*?)\n\}\n`)
	preludeUse   = regexp.MustCompile(`pub use [\w:]+?::(?:\{([^}]+)\}|(\w+));`)
	runtimePath  = regexp.MustCompile(`gort::((?:\w+::)*\w+(?:::$|::%s|!)?)`)
	rustWord     = regexp.MustCompile(`\w+`)
)

func runtimeNames(t *testing.T) []string {
	t.Helper()
	runtime, err := os.ReadFile("../../rt/src/go.rs")
	if err != nil {
		t.Fatal(err)
	}
	prelude := preludeItems.FindSubmatch(runtime)
	if prelude == nil {
		t.Fatal("rt/src/go.rs has no prelude")
	}
	exported, names := map[string]bool{}, map[string]bool{}
	for _, use := range preludeUse.FindAllStringSubmatch(string(prelude[1]), -1) {
		for _, name := range rustWord.FindAllString(use[1]+use[2], -1) {
			exported[name] = true
			if unicode.IsLower(rune(name[0])) {
				names[name] = true
			}
		}
	}
	for _, file := range translatorSources(t) {
		ast.Inspect(file, func(n ast.Node) bool {
			if f, ok := n.(*ast.FuncDecl); ok && (f.Name.Name == "isRuntimeName" || f.Name.Name == "localIdent") {
				return false
			}
			literal, ok := n.(*ast.BasicLit)
			if !ok || literal.Kind != token.STRING {
				return true
			}
			text, err := strconv.Unquote(literal.Value)
			if err != nil {
				t.Fatal(err)
			}
			for _, path := range runtimePath.FindAllStringSubmatch(text, -1) {
				names[strings.TrimSuffix(path[1], "%s")] = true
			}
			for _, name := range rustWord.FindAllString(text, -1) {
				if exported[name] {
					names[name] = true
				}
			}
			return true
		})
	}
	return slices.Sorted(maps.Keys(names))
}

var runtimeNamesByGo = []struct{ names, source string }{
	{"C128", `var x = complex(1, 2)`},
	{"C64", `var x complex64`},
	{"Chan", `var x chan int`},
	{"RecvChan", `var x <-chan int`},
	{"SendChan", `var x chan<- int`},
	{"Iface", `type key struct{ name any }; func f(m map[key]int, k key) int { return m[k] }`},
	{"NonEmpty Receiver", `type stringer interface{ String() string }; func f(s stringer) string { return s.String() }`},
	{"go_interface describe_method_set", `var x interface{ String() string }`},
	{"GoString", `var x = "a"`},
	{"Ptr addr get set", `type node struct{ next *node; n int }; func f(p *node) *int { p.n = p.next.n; return &p.n }`},
	{"UPtr", `import "unsafe"; func f(p *int) unsafe.Pointer { return unsafe.Pointer(p) }`},
	{"Uintptr", `var x uintptr`},
	{"Slice::from", `var x = []int{1}`},
	{"Slice", `var x []int`},
	{"Slice::nil Variadic", `func f(n ...int) int { return len(n) }; var x = f()`},
	{"args", `import "fmt"; func f(n int) { fmt.Println(n) }`},
	{"variadic", `func f(n ...int) int { return len(n) }; var x = f(1)`},
	{"Slice::from_raw_ptr Slice::data", `import "unsafe"; func f(p *int, s []int) (*int, []int) { return unsafe.SliceData(s), unsafe.Slice(p, 2) }`},
	{"Map", `var x map[string]int`},
	{"Map::from", `var x = map[string]int{"a": 1}`},
	{"GoValue", `func f[T any](v T) T { return v }`},
	{"GoEq", `func f[T comparable](a, b T) bool { return a == b }`},
	{"GoOrdered", `func f[T ~int | ~string](a, b T) bool { return a < b }`},
	{"GoInteger", `func f[T ~int | ~uint8](a, b T) T { return a % b }`},
	{"GoNumber", `func f[T ~int | ~float64](a, b T) T { return a - b }`},
	{"GoNumeric", `func f[T ~int | ~complex128](a, b T) T { return a - b }`},
	{"GoUnder", `func f[T ~int](v T) int { return int(v) }`},
	{"GoBytes", `func f[T ~string | ~[]byte](v T) byte { return v[0] }`},
	{"GoArray GoArray::elem_ptr", `func f[T ~[2]int](v T, i int) T { v[i] = 1; return v }`},
	{"GoSeq GoSeq:: GoSeq::element GoSeq::save", `func f[T []int | *[2]int](v T, i int) int { v[i] = 1; return len(v) }`},
	{"go::reshape", `type point struct{ x int }; func f[T point](v T) struct{ x int } { return struct{ x int }(v) }`},
	{"GoType", `import "unsafe"; func f[T any](v T) uintptr { return unsafe.Sizeof(v) }`},
	{"GoNum", `func f[T ~int | ~float64](v T) T { return v + 1 }`},
	{"go_metadata", `type point struct{ x int }; var x any = point{}`},
	{"go_struct Field::new Type describe_struct Method", `var x struct{ a int }`},
	{"Method::new", `import "bytes"; var x struct{ *bytes.Buffer }`},
	{"Method::opaque", `type Base struct{ n int }; func (b Base) Many(a, b1, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t, u, v, w, x, y, z, a2, b2, c2, d2, e2, f2 int) {}; var x struct{ Base }`},
	{"Zero", `type point struct{ x, y int }; var x = point{y: 1}`},
	{"Parts::fields_of", `import "sync"; type lock sync.Mutex; var x any = &lock{}`},
	{"native::", `func now() int`},
	{"trampoline", "\n//go:cgo_import_dynamic libc_open open \"/usr/lib/libSystem.B.dylib\"\nfunc libc_open_trampoline()"},
	{"abi::typelinks type_links!", `var x any = []int{1}`},
	{"type_lists!", `func f[T any]() any { return []T{} }; var x = f[int]()`},
	{"prelude lines line_tables! run_main", `func main() {}`},
	{"SIZE_FROM_PARTS link_name abi::TypeLists", `type pair[T any] struct{ a, b T }; var x any = pair[int]{}`},
	{"Parts:: Parts::Elem", `type list []int; type pointer *int; type ch chan int; var x, y, z any = list(nil), pointer(nil), ch(nil)`},
	{"Parts::array", `type a [2]int; var x any = a{}`},
	{"Parts::slice", `type a []int; var x any = a{}`},
	{"Parts::map", `type a map[string]int; var x any = a{}`},
	{"Parts::func", `type a func(int) string; var x any = a(nil)`},
	{"Parts::None", `type a int; var x any = a(0)`},
	{"go_convert", `func f[T ~int | ~uint8](v T) int { return int(v) }`},
	{"go_float_to_int", `func f(v float64) int { return int(v) }`},
	{"go_div go_rem", `func f(a, b int) (int, int) { return a / b, a % b }`},
	{"go_neg", `func f[T int | float64](a T) T { return -a }`},
	{"go_shl go_shr", `func f(a, b int) (int, int) { return a << b, a >> b }`},
	{"go_index", `func f(a [2]int, i int) int { return a[i] }`},
	{"index_of", `func f(a []int, i uint64) int { return a[i] }`},
	{"go_max go_min", `func f(a, b float64) (float64, float64) { return max(a, b), min(a, b) }`},
	{"go_offset", `import "unsafe"; type pair[T any] struct{ a byte; b T }; func f[T any](p pair[T]) uintptr { return unsafe.Offsetof(p.b) }`},
	{"go_print Printable", `func f() { println("a", 1) }`},
	{"print::Dyn", `func f[T any](v T) { println(v) }`},
	{"go_panic", `func f() { panic("a") }`},
	{"panic::recover", `func f() { recover() }`},
	{"defer_scope panic::deferred_frame_of", `func g() { recover() }; func f() { defer g() }`},
	{"func!", `var x = func() {}`},
	{"Func::from", `func f() {}; var x = f`},
	{"Func", `var x func(int) string`},
	{"Func::get", `func f(each func(func(int) bool)) { for range each { } }`},
	{"method_value!", `type point struct{ x int }; func (p point) get() int { return p.x }; func f(p point) func() int { return p.get }`},
	{"method_expression!", `type point struct{ x int }; func (p point) get() int { return p.x }; var f = point.get`},
	{"interface_method_value! panic::nil_deref", `type getter interface{ get() int }; func f(g getter) func() int { return g.get }`},
	{"interface_method_expression!", `type getter interface{ get() int }; var x = getter.get`},
	{"literal_for! Frame::named", `type pair[T any] struct{ a T }; func (p pair[T]) get() T { return p.a }; func f[T any](p pair[T]) func() T { return p.get }`},
	{"Frame::of", `func g[T any](v T) T { return v }; func f[T any]() func(T) T { return g[T] }`},
	{"Frame::method", `type getter interface{ get() int }; func f[T getter](v T) func() int { return v.get }`},
	{"Frame::FIRST", `type getter interface{ get() int }; func f[T any]() any { type holds struct { getter; a T }; return holds.get }`},
	{"load_address", `import "unsafe"; func f(p *unsafe.Pointer) unsafe.Pointer { return *p }`},
	{"panic::deferred_frame", `type point struct{ x int }; func (p *point) stop() { recover() }`},
	{"panic::deferred_func", `func f(g func()) { defer g() }`},
	{"panic::deferred_method", `type closer interface{ close() }; func f(c closer) { defer c.close() }`},
	{"panic::deferred_recover", `func f() { defer recover() }`},
	{"RangeState::new RangeDefers::new", `func g() {}; func f(each func(func(int) bool)) { for range each { defer g() } }`},
	{"Global", `var x int; func f() int { return x }`},
	{"nil", `var x []int; func f() { x = nil }`},
	{"recovering_defer_scope", `func f() { defer func() { recover() }() }`},
	{"try_defer_returning", `func g() {}; func f() (n int) { defer g(); return 1 }`},
	{"defer_returning", `func g() {}; func f() (n int) { defer func() { n = 2 }(); return 1 }`},
	{"recovering_defer_returning", `func f() (n int) { defer func() { n = 2; recover() }(); return 1 }`},
	{"recovering_try_defer_returning", `func f() (n int) { defer func() { recover() }(); return 1 }`},
	{"go_spawn", `func g() {}; func f() { go g() }`},
	{"select", `func f(a, b chan int) int { select { case v := <-a: return v; case v := <-b: return v } }`},
	{"copy_string", `func f(b []byte) int { return copy(b, "a") }`},
	{"slice::copy", `func f(b, c []byte) int { return copy(b, c) }`},
	{"error", `func f(err error) string { return err.Error() }`},
}

func rustOf(t *testing.T, source string) string {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", "package p; "+source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	files := []*ast.File{file}
	info := &types.Info{
		Types:      map[ast.Expr]types.TypeAndValue{},
		Defs:       map[*ast.Ident]types.Object{},
		Uses:       map[*ast.Ident]types.Object{},
		Implicits:  map[ast.Node]types.Object{},
		Instances:  map[*ast.Ident]types.Instance{},
		Selections: map[*ast.SelectorExpr]*types.Selection{},
		Scopes:     map[ast.Node]*types.Scope{},
	}
	pkg, err := (&types.Config{Importer: importer.Default()}).Check("p", fset, files, info)
	if err != nil {
		t.Fatalf("%s: %v", source, err)
	}
	order.Package(info, pkg, files)
	e := rules.New(facts.Compute(info, files), pkg)
	rust, tables := e.File(file)
	tables += e.TypeLists()
	root := e.CrateRoot([]string{"p"}, nil, tables, info.InitOrder, nil, "", rules.UsedShapes(info, pkg), nil)
	return rust + tables + root + rules.ProgramEntry() + linesSection([]string{"p.rs"}, nil)
}

func TestEmitterVocabulary(t *testing.T) {
	allowed := map[string]bool{}
	for _, example := range runtimeNamesByGo {
		rust := rustOf(t, example.source)
		for _, name := range strings.Fields(example.names) {
			allowed[name] = true
			if !regexp.MustCompile(`\b` + strings.TrimSuffix(name, "::")).MatchString(rust) {
				t.Errorf("the Rust of %q does not say %s", example.source, name)
			}
		}
	}
	for _, name := range runtimeNames(t) {
		module, _, _ := strings.Cut(name, "::")
		if !allowed[name] && !allowed[module+"::"] {
			t.Errorf("the translator writes %s, which no Go in runtimeNamesByGo needs.\n%s", name, vocabularyFailure)
		}
	}
}

var passesByGo = map[string]string{
	"t.native":      `import "sync"; var m sync.Mutex`,
	"t.pullPushed":  "import _ \"unsafe\"; //go:linkname now time.now\nfunc now() (int64, int32, int64)",
	"writeEmbeds":   "import _ \"embed\"; //go:embed greeting.txt\nvar greeting string",
	"order.Package": `func add(n *int) int { *n++; return *n }; func f(n int) int { return n + add(&n) }`,
	"facts.Compute": `func f() int { n := 0; func() { n++ }(); return n }`,
}

func TestPassesBeforeTheRules(t *testing.T) {
	file, err := parser.ParseFile(token.NewFileSet(), "main.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	passes := map[string]bool{}
	for _, d := range file.Decls {
		f, ok := d.(*ast.FuncDecl)
		if !ok || f.Name.Name != "translate" {
			continue
		}
		rulesAt := token.NoPos
		ast.Inspect(f, func(n ast.Node) bool {
			if call, ok := n.(*ast.CallExpr); ok && types.ExprString(call.Fun) == "rules.New" {
				rulesAt = call.Pos()
			}
			return true
		})
		if !rulesAt.IsValid() {
			t.Fatal("translate does not call rules.New")
		}
		ast.Inspect(f, func(n ast.Node) bool {
			call, ok := n.(*ast.CallExpr)
			if !ok || call.Pos() >= rulesAt {
				return true
			}
			for _, argument := range call.Args {
				if text := types.ExprString(argument); text == "p" || text == "p.Syntax" {
					passes[types.ExprString(call.Fun)] = true
				}
			}
			return true
		})
	}
	for pass := range passes {
		if passesByGo[pass] == "" {
			t.Errorf("%s runs on a package before the rules, and no Go in passesByGo needs it.\n%s", pass, vocabularyFailure)
		}
	}
	for pass := range passesByGo {
		if !passes[pass] {
			t.Errorf("passesByGo lists %s, which translate no longer runs", pass)
		}
	}
}

func TestTheGoCompilerIsNotAsked(t *testing.T) {
	for path, file := range translatorSources(t) {
		ast.Inspect(file, func(n ast.Node) bool {
			if literal, ok := n.(*ast.BasicLit); ok && literal.Kind == token.STRING && regexp.MustCompile(`gcflags|["`+"`"+`=]-d=`).MatchString(literal.Value) {
				t.Errorf("%s asks the Go compiler how it compiles a program: %s\n%s", path, literal.Value, vocabularyFailure)
			}
			return true
		})
	}
}
