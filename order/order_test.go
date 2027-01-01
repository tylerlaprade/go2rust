package order

import (
	"bytes"
	"go/ast"
	"go/importer"
	"go/parser"
	"go/printer"
	"go/token"
	"go/types"
	"strings"
	"testing"
)

func ordered(t *testing.T, src string, settled ...string) *ast.File {
	t.Helper()
	fset := token.NewFileSet()
	f, err := parser.ParseFile(fset, "p.go", "package p\n\nimport \"fmt\"\n\nvar _ = fmt.Sprint\n"+src, 0)
	if err != nil {
		t.Fatal(err)
	}
	info := &types.Info{
		Types:      map[ast.Expr]types.TypeAndValue{},
		Defs:       map[*ast.Ident]types.Object{},
		Uses:       map[*ast.Ident]types.Object{},
		Selections: map[*ast.SelectorExpr]*types.Selection{},
		Implicits:  map[ast.Node]types.Object{},
		Scopes:     map[ast.Node]*types.Scope{},
		Instances:  map[*ast.Ident]types.Instance{},
	}
	pkg, err := (&types.Config{Importer: importer.Default()}).Check("p", fset, []*ast.File{f}, info)
	if err != nil {
		t.Fatal(err)
	}
	fixed := map[types.Object]bool{}
	for _, name := range settled {
		fixed[pkg.Scope().Lookup(name)] = true
	}
	Package(info, pkg, []*ast.File{f}, fixed)
	return f
}

func printed(t *testing.T, n ast.Node) string {
	t.Helper()
	var b bytes.Buffer
	if err := printer.Fprint(&b, token.NewFileSet(), n); err != nil {
		t.Fatal(err)
	}
	return b.String()
}

func program(t *testing.T, src string) string {
	t.Helper()
	return printed(t, ordered(t, src))
}

func rewritten(t *testing.T, src string) string {
	t.Helper()
	for _, d := range ordered(t, src).Decls {
		if fd, ok := d.(*ast.FuncDecl); ok && fd.Name.Name == "main" {
			return printed(t, fd.Body)
		}
	}
	t.Fatal("no main")
	return ""
}

func TestCallStaysAfterASettledVariable(t *testing.T) {
	const src = "var out = 1\nfunc next() int { return 2 }\nfunc main() { fmt.Println(out, next()) }"
	if text := printed(t, ordered(t, src, "out")); !strings.Contains(text, "fmt.Println(out, next())") {
		t.Errorf("the call moved:\n%s", text)
	}
	if text := printed(t, ordered(t, src)); !strings.Contains(text, "fmt.Println(out, next1)") {
		t.Errorf("the call stayed:\n%s", text)
	}
}

