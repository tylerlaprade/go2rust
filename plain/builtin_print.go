package plain

import (
	"go/ast"
	"go/types"
)

func (j *judge) printsPlainly(c *ast.CallExpr) {
	if _, alone := j.parents[c].(*ast.ExprStmt); !alone {
		j.no(c, "a print is deferred or started on its own")
	}
	for _, x := range c.Args {
		t := j.TypesInfo.TypeOf(x)
		if tv := j.TypesInfo.Types[x]; tv.IsNil() || !is(t, types.IsString|types.IsInteger|types.IsBoolean) || !j.printable(x, "v") && tv.Value == nil {
			j.no(x, "it prints a "+t.String())
		}
	}
}

func (j *judge) byteLetter(c *ast.CallExpr) bool {
	fun := j.TypesInfo.Types[c.Fun]
	if !fun.IsType() || !is(fun.Type, types.IsString) || len(c.Args) != 1 {
		return false
	}
	x := j.TypesInfo.Types[c.Args[0]]
	number, ok := x.Type.Underlying().(*types.Basic)
	return ok && number.Kind() == types.Uint8 && x.Value == nil
}

func (e *writer) letter(c *ast.CallExpr) string {
	return "char::from(" + e.expr(c.Args[0]).code + ")"
}
