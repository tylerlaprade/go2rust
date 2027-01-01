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

func borrowedCollection(t types.Type) bool {
	_, ok := types.Unalias(t).(*types.Map)
	return ok || borrowedList(t) != nil
}

func (j *judge) planLoans() {
	j.loans = map[types.Object]bool{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			if r, ok := n.(*ast.RangeStmt); ok && r.Value != nil {
				if obj := j.object(r.Value); obj != nil && borrowedList(obj.Type()) != nil {
					j.loans[obj] = true
				}
			}
		}
		for _, d := range f.Decls {
			fn, ok := d.(*ast.FuncDecl)
			if !ok {
				continue
			}
			sig := j.TypesInfo.Defs[fn.Name].(*types.Func).Signature()
			for v := range sig.Params().Variables() {
				if borrowedCollection(v.Type()) {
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
	if i < 0 || i >= sig.Params().Len() || !borrowedCollection(sig.Params().At(i).Type()) {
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

func (e *writer) borrowElement(to ast.Expr, item *ast.IndexExpr) bool {
	obj := e.object(to)
	if obj == nil || !is(e.typ(item), types.IsString) || borrowedList(e.typ(item.X)) == nil || e.assigns(e.fn.Node, obj) {
		return false
	}
	base := e.object(item.X)
	return e.loans[base] && !e.assigns(e.fn.Node, base)
}

func (e *writer) argumentList(c *ast.CallExpr) []string {
	fn := e.callee(c)
	args := make([]string, len(c.Args))
	for i, x := range c.Args {
		switch {
		case e.vanishes[x]:
		case e.lendsRecord(e.parameter(c, x)):
			args[i] = e.lendRecord(x, e.parameter(c, x))
		case e.lendsShared(e.parameter(c, x)):
			args[i] = e.lendTo(c, x, e.parameter(c, x))
		case e.byteText[e.textParameter(c, x)]:
			args[i] = e.expr(x)
			switch {
			case e.ownsBytes(x):
				args[i] = "&" + args[i]
			case !e.byteValue(x):
				args[i] += ".as_bytes()"
			}
		case fn != nil && i < fn.Signature().Params().Len() && e.dimensions[fn.Signature().Params().At(i)]:
			args[i] = e.index(x)
		case e.lent[e.parameter(c, x)]:
			args[i] = e.lend(c, x)
		case !e.lends(c, x):
			args[i] = e.value(x)
		case e.loans[e.object(x)] || e.lentWhole(x) && e.holding(x).form == reference:
			args[i] = e.expr(x)
		case e.view(x):
			args[i] = "&" + e.expr(x) + ".iter().map(std::cell::Cell::get).collect::<Vec<_>>()"
		default:
			args[i] = "&" + strings.TrimPrefix(e.expr(ast.Unparen(x)), "vec!")
		}
	}
	return slices.DeleteFunc(args, func(arg string) bool { return arg == "" })
}

func (j *judge) returnsList(x ast.Expr) bool {
	c, ok := x.(*ast.CallExpr)
	if !ok {
		return false
	}
	return j.ownFunction(j.callee(c)) && borrowedCollection(j.TypesInfo.TypeOf(c))
}

func (j *judge) rangeTail(v *ast.SliceExpr) bool {
	loop, ok := j.parents[v].(*ast.RangeStmt)
	return ok && loop.X == v && v.High == nil && j.loans[j.object(v.X)] && borrowedList(j.TypesInfo.TypeOf(v.X)) != nil
}