func TestOrder(t *testing.T) {
	const decls = `
var g = []int{1}
var flag bool
var q *int
func set() int { g = nil; flag = true; return 0 }
func pair() (int, int) { return 1, 2 }
`
	cases := []struct {
		name, body string
		want       []string // lines of main's body, trimmed
	}{
		{
			"a call after a package variable moves before the statement",
			`fmt.Println(g[0], set())`,
			[]string{"set1 := set()", "fmt.Println(g[0], set1)"},
		},
		{
			"a plain local read before a call stays",
			`x := 1; fmt.Println(x, set())`,
			[]string{"x := 1", "fmt.Println(x, set())"},
		},
		{
			"an early operation before the call moves with it, in order",
			`fmt.Println(g[0], len(g), set())`,
			[]string{"len1 := len(g)", "set1 := set()", "fmt.Println(g[0], len1, set1)"},
		},
		{
			"a bool converted to an interface is early",
			`fmt.Println(g[0], !flag, set())`,
			[]string{"value1 := !flag", "set1 := set()", "fmt.Println(g[0], value1, set1)"},
		},
		{
			"early operations after the last call stay",
			`fmt.Println(g[0], set(), len(g))`,
			[]string{"set1 := set()", "fmt.Println(g[0], set1, len(g))"},
		},
		{
			"an index an earlier target stores to is read before the stores",
			`a := [2]int{1}; a[0], a[a[0]] = 0, 5`,
			[]string{"a := [2]int{1}", "value1 := a[0]", "a[0], a[value1] = 0, 5"},
		},
		{
			"a field an earlier target stores to is read before the stores",
			`var s struct{ i, n int }; a := [2]int{}; s.i, a[s.i] = 0, 5`,
			[]string{"var s struct{ i, n int }", "a := [2]int{}", "i1 := s.i", "s.i, a[i1] = 0, 5"},
		},
		{
			"an index no earlier target stores to stays",
			`var s struct{ i, n int }; a := [2]int{}; s.n, a[s.i], a[1], s.i = 0, 5, a[0], 2`,
			[]string{"var s struct{ i, n int }", "a := [2]int{}", "s.n, a[s.i], a[1], s.i = 0, 5, a[0], 2"},
		},
		{
			"the statement's own call stays",
			`x := set(); _ = x`,
			[]string{"x := set()", "_ = x"},
		},
		{
			"an index place's operands are read after the value, as Rust reads them",
			`g[0] = set()`,
			[]string{"g[0] = set()"},
		},
		{
			"an if's condition moves into a block with its init",
			`if x := 1; g[0]+set() == x {
}`,
			[]string{"{", "x := 1", "set1 := set()", "if g[0]+set1 == x {", "}", "}"},
		},
		{
			"a labeled switch keeps its label on the switch",
			`L:
	switch g[0] + set() {
	default:
		break L
	}`,
			[]string{"{", "set1 := set()", "L:", "switch g[0] + set1 {", "default:", "break L", "}", "}"},
		},
		{
			"two labels on one statement are two statements",
			`x := 0
A:
B:
	x = g[0] + set()
	if x > 1 {
		goto A
	}
	if x > 0 {
		goto B
	}`,
			[]string{"x := 0", "A:", ";", "B:", "{", "set1 := set()", "x = g[0] + set1", "}",
				"if x > 1 {", "goto A", "}", "if x > 0 {", "goto B", "}"},
		},
		{
			"a name in use is not reused",
			`set1 := 0; fmt.Println(g[0], set(), set1)`,
			[]string{"set1 := 0", "set2 := set()", "fmt.Println(g[0], set2, set1)"},
		},
		{
			"a call with two results stays",
			`fmt.Println(pair())`,
			[]string{"fmt.Println(pair())"},
		},
		{
			"a function literal's statements are rewritten as its own",
			`f := func() int { return g[0] + set() }; _ = f`,
			[]string{"f := func() int {", "set1 := set()", "return g[0] + set1", "}", "_ = f"},
		},
		{
			"a len after an index stays, though the index can panic first",
			`s := []int{}; fmt.Println(s[0], len(s[1:]))`,
			[]string{"s := []int{}", "fmt.Println(s[0], len(s[1:]))"},
		},
		{
			"a map literal's value runs before its key is read",
			`m := map[int]int{*q: set()}; _ = m`,
			[]string{"value1 := map[int]int{}", "value1[*q] = set()", "m := value1", "_ = m"},
		},
		{
			"the right side of && runs in an if",
			`b := flag && *q+set() == 0; _ = b`,
			[]string{"cond1 := flag", "if cond1 {", "set1 := set()", "cond1 = *q+set1 == 0", "}", "b := cond1", "_ = b"},
		},
		{
			"an index in a pointer's array stays, though it can panic before the nil check",
			`s := []int{}; var p *struct{ a [2]int }; fmt.Println(p.a[s[0]])`,
			[]string{"s := []int{}", "var p *struct{ a [2]int }", "fmt.Println(p.a[s[0]])"},
		},
		{
			"a call in an index runs before the nil check of the struct that has the array",
			`var p *struct{ a [2]int }; fmt.Println(p.a[set()])`,
			[]string{"var p *struct{ a [2]int }", "set1 := set()", "fmt.Println(p.a[set1])"},
		},
		{
			"a call in the index of a pointer's array stays, as the pointer is read after it",
			`var p *[2]int; fmt.Println((*p)[set()])`,
			[]string{"var p *[2]int", "fmt.Println((*p)[set()])"},
		},
		{
			"a select case that assigns a variable and an element it indexes assigns both in its body",
			`c := make(chan int); i, b := 0, []bool{}; select { case i, b[i] = <-c: }`,
			[]string{"c := make(chan int)", "i, b := 0, []bool{}", "select {", "case v1, v2 := <-c:", "i1 := i", "i, b[i1] = v1, v2", "}"},
		},
		{
			"an interface comparison's operands stay, though the left can panic first",
			`s := []int{}; fmt.Println(any(*q) == any(s[0]))`,
			[]string{"s := []int{}", "fmt.Println(any(*q) == any(s[0]))"},
		},
		{
			"a swap stays, though either index can panic first",
			`s := []int{}; s[0], s[1] = s[1], s[0]`,
			[]string{"s := []int{}", "s[0], s[1] = s[1], s[0]"},
		},
		{
			"an assignment that a later one's panic follows is made first",
			`s, z := []int{}, 0; s[0], s[1] = 5, 1/z`,
			[]string{"s, z := []int{}, 0", "s[0] = 5", "s[1] = 1 / z"},
		},
		{
			"a nil argument of a deferred call",
			`defer fmt.Println(nil, g[0])`,
			[]string{"defer fmt.Println(nil, g[0])"},
		},
		{
			"a select's received value goes to its place when nothing moves",
			`c := make(chan int); select { case g[0] = <-c: }`,
			[]string{"c := make(chan int)", "select {", "case g[0] = <-c:", "}"},
		},
		{
			"a select's received value waits for a call in its place",
			`c := make(chan int); select { case g[set()] = <-c: }`,
			[]string{"c := make(chan int)", "select {", "case v1 := <-c:", "set1 := set()", "g[set1] = v1", "}"},
		},
	}
	for _, c := range cases {
		got := rewritten(t, decls+"func main() {\n"+c.body+"\n}\n")
		var lines []string
		for _, l := range strings.Split(got, "\n") {
			if l = strings.TrimSpace(l); l != "" {
				lines = append(lines, l)
			}
		}
		// The body's braces.
		lines = lines[1 : len(lines)-1]
		if strings.Join(lines, "\n") != strings.Join(c.want, "\n") {
			t.Errorf("%s:\n%s\ngot:\n%s\nwant:\n%s", c.name, c.body, strings.Join(lines, "\n"), strings.Join(c.want, "\n"))
		}
	}
}

