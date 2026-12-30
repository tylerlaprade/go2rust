package plain

import (
	"go/ast"
	"go/token"
	"go/types"
)

type slicePlan struct {
	views           map[types.Object]bool
	origins         map[types.Object]ast.Expr
	elementPointers bool
}

func (j *judge) intList(x ast.Expr) types.Object {
	id, ok := x.(*ast.Ident)
	if !ok {
		return nil
	}
	obj, ok := j.TypesInfo.ObjectOf(id).(*types.Var)
	if !ok {
		return nil
	}
	list, ok := types.Unalias(obj.Type()).(*types.Slice)
	if !ok || !types.Identical(list.Elem(), types.Typ[types.Int]) {
		return nil
	}
	return obj
}

func (j *judge) view(x ast.Expr) bool { return j.views[j.intList(x)] }

func (j *judge) planSlices() {
	j.slicePlan = slicePlan{views: map[types.Object]bool{}, origins: map[types.Object]ast.Expr{}}

	var growing []*ast.CallExpr
	bind := func(lhs, rhs []ast.Expr) {
		if len(lhs) != len(rhs) {
			return
		}
		for i, x := range lhs {
			obj := j.intList(x)
			if obj == nil || j.TypesInfo.Defs[x.(*ast.Ident)] == nil {
				continue
			}
			src := rhs[i]
			j.origins[obj] = src
			if s, ok := src.(*ast.SliceExpr); ok {
				src = s.X
			}
			if other := j.intList(src); other != nil {
				j.views[other] = true
				j.views[obj] = true
			}
		}
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.AssignStmt:
				if v.Tok == token.DEFINE {
					bind(v.Lhs, v.Rhs)
				}
			case *ast.ValueSpec:
				bind(identsOf(v.Names), v.Values)
			case *ast.UnaryExpr:
				if idx, ok := ast.Unparen(v.X).(*ast.IndexExpr); ok && v.Op == token.AND && j.intList(idx.X) != nil {
					j.views[j.intList(idx.X)] = true
					j.elementPointers = true
					if len(j.projections) > 0 {
						j.no(v, "an integer pointer can refer to both a field and a slice element")
					}
				}
			case *ast.SliceExpr:
				if obj := j.intList(v.X); obj != nil && !j.loans[obj] {
					j.views[obj] = true
				}
			case *ast.CallExpr:
				switch j.builtin(v) {
				case "cap":
					if obj := j.intList(v.Args[0]); obj != nil {
						j.views[obj] = true
					}
				case "append":
					growing = append(growing, v)
				}
			}
		}
	}
	for _, c := range growing {
		obj := j.intList(c.Args[0])
		if j.views[obj] && !j.nonempty(j.origins[obj]) {
			j.no(c, "appending to an empty slice may expose the Go compiler's choice of capacity")
		}
	}
}

func (j *judge) nonempty(x ast.Expr) bool {
	switch v := x.(type) {
	case *ast.CompositeLit:
		return len(v.Elts) > 0
	case *ast.CallExpr:
		return j.builtin(v) == "make" && j.between(v.Args[1], 1, 1000000)
	case *ast.SliceExpr:
		return v.Low == nil && v.High != nil && j.between(v.High, 1, 1000000)
	}
	return false
}

func (j *judge) viewUse(x ast.Expr) bool {
	switch p := j.parents[x].(type) {
	case *ast.AssignStmt:
		return j.grows(p) && x == p.Lhs[0] || p.Tok == token.DEFINE && j.viewBinding(x, p.Lhs, p.Rhs)
	case *ast.ValueSpec:
		return j.viewBinding(x, identsOf(p.Names), p.Values)
	case *ast.IndexExpr:
		return x == p.X
	case *ast.SliceExpr:
		return x == p.X && !p.Slice3
	case *ast.CallExpr:
		return j.lends(p, x) || x == p.Args[0] && (j.builtin(p) == "len" || j.builtin(p) == "cap" || j.builtin(p) == "append")
	case *ast.RangeStmt:
		return p.X == x
	}
	return false
}

func (j *judge) viewBinding(x ast.Expr, lhs, rhs []ast.Expr) bool {
	if len(lhs) != len(rhs) {
		return false
	}
	for i, place := range lhs {
		if (x == place || x == rhs[i]) && j.view(place) && j.origins[j.intList(place)] == rhs[i] {
			switch v := rhs[i].(type) {
			case *ast.SliceExpr:
				return j.view(v.X) && !v.Slice3
			case *ast.CompositeLit:
				return true
			case *ast.CallExpr:
				return j.builtin(v) == "make"
			case *ast.Ident:
				return j.view(v)
			}
		}
	}
	return false
}

func (j *judge) makesView(c *ast.CallExpr) bool {
	for o, src := range j.origins {
		if src == c && j.views[o] {
			return true
		}
	}
	return false
}

func (e *writer) needsRoom(appendTo *ast.AssignStmt) bool {
	list := e.object(appendTo.Lhs[0])
	for node := e.parents[appendTo]; node != nil; node = e.parents[node] {
		switch node.(type) {
		case *ast.ForStmt, *ast.RangeStmt:
			return true
		}
	}
	for node := range ast.Preorder(e.fn.Node) {
		id, ok := node.(*ast.Ident)
		if !ok || id.Pos() < appendTo.End() || e.TypesInfo.Uses[id] != list {
			continue
		}
		switch use := e.parents[id].(type) {
		case *ast.IndexExpr, *ast.RangeStmt:
		case *ast.CallExpr:
			if e.builtin(use) == "cap" || e.builtin(use) == "append" {
				return true
			}
		default:
			return true
		}
	}
	return false
}

const sliceName = "IntSlice"

func (e *writer) newView(x ast.Expr) string {
	name := sliceName
	switch v := x.(type) {
	case *ast.CompositeLit:
		e.methods.list = true
		return name + "::from(" + e.composite(v) + ")"
	case *ast.CallExpr:
		e.methods.make = true
		length := e.index(v.Args[1])
		if len(v.Args) == 2 {
			return name + "::new(" + length + ", None)"
		}
		return name + "::new(" + length + ", Some(" + e.index(v.Args[2]) + "))"
	}
	return e.value(x)
}

func (e *writer) sliced(v *ast.SliceExpr) string {
	if e.byteValue(v.X) {
		low, high := "", ""
		if v.Low != nil {
			low = e.index(v.Low)
		}
		if v.High != nil {
			high = e.index(v.High)
		}
		return "&" + e.expr(v.X) + "[" + low + ".." + high + "]"
	}
	if e.rangeTail(v) {
		low := ""
		if v.Low != nil {
			low = e.index(v.Low)
		}
		return e.expr(v.X) + "[" + low + "..]"
	}
	e.methods.view = true
	low, high := "0", e.expr(v.X)+".len()"
	if v.Low != nil {
		low = e.index(v.Low)
	}
	if v.High != nil {
		high = e.index(v.High)
	}
	return e.expr(v.X) + ".view(" + low + ", " + high + ")"
}
