package rules

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"testing"
)

// designFailure explains why these tests exist. Read it before changing
// anything here.
const designFailure = `
DESIGN FAILURE, NOT A STALE TEST.

Each Go construct has one translation that is right wherever the
construct appears (docs/translation_rules.md). A rule sees its own
syntax node and the facts of section 0, nothing else. This test failed
because the emitter gained a way to see more: state that carries what
surrounds a node, a flag that makes a rule behave differently in
different places, or a walk over the tree.

That is the pattern that turned the old emitter (go/expr.go, go/stmt.go)
into 57,000 lines of special cases for combinations of constructs: an
index inside a call inside a closure, and so on without end, because
programs nest without limit. Tyler had to stop it.

Do not edit this test to make it pass. Instead:
  - if a rule gives the wrong Rust for some program, the rule or the
    shape of a value is wrong: fix it in docs/translation_rules.md and
    here, for every place the construct can appear;
  - if a rule needs a fact it does not have, the fact belongs in package
    facts, as one of the kinds section 0 allows;
  - if you believe a genuinely new kind of context is needed, write down
    why, and get Tyler's agreement first.
`

// sources parses the package's non-test files.
func sources(t *testing.T) []*ast.File {
	t.Helper()
	fset := token.NewFileSet()
	paths, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	var files []*ast.File
	for _, p := range paths {
		if strings.HasSuffix(p, "_test.go") {
			continue
		}
		src, err := os.ReadFile(p)
		if err != nil {
			t.Fatal(err)
		}
		f, err := parser.ParseFile(fset, p, src, 0)
		if err != nil {
			t.Fatal(err)
		}
		files = append(files, f)
	}
	if len(files) == 0 {
		t.Fatal("no sources found")
	}
	return files
}

// The emitter's state is the facts, the package being written, the
// function being written (section 0, item 3) and a counter for the names
// of temporaries. Nothing else.
func TestEmitterCarriesNoContext(t *testing.T) {
	want := []string{"facts", "fn", "pkg", "tmp"}
	for _, f := range sources(t) {
		for _, d := range f.Decls {
			g, ok := d.(*ast.GenDecl)
			if !ok || g.Tok != token.TYPE {
				continue
			}
			for _, s := range g.Specs {
				ts := s.(*ast.TypeSpec)
				st, ok := ts.Type.(*ast.StructType)
				if !ok {
					continue
				}
				if ts.Name.Name != "Emitter" {
					t.Errorf("package rules declares struct type %s. Rules have no state of their own besides Emitter's; a struct that travels with a rule can carry context.\n%s", ts.Name.Name, designFailure)
					continue
				}
				var got []string
				for _, fld := range st.Fields.List {
					for _, n := range fld.Names {
						got = append(got, n.Name)
					}
				}
				sort.Strings(got)
				if strings.Join(got, ",") != strings.Join(want, ",") {
					t.Errorf("Emitter has fields %v; the allowed fields are %v.\n%s", got, want, designFailure)
				}
			}
		}
	}
}

// Package variables would let one rule leave a note for another.
func TestNoPackageVariables(t *testing.T) {
	for _, f := range sources(t) {
		for _, d := range f.Decls {
			if g, ok := d.(*ast.GenDecl); ok && g.Tok == token.VAR {
				for _, s := range g.Specs {
					for _, n := range s.(*ast.ValueSpec).Names {
						t.Errorf("package rules declares the package variable %s. A package variable lets one rule leave a note for another, which is context by another name. Use a constant or a function.\n%s", n.Name, designFailure)
					}
				}
			}
		}
	}
}

// contextWords are the parameter names that say a function is being told
// where it is.
var contextWords = []string{"parent", "outer", "enclos", "context", "ctx", "inside", "within", "nest", "depth", "mode", "stack", "ancestor", "surround", "caller", "flag", "where", "position"}

