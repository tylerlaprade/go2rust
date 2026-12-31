package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"math"
	"slices"
)

type interval struct {
	low, high types.Object
}

func (e *writer) indexDraws() {
	e.draws = map[*ast.BinaryExpr]interval{}
	e.drawn = map[types.Object]bool{}
	e.listDraws = map[types.Object]bool{}
	for _, file := range e.Syntax {
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || len(fn.Body.List) != 1 {
				continue
			}
			f := e.TypesInfo.Defs[fn.Name].(*types.Func)
			sig := f.Signature()
			if e.visible[f] || sig.Params().Len() != 2 || sig.Results().Len() != 1 {
				continue
			}
			ret, ok := fn.Body.List[0].(*ast.ReturnStmt)
			if !ok || len(ret.Results) != 1 {
				continue
			}
			sum, ok := ast.Unparen(ret.Results[0]).(*ast.BinaryExpr)
			if !ok || sum.Op != token.ADD {
				continue
			}
			low, high := sig.Params().At(0), sig.Params().At(1)
			if e.object(sum.Y) != low || !e.inclusiveDraw(sum.X, low, high) {
				continue
			}
			targets := e.indexCallers(f)
			if len(targets) == 0 {
				continue
			}
			e.draws[sum] = interval{low, high}
			e.listDraws[f] = e.drawsFromLists(f, fn, file)
			for _, obj := range append(targets, low, high, sig.Results().At(0)) {
				e.drawn[obj] = true
			}
		}
	}
}

func (e *writer) drawsFromLists(f *types.Func, fn *ast.FuncDecl, file *ast.File) bool {
	for id, obj := range e.TypesInfo.Uses {
		if obj == f && e.lastIndex(e.parents[id].(*ast.CallExpr).Args[1]) == nil {
			return false
		}
	}
	return fn.Doc == nil && !slices.ContainsFunc(file.Comments, func(g *ast.CommentGroup) bool {
		return g.Pos() >= fn.Pos() && e.line(g.Pos()) <= e.line(fn.End())
	})
}

func (e *writer) listDraw(c *ast.CallExpr) string {
	e.random = true
	return "fastrand::usize(" + e.index(c.Args[0]) + ".." + e.lengthOf(e.lastIndex(c.Args[1])) + ")"
}

func (e *writer) inclusiveDraw(x ast.Expr, low, high types.Object) bool {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	if !ok || e.functionName(c) != "math/rand.Intn" {
		return false
	}
	size, ok := ast.Unparen(c.Args[0]).(*ast.BinaryExpr)
	if !ok || size.Op != token.ADD || !e.between(size.Y, 1, 1) {
		return false
	}
	diff, ok := ast.Unparen(size.X).(*ast.BinaryExpr)
	return ok && diff.Op == token.SUB && e.object(diff.X) == high && e.object(diff.Y) == low
}

func (e *writer) lastIndex(x ast.Expr) ast.Expr {
	diff, ok := ast.Unparen(x).(*ast.BinaryExpr)
	if !ok || diff.Op != token.SUB || e.builtin(diff.X) != "len" || !e.between(diff.Y, 1, 1) {
		return nil
	}
	return diff.X.(*ast.CallExpr).Args[0]
}

func (e *writer) indexCallers(f *types.Func) []types.Object {
	var targets []types.Object
	for id, obj := range e.TypesInfo.Uses {
		if obj != f {
			continue
		}
		c, ok := e.parents[id].(*ast.CallExpr)
		if !ok || c.Fun != id || len(c.Args) != 2 || !e.between(c.Args[0], 0, math.MaxInt64) {
			return nil
		}
		if !e.between(c.Args[1], 0, math.MaxInt64-1) && e.lastIndex(c.Args[1]) == nil {
			return nil
		}
		assign, ok := e.parents[c].(*ast.AssignStmt)
		if !ok || assign.Tok != token.DEFINE || len(assign.Lhs) != 1 {
			return nil
		}
		dst := e.object(assign.Lhs[0])
		if dst == nil {
			return nil
		}
		for use, value := range e.TypesInfo.Uses {
			if value != dst {
				continue
			}
			at, ok := e.parents[use].(*ast.IndexExpr)
			if !ok || at.Index != use {
				return nil
			}
			if e.isMap(at.X) {
				m := e.object(at.X)
				if !e.sets[m] {
					return nil
				}
				for key, o := range e.TypesInfo.Uses {
					if o == m && e.object(e.parents[key].(*ast.IndexExpr).Index) != dst {
						return nil
					}
				}
				targets = append(targets, m)
			}
		}
		targets = append(targets, dst)
	}
	return targets
}
