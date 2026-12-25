package main

import (
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"testing"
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

func checkedFunction(t *testing.T, src string) (*types.Info, *ast.FuncType, *ast.BlockStmt) {
	t.Helper()
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", src, 0)
	if err != nil {
		t.Fatal(err)
	}
	info := &types.Info{Types: map[ast.Expr]types.TypeAndValue{}, Uses: map[*ast.Ident]types.Object{}, Defs: map[*ast.Ident]types.Object{}}
	if _, err := (&types.Config{}).Check("p", fset, []*ast.File{file}, info); err != nil {
		t.Fatal(err)
	}
	f := file.Decls[0].(*ast.FuncDecl)
	return info, f.Type, f.Body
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
	if got := deferLineOf(info, typ, body); got != deferLineReturn {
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
			if got := deferLineOf(info, typ, body); got != deferLineBrace {
				t.Errorf("the deferred call runs at %v, want the closing brace", got)
			}
		})
	}
}
