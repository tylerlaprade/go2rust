package plain

import (
	"go/ast"
	"go/types"
	"slices"
	"strings"
)

func borrowedList(t types.Type) *types.Slice {
	list, _ := types.Unalias(t).(*types.Slice)
	return list
}

func (j *judge) planLoans() {
	j.loans = map[types.Object]bool{}
	for _, f := range j.Syntax {
		for _, d := range f.Decls {
			fn, ok := d.(*ast.FuncDecl)
			if !ok {
				continue
			}
			sig := j.TypesInfo.Defs[fn.Name].(*types.Func).Signature()
			for v := range sig.Params().Variables() {
				if borrowedList(v.Type()) != nil {
					j.loans[v] = true
				}
			}
		}
	}
}

func (j *judge) lends(c *ast.CallExpr, x ast.Expr) bool {
	fn := j.callee(c)
	if fn == nil || fn.Pkg() == nil || j.local[fn.Pkg().Path()] == "" && fn.Pkg() != j.Types {
		return false
	}
	sig := j.TypesInfo.TypeOf(c.Fun).Underlying().(*types.Signature)
	i := slices.Index(c.Args, x)
	if i < 0 || i >= sig.Params().Len() || borrowedList(sig.Params().At(i).Type()) == nil {
		return false
	}
	if j.view(x) {
		for p := range sig.Params().Variables() {
			if _, pointer := p.Type().Underlying().(*types.Pointer); pointer {
				return false
			}
		}
	}
	return true
}

func (e *writer) arguments(c *ast.CallExpr) string {
	args := make([]string, len(c.Args))
	for i, x := range c.Args {
		switch {
		case !e.lends(c, x):
			args[i] = e.value(x)
		case e.loans[e.object(x)]:
			args[i] = e.expr(x)
		case e.view(x):
			args[i] = "&" + e.expr(x) + ".iter().map(Cell::get).collect::<Vec<_>>()"
		default:
			args[i] = "&" + strings.TrimPrefix(e.expr(x), "vec!")
		}
	}
	return strings.Join(args, ", ")
}
