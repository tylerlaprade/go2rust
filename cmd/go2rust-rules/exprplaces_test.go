package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"testing"

	"golang.org/x/tools/go/packages"
)

const twoLineStatement = "/*\x01L10F0G0*/\n" +
	"let x = /*\x01<L11F0G0*/first(r#\"a \"b\" /*\"#, '\\'', 'x')/*\x01>*/ + /*\x01<L12F0G0*/second::<'a>(/* a /* note */ */ 1)/*\x01>*/;\n" +
	"/*\x01L13F0G0*/\n" +
	"third();\n"

func placesOf(t *testing.T, marked, formatted string) (string, []goRun, error) {
	t.Helper()
	text, placed := takeExpressionMarks(marked)
	if strings.Contains(text, "\x01<") || strings.Contains(text, "\x01>") {
		t.Fatalf("an expression mark is left in %q", text)
	}
	statements := []goRun{
		{rust: 1, place: place{line: 10}},
		{rust: uint32(strings.Count(formatted[:strings.Index(formatted, "third")], "\n")) + 1, place: place{line: 13}},
	}
	runs, err := placeWords(formatted, statements, placed)
	return text, runs, err
}

func lineAt(runs []goRun, rust uint32, column uint16) uint32 {
	line := uint32(0)
	for _, r := range runs {
		if r.rust < rust || r.rust == rust && r.column <= column {
			line = r.line
		}
	}
	return line
}

func TestCallsOnOneRustLineKeepTheirGoLines(t *testing.T) {
	formatted := "let x = first(r#\"a \"b\" /*\"#, '\\'', 'x') + second::<'a>(/* a /* note */ */ 1);\nthird();\n"
	_, runs, err := placesOf(t, twoLineStatement, formatted)
	if err != nil {
		t.Fatal(err)
	}
	for word, want := range map[string]uint32{"let": 10, "first": 11, "second": 12} {
		if got := lineAt(runs, 1, uint16(strings.Index(formatted, word)+1)); got != want {
			t.Errorf("%s is at Go line %d, want %d", word, got, want)
		}
	}
	if got := lineAt(runs, 1, wholeLine); got != 0 {
		t.Errorf("a Rust line of three Go lines is at Go line %d without a column, want 0", got)
	}
	if got := lineAt(runs, 2, wholeLine); got != 13 {
		t.Errorf("the next statement is at Go line %d, want 13", got)
	}
}

func TestCallsOnRustLinesOfTheirOwnNeedNoColumn(t *testing.T) {
	formatted := "let x =\n    first(r#\"a \"b\" /*\"#, '\\'', 'x')\n        + second::<'a>(/* a /* note */ */ 1);\nthird();\n"
	_, runs, err := placesOf(t, twoLineStatement, formatted)
	if err != nil {
		t.Fatal(err)
	}
	for rust, want := range map[uint32]uint32{1: 10, 2: 11, 3: 12, 4: 13} {
		if got := lineAt(runs, rust, wholeLine); got != want {
			t.Errorf("Rust line %d is at Go line %d, want %d", rust, got, want)
		}
	}
}

func TestAFileWhoseWordsRustfmtChangedHasNoLines(t *testing.T) {
	_, runs, err := placesOf(t, twoLineStatement, "let x = other();\nthird();\n")
	if err == nil {
		t.Error("changed words were not reported")
	}
	for rust := range uint32(2) {
		if got := lineAt(runs, rust+1, 9); got != 0 {
			t.Errorf("Rust line %d is at Go line %d, want 0", rust+1, got)
		}
	}
}

func TestNamesThatAreRustKeywordsKeepTheirLines(t *testing.T) {
	for _, name := range []string{"r#use", "r#mod"} {
		marked := strings.ReplaceAll(twoLineStatement, "first(", name+"(")
		formatted := "let x = " + name + "(r#\"a \"b\" /*\"#, '\\'', 'x') + second::<'a>(/* a /* note */ */ 1);\nthird();\n"
		_, runs, err := placesOf(t, marked, formatted)
		if err != nil {
			t.Fatal(err)
		}
		if got := lineAt(runs, 1, uint16(strings.Index(formatted, "second")+1)); got != 12 {
			t.Errorf("the call after %s is at Go line %d, want 12", name, got)
		}
	}
}

func checkedPackage(t *testing.T, src string) *packages.Package {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", src, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	info := &types.Info{Types: map[ast.Expr]types.TypeAndValue{}, Uses: map[*ast.Ident]types.Object{}, Defs: map[*ast.Ident]types.Object{}}
	if _, err := (&types.Config{}).Check("p", fset, []*ast.File{file}, info); err != nil {
		t.Fatal(err)
	}
	return &packages.Package{PkgPath: "p", Fset: fset, Syntax: []*ast.File{file}, TypesInfo: info}
}

