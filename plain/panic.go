package plain

import (
	"go/ast"
	"go/types"
	"slices"
	"strings"
)

func (j *judge) panics(c *ast.CallExpr) {
	if _, alone := j.parents[c].(*ast.ExprStmt); !alone {
		j.no(c, "a panic is deferred or started on its own")
	}
	x := c.Args[0]
	if t := j.TypesInfo.TypeOf(x); j.TypesInfo.Types[x].IsNil() || !failure(t) && (!is(t, types.IsString|types.IsInteger|types.IsBoolean) || !j.printable(x, "v")) {
		j.no(x, "it panics with a "+t.String())
	}
}

func (e *writer) panic(c *ast.CallExpr) string {
	if parts := e.bytePrint(c.Args, false); parts != nil {
		text := parts[0]
		if len(parts) > 1 {
			text = "&[" + strings.Join(parts, ", ") + "].concat()"
		}
		return `panic!("{}", String::from_utf8_lossy(` + text + "))"
	}
	if made, ok := ast.Unparen(c.Args[0]).(*ast.CallExpr); ok && e.functionName(made) == "fmt.Sprintf" && !slices.ContainsFunc(made.Args, e.byteValue) {
		return e.pattern(made.Args).write("panic")
	}
	var d display
	d.show(e, c.Args[0], "{}")
	return d.write("panic")
}
