package order

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"testing"
)

func roundedOnce(t *testing.T, body string, merged Merged) (string, []Place) {
	t.Helper()
	fset := token.NewFileSet()
	src := "package p\n\nfunc f(a, b, c float64, s []float64, z complex128) float64 {\n" + body + "\n}\n"
	file, err := parser.ParseFile(fset, "p.go", src, 0)
	if err != nil {
		t.Fatal(err)
	}
	info := &types.Info{Types: map[ast.Expr]types.TypeAndValue{}, Defs: map[*ast.Ident]types.Object{}, Uses: map[*ast.Ident]types.Object{}}
	pkg, err := (&types.Config{Importer: importer.Default()}).Check("p", fset, []*ast.File{file}, info)
	if err != nil {
		t.Fatal(err)
	}
	places := map[Place]Merged{}
	ast.Inspect(file, func(n ast.Node) bool {
		pos := token.NoPos
		switch n := n.(type) {
		case *ast.BinaryExpr:
			if n.Op == token.ADD || n.Op == token.SUB || n.Op == token.MUL && types.Identical(info.TypeOf(n), types.Typ[types.Complex128]) {
				pos = n.OpPos
			}
		case *ast.AssignStmt:
			if n.Tok == token.ADD_ASSIGN || n.Tok == token.SUB_ASSIGN {
				pos = n.TokPos
			}
		}
		if pos.IsValid() {
			p := fset.Position(pos)
			places[Place{p.Line, p.Column}] = merged
		}
		return true
	})
	left := RoundSumsOnce(fset, info, pkg, file, places)
	return strings.Join(strings.Fields(printed(t, file.Decls[0].(*ast.FuncDecl).Body)), " "), left
}

func TestSumsRoundOnceWithTheirProduct(t *testing.T) {
	cases := []struct {
		name, body, want string
		merged           Merged
	}{
		{"product first", "return a*b + c", "return arm_mul_add(a, b, c)", OnlyProduct},
		{"product last", "return c - a*b", "return arm_sub_mul(c, a, b)", OnlyProduct},
		{"negated product", "return -(a*b) - c", "return arm_mul_sub(-(a), b, c)", OnlyProduct},
		{"added to a place", "s[0] += a * b; return 0", "s[0] = arm_add_mul(s[0], a, b)", OnlyProduct},
		{"left of two products", "return a*b + b*c", "return arm_mul_add(a, b, b*c)", LeftProduct},
		{"right of two products", "return a*b + b*c", "return arm_add_mul(a*b, b, c)", RightProduct},
		{"a difference of two products", "return a*b - b*c", "return arm_sub_mul(a*b, b, c)", OnlyProduct},
		{"division by a power of two", "return a/4 + c", "return arm_mul_add(a, 1/4, c)", OnlyProduct},
		{"a variable's product", "p := a * b; return p + c", "p := a * b return arm_mul_add(a, b, c)", OnlyProduct},
		{"a factor that changes", "p := a * b; a = 9; return p + c", "factor1 := a p := factor1 * b a = 9 return arm_mul_add(factor1, b, c)", OnlyProduct},
		{"the variable the sum is stored in", "p := a * b; p = p + c; return p", "p := a * b p = arm_mul_add(a, b, c) return p", OnlyProduct},
		{"a variable multiplied in place", "a *= b; return a + c", "factor1 := a a = factor1 * (b) return arm_mul_add(factor1, b, c)", OnlyProduct},
		{"a product made in an if statement", "if p := s[0] * b; p > 0 { return p + c }; return 0", "factor1 := s[0] if p := factor1 * b; p > 0 { return arm_mul_add(factor1, b, c) }", OnlyProduct},
		{"a product made in a loop that is left", "p := a; for { p = s[1] * b; if p > 0 { break } }; return p + c", "factor1 := 0 for { factor1 = s[1] p = factor1 * b if p > 0 { break } } return arm_mul_add(factor1, b, c)", OnlyProduct},
		{"a complex product", "return real(z * z)", "return real(arm_complex_product(z, z))", RightProduct},
	}
	for _, c := range cases {
		got, left := roundedOnce(t, c.body, c.merged)
		if !strings.Contains(got, c.want) || len(left) > 0 {
			t.Errorf("%s: got %s with %v left, want %s", c.name, got, left, c.want)
		}
	}
}

func TestASumWithoutOneKnownProductKeepsItsRoundings(t *testing.T) {
	for name, body := range map[string]string{
		"no product":                       "return a + c",
		"two products and no mark":         "return a*b + b*c",
		"assigned in one branch":           "p := a; if b > 0 { p = a * b }; return p + c",
		"assigned again in the loop":       "p := a * b; for a < 9 { a = p + c; p = b }; return a",
		"assigned by a closure":            "p := a * b; func() { p = c }(); return p + c",
		"changed through a pointer":        "p := a * b; q := &p; *q = c; return p + c",
		"a loop left before the product":   "p := a; for { if b > 0 { break }; p = a * b }; return p + c",
		"a loop that may not run":          "p := a; for b > 0 { p = a * b; b-- }; return p + c",
		"an index that a call can change":  "i := func() int { return 0 }; s[i()] += a * b; return 0",
		"a division that is not a product": "return a/3 + c",
	} {
		got, left := roundedOnce(t, body, OnlyProduct)
		if strings.Contains(got, "arm_") || len(left) == 0 {
			t.Errorf("%s: got %s with %v left", name, got, left)
		}
	}
}
