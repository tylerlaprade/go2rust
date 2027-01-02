package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

func lineList(t types.Type) bool {
	list := borrowedList(t)
	return list != nil && types.Identical(list.Elem(), types.Typ[types.String])
}

func (j *judge) markLines(x ast.Expr, uses map[types.Object][]ast.Expr) []ast.Expr {
	v, ok := j.object(x).(*types.Var)
	if !ok || !lineList(v.Type()) || v.Kind() != types.LocalVar || packageVariable(v) {
		j.no(x, "a list of input lines needs its own local variable")
		return nil
	}
	if j.lineLists[v] {
		return nil
	}
	j.lineLists[v] = true
	return uses[v]
}

func (j *judge) lineListUse(x ast.Expr, uses map[types.Object][]ast.Expr) []ast.Expr {
	switch p := j.parents[x].(type) {
	case *ast.RangeStmt:
		if p.X == x && (p.Value == nil || isBlank(p.Value)) {
			return nil
		}
		if p.X == x && p.Tok == token.DEFINE {
			v := j.object(p.Value)
			if j.assigns(p.Body, v) {
				j.no(x, "an input line is replaced during the loop")
				return nil
			}
			if !j.byteText[v] {
				j.byteText[v] = true
				return uses[v]
			}
			return nil
		}
	case *ast.AssignStmt:
		if j.grows(p) {
			return nil
		}
	case *ast.CallExpr:
		if j.builtin(p) == "len" || j.builtin(p) == "append" && p.Args[0] == x {
			return nil
		}
		if to := j.parameter(p, x); to != nil && to.Pkg() == j.Types && lineList(to.Type()) {
			if j.lineLists[to] {
				return nil
			}
			j.lineLists[to] = true
			return uses[to]
		}
	case *ast.ReturnStmt:
		fn, ok := j.enclosing(p).(*ast.FuncDecl)
		if ok && j.separateLists(p) {
			result := j.TypesInfo.Defs[fn.Name].(*types.Func).Signature().Results().At(slices.Index(p.Results, x))
			if !j.lineLists[result] {
				j.lineLists[result] = true
				return j.linesReturned(result, p, uses)
			}
			return nil
		}
	}
	j.no(x, "a list of input lines may contain bytes outside UTF-8 here")
	return nil
}

func (j *judge) checkLineLists() {
	if len(j.lineLists) == 0 {
		return
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.CallExpr:
				for _, arg := range v.Args {
					if j.lineLists[j.parameter(v, arg)] && !j.lineLists[j.object(arg)] {
						j.no(arg, "a list of input lines and a list of text reach the same parameter")
					}
				}
			case *ast.ValueSpec:
				for _, name := range v.Names {
					if j.lineLists[j.object(name)] && len(v.Values) != 0 {
						j.no(name, "a list of input lines starts with other text")
					}
				}
			case *ast.AssignStmt:
				if v.Tok == token.DEFINE {
					for i, name := range v.Lhs {
						if !j.lineLists[j.object(name)] {
							continue
						}
						c, ok := v.Rhs[0].(*ast.CallExpr)
						if ok && j.byteSplit(c) && j.newLocal(c) != nil {
							continue
						}
						if !ok || len(v.Rhs) != 1 || len(v.Lhs) < 2 || j.callee(c) == nil || !j.lineLists[j.callee(c).Signature().Results().At(i)] {
							j.no(name, "a list of input lines starts with other text")
						}
					}
				}
			case *ast.ReturnStmt:
				if fn, ok := j.enclosing(v).(*ast.FuncDecl); ok {
					results := j.TypesInfo.Defs[fn.Name].(*types.Func).Signature().Results()
					for i, expr := range v.Results {
						if j.lineLists[results.At(i)] && !j.lineLists[j.object(expr)] {
							j.no(expr, "a list of input lines and a list of text reach the same result")
						}
					}
				}
			}
		}
	}
}