func TestPackageVariables(t *testing.T) {
	got := program(t, `
var base int
func set() int { return 1 }
var plain = base + 1
var sum = base + set()
var list = []int{base, set()}
var f = func() int { return base + set() }
var entries map[int]string
var boxed []any
var name, found = entries[set()]
var number, isNumber = boxed[set()].(int)
var one, two = pair(base, set())
func pair(a, b int) (int, int) { return a, b }
`)
	for _, want := range []string{
		"var plain = base + 1",
		"var sum = func() int {; set1 := set(); return base + set1; }()",
		"var list = []int{base, set()}",
		"var f = func() int {; set1 := set(); return base + set1; }",
		"var name, found = func() (string, bool) {; set1 := set(); value1, value2 := entries[set1]; return value1, value2; }()",
		"var number, isNumber = func() (int, bool) {; set1 := set(); asserted1, asserted2 := boxed[set1].(int); return asserted1, asserted2; }()",
		"var one, two = func() (int, int) {; set1 := set(); return pair(base, set1); }()",
	} {
		if !strings.Contains(strings.Join(strings.Fields(strings.ReplaceAll(got, "\n", "; ")), " "), want) {
			t.Errorf("no %s in:\n%s", want, got)
		}
	}
}

func TestMixedSequenceAssignment(t *testing.T) {
	body := rewritten(t, `
func change() int { return 1 }
func main[T ~[2]int | ~[]int](x, y T, p *T, i int) {
	x, x[i] = y, 7
	(*p)[0] = change()
}
`)
	if !strings.Contains(body, "x, x[i] = y, 7") || !strings.Contains(body, "(*p)[0] = change()") {
		t.Fatalf("wrong order or copied array:\n%s", body)
	}
}
