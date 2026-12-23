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

// rewritten type-checks src, runs the pass, and prints main's body.
func rewritten(t *testing.T, src string) string {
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
	Package(info, pkg, []*ast.File{f})
	for _, d := range f.Decls {
		if fd, ok := d.(*ast.FuncDecl); ok && fd.Name.Name == "main" {
			var b bytes.Buffer
			if err := printer.Fprint(&b, token.NewFileSet(), fd.Body); err != nil {
				t.Fatal(err)
			}
			return b.String()
		}
	}
	t.Fatal("no main")
	return ""
}

func TestOrder(t *testing.T) {
	const decls = `
var g = []int{1}
var flag bool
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
			"the statement's own call stays",
			`x := set(); _ = x`,
			[]string{"x := set()", "_ = x"},
		},
		{
			"an index place's operands are read after the value",
			`g[0] = set()`,
			[]string{"set1 := set()", "g[0] = set1"},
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

func TestMixedSequenceAssignment(t *testing.T) {
	body := rewritten(t, `
func change() int { return 1 }
func main[T ~[2]int | ~[]int](x, y T, p *T, i int) {
	x, x[i] = y, 7
	(*p)[0] = change()
}
`)
	if !strings.Contains(body, "x, x[i] = y, 7") || !strings.Contains(body, "change1 := change()") {
		t.Fatalf("wrong order or copied array:\n%s", body)
	}
}
