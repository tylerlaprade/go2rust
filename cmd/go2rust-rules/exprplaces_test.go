package main

import (
	"fmt"
	"go/token"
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

func TestPathOverSeveralLinesNamesNone(t *testing.T) {
	fset := token.NewFileSet()
	file := fset.AddFile("p.go", -1, 40)
	file.SetLines([]int{0, 10, 20, 30})
	first, same, below := file.Pos(12), file.Pos(15), file.Pos(25)
	for _, c := range []struct {
		steps string
		line  int
	}{
		{fmt.Sprintf("%d", first), 2},
		{fmt.Sprintf("%d,%d", first, same), 2},
		{fmt.Sprintf("%d,%d", first, below), 0},
		{fmt.Sprintf("%d,%d,%d", first, below, first), 0},
	} {
		marked := lineMarks("/*\x01<"+c.steps+"*/get!(b.arr[i])/*\x01>*/", fset, &goFuncs{}, &fileLines{goFile: "p.go"})
		if want := fmt.Sprintf("/*\x01<L%dF0G0*/get!(b.arr[i])/*\x01>*/", c.line); marked != want {
			t.Errorf("steps %s: got %q, want %q", c.steps, marked, want)
		}
	}
}