func checkedFunction(t *testing.T, src string) (*types.Info, *ast.FuncType, *ast.BlockStmt) {
	t.Helper()
	p := checkedPackage(t, src)
	f := p.Syntax[0].Decls[0].(*ast.FuncDecl)
	return p.TypesInfo, f.Type, f.Body
}

func TestADeadGotoMakesNoLoop(t *testing.T) {
	info, typ, body := checkedFunction(t, `package p
func f(x int) int {
again:
	defer println()
	if true || x > 1 {
		return x
	}
	goto again
}`)
	if got := deferLineOf(info, typ, body, &loopsLeftOpen{}); got != deferLineReturn {
		t.Errorf("the deferred call runs at %v, want the return's line", got)
	}
}

func TestDeadExitsOfARangeOverAFunctionCount(t *testing.T) {
	for _, exit := range []struct{ label, statement string }{
		{"", "defer println()"},
		{"", "return x"},
		{"again:", "goto again"},
	} {
		t.Run(exit.statement, func(t *testing.T) {
			info, typ, body := checkedFunction(t, `package p
func f(x int, each func(func() bool)) int {
`+exit.label+`
	defer println(); defer println(); defer println(); defer println()
	defer println(); defer println(); defer println(); defer println()
	for range each {
		if false {
			`+exit.statement+`
		}
	}
	return x
}`)
			if got := deferLineOf(info, typ, body, &loopsLeftOpen{}); got != deferLineBrace {
				t.Errorf("the deferred call runs at %v, want the closing brace", got)
			}
		})
	}
}

func TestALoopMadeByGotoReachesTheDefersAfterIt(t *testing.T) {
	const loop = `
	n := 0
again:
	n++
	if n < 3 {
		goto again
	}
`
	for _, test := range []struct {
		name, before string
		want         deferLine
	}{
		{"in a block", "{" + loop + "}", deferLineBrace},
		{"in a block of a block", "{ {" + loop + "} }", deferLineBrace},
		{"in an if that is always taken", "if true {" + loop + "}", deferLineBrace},
		{"in the else of an if that is never taken", "if false {} else {" + loop + "}", deferLineBrace},
		{"in an if", "if x > 1 {" + loop + "}", deferLineReturn},
		{"in a case", "switch x { case 1:" + loop + "}", deferLineReturn},
		{"in a called literal", "func() {" + loop + "}()", deferLineUnknown},
		{"in a literal that a goroutine runs", "go func() {" + loop + "}()", deferLineReturn},
		{"in a called variable", "f := func() {" + loop + "}; f()", deferLineUnknown},
		{"in a function", "looping(x)", deferLineUnknown},
		{"in a function that a function calls", "callsLooping(x)", deferLineUnknown},
		{"in a function called in an if", "if x > 1 { looping(x) }", deferLineReturn},
		{"in a function called by an if's condition", "if looping(x) > 1 { return x }", deferLineUnknown},
		{"in a function called by an if's initializer", "if y := looping(x); y > 1 { return x }", deferLineUnknown},
		{"in a function called by a loop's condition", "for i := 0; i < looping(x); i++ {}", deferLineUnknown},
		{"in a function called by a case", "switch { case looping(x) > 1: return x }", deferLineUnknown},
		{"in a function that a goroutine's argument calls", "go println(looping(x))", deferLineUnknown},
		{"in a function called by a range's key", "var a [9]int; for a[looping(0)] = range 2 {}", deferLineUnknown},
		{"in a function called by a range's value", "var a [9]int; for _, a[looping(0)] = range []int{1} {}", deferLineUnknown},
		{"in a function called by the key of a range over a function", "var a [9]int; for a[looping(0)] = range counted {}", deferLineUnknown},
		{"in a function that a range's key calls without inlining", "var a [9]int; for a[kept(0)] = range 2 {}", deferLineReturn},
		{"in a method called through an interface", "var l looper = looped{}; l.loop()", deferLineUnknown},
		{"in a function that takes no inlining", "kept(x)", deferLineReturn},
		{"in a function with a defer", "defers(x)", deferLineReturn},
		{"in a function given to assembly", "assembly(looping)", deferLineReturn},
	} {
		t.Run(test.name, func(t *testing.T) {
			p := checkedPackage(t, `package p
func f(x int) int {
	`+test.before+`
	defer println()
	return x
}
func looping(int) int {`+loop+`return n }
func callsLooping(x int) int { return looping(x) + 1 }
//go:noinline
func kept(int) int {`+loop+`return n }
func defers(int) int { defer println();`+loop+`return n }
func assembly(func(int) int)
func counted(yield func(int) bool) { yield(1) }
type looper interface{ loop() }
type looped struct{}
func (looped) loop() {`+loop+`}
`)
			body := p.Syntax[0].Decls[0].(*ast.FuncDecl).Body
			lines := deferLinesOf(p, loopsGcLeavesOpen([]*packages.Package{p}))
			if got := lines[body.Lbrace]; got != test.want {
				t.Errorf("the deferred call runs at %v, want %v", got, test.want)
			}
		})
	}
}