// No function takes a flag or its surroundings. A boolean parameter is
// the classic way to make one rule behave two ways depending on where it
// is called from.
func TestRulesTakeNoFlagsOrSurroundings(t *testing.T) {
	for _, f := range sources(t) {
		for _, d := range f.Decls {
			fd, ok := d.(*ast.FuncDecl)
			if !ok {
				continue
			}
			for _, p := range fd.Type.Params.List {
				if id, ok := p.Type.(*ast.Ident); ok && id.Name == "bool" {
					t.Errorf("%s takes a bool parameter. A flag makes one rule behave differently depending on where it is called from; write two rules for two constructs instead.\n%s", fd.Name.Name, designFailure)
				}
				for _, n := range p.Names {
					lower := strings.ToLower(n.Name)
					for _, w := range contextWords {
						if strings.Contains(lower, w) {
							t.Errorf("%s has a parameter %q, which reads as being told its surroundings.\n%s", fd.Name.Name, n.Name, designFailure)
						}
					}
				}
				if at, ok := p.Type.(*ast.ArrayType); ok {
					if sel, ok := at.Elt.(*ast.SelectorExpr); ok && sel.Sel.Name == "Node" {
						t.Errorf("%s takes a []ast.Node, a path of surrounding nodes.\n%s", fd.Name.Name, designFailure)
					}
				}
			}
		}
	}
}

// Walking the tree from a rule is how a rule finds out about its
// surroundings, or about distant parts of its own subtree. Whatever a
// rule needs from a walk is a fact, computed in package facts.
func TestRulesDoNotWalkTheTree(t *testing.T) {
	forbiddenImports := []string{"golang.org/x/tools/go/ast/astutil", "golang.org/x/tools/go/ast/inspector"}
	for _, f := range sources(t) {
		for _, imp := range f.Imports {
			for _, bad := range forbiddenImports {
				if strings.Trim(imp.Path.Value, `"`) == bad {
					t.Errorf("package rules imports %s.\n%s", bad, designFailure)
				}
			}
		}
		ast.Inspect(f, func(n ast.Node) bool {
			call, ok := n.(*ast.CallExpr)
			if !ok {
				return true
			}
			if sel, ok := call.Fun.(*ast.SelectorExpr); ok {
				if x, ok := sel.X.(*ast.Ident); ok && x.Name == "ast" {
					switch sel.Sel.Name {
					case "Inspect", "Walk", "Preorder":
						t.Errorf("a rule calls ast.%s. A rule that walks the tree can see past its own node.\n%s", sel.Sel.Name, designFailure)
					}
				}
			}
			return true
		})
	}
}

// A type declared inside a function escapes the check on package-level
// types above, so there are none.
func TestNoTypesInsideFunctions(t *testing.T) {
	for _, f := range sources(t) {
		for _, d := range f.Decls {
			fd, ok := d.(*ast.FuncDecl)
			if !ok || fd.Body == nil {
				continue
			}
			ast.Inspect(fd.Body, func(n ast.Node) bool {
				if ts, ok := n.(*ast.TypeSpec); ok {
					t.Errorf("%s declares the type %s inside it. A type inside a rule can carry what the rule was told about its surroundings past the checks on package-level types.\n%s", fd.Name.Name, ts.Name.Name, designFailure)
				}
				return true
			})
		}
	}
}

// The Rust the rules write has no unsafe block: a Go program gets unsafe
// only through its own use of package unsafe, which the runtime's
// pointer conversions carry. Unsafe code belongs in the runtime (rt/),
// behind a safe function the rules call.
func TestRulesWriteNoUnsafeBlocks(t *testing.T) {
	for _, f := range sources(t) {
		ast.Inspect(f, func(n ast.Node) bool {
			lit, ok := n.(*ast.BasicLit)
			if !ok || lit.Kind != token.STRING {
				return true
			}
			text := strings.ReplaceAll(lit.Value, " ", "")
			if strings.Contains(text, "unsafe{") || strings.Contains(text, "unsafefn") || strings.Contains(text, "unsafeimpl") {
				t.Errorf("a rule writes Rust with unsafe in it (%s). That puts unsafe into programs whose Go had none; give the runtime a safe function for it instead.", lit.Value)
			}
			return true
		})
	}
}

func TestRulesAskForNoLiteralName(t *testing.T) {
	exceptions := map[string]bool{"recover": true}
	for _, f := range sources(t) {
		ast.Inspect(f, func(n ast.Node) bool {
			index, ok := n.(*ast.IndexExpr)
			if !ok {
				return true
			}
			sel, ok := index.X.(*ast.SelectorExpr)
			if !ok || sel.Sel.Name != "Names" {
				return true
			}
			if name, ok := index.Index.(*ast.BasicLit); ok && name.Kind == token.STRING && !exceptions[strings.Trim(name.Value, `"`)] {
				t.Errorf("a rule looks up %s in a function's Names, which only keep temporaries apart from the function's own names; what a function does is a fact.\n%s", name.Value, designFailure)
			}
			return true
		})
	}
}
