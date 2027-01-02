package plain

import (
	"go/ast"
	"go/token"
	"go/types"
)

var boolRows = types.NewSlice(types.NewSlice(types.Typ[types.Bool]))

func namedRows(t types.Type) bool {
	n, ok := t.(*types.Named)
	return ok && n.NumMethods() > 0 && n.TypeParams().Len() == 0 && types.Identical(n.Underlying(), boolRows)
}

func (l *lender) planRows() {
	for fn := range l.returns {
		if v := fn.Signature().Recv(); v != nil && namedRows(v.Type()) {
			for _, id := range l.uses[v] {
				if row, ok := l.parents[id].(*ast.IndexExpr); ok {
					if cell, ok := l.parents[row].(*ast.IndexExpr); ok && l.written(cell) {
						l.mutable[v] = true
					}
				}
			}
		}
	}
	for changed := true; changed; {
		changed = false
		for fn, returns := range l.returns {
			out := fn.Signature().Results()
			if out.Len() == 0 || !namedRows(out.At(0).Type()) || l.owning[fn] || len(returns) == 0 {
				continue
			}
			if l.freshRows(fn, returns) {
				l.owning[fn], changed = true, true
			}
		}
	}
}

func (l *lender) freshRows(fn *types.Func, returns []*ast.ReturnStmt) bool {
	info := l.info[fn.Pkg()]
	for _, back := range returns {
		if len(back.Results) == 0 {
			return false
		}
		x := back.Results[0]
		if len(back.Results) == 2 && !info.Types[back.Results[1]].IsNil() {
			if !info.Types[x].IsNil() {
				return false
			}
			continue
		}
		id, ok := x.(*ast.Ident)
		if !ok {
			return false
		}
		v, ok := info.Uses[id].(*types.Var)
		if !ok || v.Kind() != types.LocalVar || packageVariable(v) || !namedRows(v.Type()) {
			return false
		}
		for _, use := range l.uses[v] {
			if !l.written(use) {
				continue
			}
			s, ok := l.parents[use].(*ast.AssignStmt)
			if !ok || len(s.Rhs) != 1 {
				return false
			}
			c, ok := s.Rhs[0].(*ast.CallExpr)
			if !ok || builtinName(info, c) == "" && !l.owning[l.called(fn.Pkg(), c)] {
				return false
			}
		}
		if c, ok := l.starts[v].(*ast.CallExpr); ok && builtinName(info, c) == "" && !l.owning[l.called(fn.Pkg(), c)] {
			return false
		}
	}
	return true
}

func (j *judge) rowsSignature(d *ast.FuncDecl) {
	fn := j.TypesInfo.Defs[d.Name].(*types.Func)
	for v := range fn.Signature().Params().Variables() {
		if namedRows(v.Type()) {
			j.no(d, "a function takes a named list of rows")
		}
	}
	results := fn.Signature().Results()
	for i := range results.Len() {
		v := results.At(i)
		if namedRows(v.Type()) && (i != 0 || v.Name() != "" || !j.owning[fn] || results.Len() != 1 && !j.boxes.functions[fn]) {
			j.no(d, "a function may return a shared list of rows")
		}
	}
}

func (j *judge) rowsUse(x ast.Expr) bool {
	if _, ok := j.enclosing(x).(*ast.FuncLit); ok {
		return false
	}
	v, _ := j.object(x).(*types.Var)
	if v == nil {
		if name, ok := j.object(x).(*types.TypeName); ok {
			return j.TypesInfo.Defs[x.(*ast.Ident)] == name
		}
		c, ok := x.(*ast.CallExpr)
		if !ok || j.builtin(c) != "make" && !j.owning[j.callee(c)] {
			return false
		}
		s, ok := j.parents[x].(*ast.AssignStmt)
		return ok && len(s.Lhs) == 1 && types.Identical(j.TypesInfo.TypeOf(s.Lhs[0]), j.TypesInfo.TypeOf(x))
	}
	if packageVariable(v) || v.Kind() != types.LocalVar && v.Kind() != types.RecvVar {
		return false
	}
	receiver := v.Kind() == types.RecvVar
	switch p := j.parents[x].(type) {
	case *ast.Field:
		return receiver
	case *ast.ValueSpec:
		return !receiver && len(p.Values) == 0
	case *ast.AssignStmt:
		if receiver || len(p.Rhs) != 1 || p.Lhs[0] != x {
			return false
		}
		c, ok := p.Rhs[0].(*ast.CallExpr)
		if !ok {
			return false
		}
		if len(p.Lhs) == 2 {
			return p.Tok == token.DEFINE && j.TypesInfo.Defs[x.(*ast.Ident)] == v && j.boxes.functions[j.callee(c)] && j.owning[j.callee(c)]
		}
		return len(p.Lhs) == 1 && (j.builtin(c) == "make" || j.owning[j.callee(c)])
	case *ast.ReturnStmt:
		return p.Results[0] == x && j.reader.returnsWhole(x)
	case *ast.CallExpr:
		return j.builtin(p) == "len"
	case *ast.IndexExpr:
		if p.X != x {
			return false
		}
		switch next := j.parents[p].(type) {
		case *ast.CallExpr:
			return j.builtin(next) == "len"
		case *ast.IndexExpr:
			if next.X != p {
				return false
			}
			if !j.reader.written(next) {
				return true
			}
			set, ok := j.parents[next].(*ast.AssignStmt)
			return ok && receiver && len(set.Lhs) == 1 && set.Tok == token.ASSIGN && j.scalar(p.Index) && j.scalar(next.Index) && j.scalar(set.Rhs[0])
		}
	case *ast.SelectorExpr:
		c, ok := j.parents[p].(*ast.CallExpr)
		if !ok || c.Fun != p || p.X != x {
			return false
		}
		switch j.parents[c].(type) {
		case *ast.GoStmt, *ast.DeferStmt:
			return false
		}
		fn := j.callee(c)
		if !j.ownFunction(fn) || fn.Signature().Recv() == nil || receiver && j.mutable[fn.Signature().Recv()] {
			return false
		}
		for _, arg := range c.Args {
			if !j.scalar(arg) {
				return false
			}
		}
		return true
	}
	return false
}

func (j *judge) scalar(x ast.Expr) bool {
	return (j.TypesInfo.Types[x].Value != nil || j.object(x) != nil) && is(j.TypesInfo.TypeOf(x), types.IsInteger|types.IsBoolean)
}

func (e *writer) listBase(x ast.Expr, place rustExpr) rustExpr {
	if namedRows(e.typ(x)) {
		return place.field("0")
	}
	return place
}
