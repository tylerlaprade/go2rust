package facts

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"path/filepath"
	"reflect"
	"sort"
	"strings"
	"testing"
)

// designFailure explains why these tests exist. Read it before changing
// anything here.
const designFailure = `
DESIGN FAILURE, NOT A STALE TEST.

The translation rules may know only the facts listed in
docs/translation_rules.md, section 0. This test failed because the set
of facts changed. A new fact is how context creeps back into the
emitter: a rule starts asking what surrounds its node, then a second
rule asks something else, and the emitter fills with special cases for
combinations of constructs. That is what turned the old emitter
(go/expr.go, go/stmt.go) into 57,000 lines, and Tyler had to stop it.

Do not add the new field to this test's list to make it pass. Instead:
  - if a rule gives the wrong Rust for some program, fix that rule, or
    the shape of the value it handles, in docs/translation_rules.md;
  - if you believe a genuinely new kind of fact is needed, write down
    why, and get Tyler's agreement before changing this list.
`

func fieldNames(v any) []string {
	t := reflect.TypeOf(v)
	var out []string
	for i := 0; i < t.NumField(); i++ {
		out = append(out, t.Field(i).Name)
	}
	sort.Strings(out)
	return out
}

func checkFields(t *testing.T, name string, v any, want ...string) {
	t.Helper()
	sort.Strings(want)
	got := fieldNames(v)
	if strings.Join(got, ",") != strings.Join(want, ",") {
		t.Fatalf("facts.%s has fields %v; the allowed fields are %v.\n%s", name, got, want, designFailure)
	}
}

func TestFactsAreOnlyTheFourKindsOfSectionZero(t *testing.T) {
	// Reassigned: Tyler agreed, Dec 27 2026 ("it's definitely a big
	// improvement. So yes").
	checkFields(t, "Facts", Facts{}, "Types", "Shapes", "Reassigned", "Funcs", "Branches", "Targets")
	// HasReturn: Tyler agreed, Dec 11 2026 ("it either contains a return
	// or it doesn't").
	checkFields(t, "Func", Func{}, "Node", "Sig", "Results", "HasDefer", "HasGoto", "HasReturn", "Captures", "Names")
	checkFields(t, "Branch", Branch{}, "Target", "Keyword", "Label")
	checkFields(t, "Target", Target{}, "Label", "BodyLabel")
}

func TestShapesAreOnlyPlainAndShared(t *testing.T) {
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	fset := token.NewFileSet()
	var parsed []*ast.File
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		f, err := parser.ParseFile(fset, file, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		parsed = append(parsed, f)
	}
	pkg, err := (&types.Config{Importer: importer.ForCompiler(fset, "source", nil)}).Check("facts", fset, parsed, nil)
	if err != nil {
		t.Fatal(err)
	}
	shape := pkg.Scope().Lookup("Shape").Type()
	var got []string
	for _, name := range pkg.Scope().Names() {
		if c, ok := pkg.Scope().Lookup(name).(*types.Const); ok && types.Identical(c.Type(), shape) {
			got = append(got, name)
		}
	}
	if strings.Join(got, ",") != "Plain,Shared" {
		t.Fatalf("the shapes are %v; the allowed shapes are Plain and Shared.\n%s", got, designFailure)
	}
}
