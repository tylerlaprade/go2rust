package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

type lead struct {
	info   *types.Info
	x      ast.Expr
	result int
	to     *types.Var
}

type sources map[*types.Var]bool

func (s *sharing) pointsInside(v *types.Var) bool { return v != nil && s.form(v) == borrowedForm }

func (l *lender) traceLeads(s *sharing) {
	s.leadsInto = map[*types.Var]sources{}
	for changed := true; changed; {
		changed = false
		for _, one := range s.leads {
			if !s.pointsInside(one.to) || isParameter(one.to) {
				continue
			}
			into := s.leadsInto[one.to]
			if into == nil {
				into = sources{}
				s.leadsInto[one.to] = into
			}
			for v := range (&sharer{l, s, one.info}).sourcesOf(one.x, one.result) {
				if !into[v] {
					into[v], changed = true, true
				}
			}
		}
	}
}

func isParameter(v *types.Var) bool {
	return v.Kind() == types.ParamVar || v.Kind() == types.RecvVar
}

func (s *sharer) sourcesOf(x ast.Expr, result int) sources {
	x = ast.Unparen(x)
	if s.info.Types[x].IsNil() {
		return nil
	}
	if at := s.place(x); at != nil {
		return s.sourcesBehind(at)
	}
	switch v := x.(type) {
	case *ast.UnaryExpr:
		return s.sourcesBehind(s.rootVariable(v.X))
	case *ast.CallExpr:
		if builtinName(s.info, v) != "" {
			return nil
		}
		fn := s.declared(v)
		if fn == nil {
			return sources{nil: true}
		}
		all := sources{}
		for inner := range s.leadsInto[fn.Signature().Results().At(result)] {
			for v := range s.sourcesAtCall(v, fn, inner) {
				all[v] = true
			}
		}
		return all
	case *ast.CompositeLit:
		return nil
	}
	return sources{nil: true}
}

func (s *sharer) sourcesAtCall(c *ast.CallExpr, fn *types.Func, inner *types.Var) sources {
	sig := fn.Signature()
	if inner != nil && inner == sig.Recv() {
		return s.sourcesBehind(s.rootVariable(c.Fun.(*ast.SelectorExpr).X))
	}
	for i := range sig.Params().Len() {
		if sig.Params().At(i) == inner && i < len(c.Args) {
			if address, ok := ast.Unparen(c.Args[i]).(*ast.UnaryExpr); ok {
				return s.sourcesBehind(s.rootVariable(address.X))
			}
			return s.sourcesBehind(s.rootVariable(c.Args[i]))
		}
	}
	return sources{nil: true}
}

func (s *sharer) sourcesBehind(v *types.Var) sources {
	if v != nil && s.holdsPointers(v.Type()) && s.pointsInside(v) && !isParameter(v) {
		return s.leadsInto[v]
	}
	return sources{v: true}
}

func (s *sharer) rootVariable(x ast.Expr) *types.Var {
	for {
		switch v := ast.Unparen(x).(type) {
		case *ast.Ident:
			obj, _ := s.info.ObjectOf(v).(*types.Var)
			return obj
		case *ast.SelectorExpr:
			x = v.X
		case *ast.IndexExpr:
			x = v.X
		case *ast.StarExpr:
			x = v.X
		case *ast.UnaryExpr:
			if v.Op != token.AND {
				return nil
			}
			x = v.X
		default:
			return nil
		}
	}
}

func (j *judge) checkInside() {
	for id, obj := range j.TypesInfo.Defs {
		if v, ok := obj.(*types.Var); ok && !v.IsField() && !isParameter(v) && j.leadsToInside(v) {
			j.keepsSources(id, j.leadsInto[v])
		}
	}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.CallExpr:
				if fn := j.sharer().declared(v); fn != nil {
					for i := range fn.Signature().Results().Len() {
						if j.leadsToInside(fn.Signature().Results().At(i)) {
							j.keepsSources(v, j.sharer().sourcesOf(v, i))
						}
					}
				}
			case *ast.FuncDecl:
				fn := j.TypesInfo.Defs[v.Name].(*types.Func)
				for result := range fn.Signature().Results().Variables() {
					if j.leadsToInside(result) && !j.lendsFromOne(fn, j.leadsInto[result]) {
						j.no(v.Type.Results, "a function returns the address of something inside a record it wasn't lent, or was lent several")
					}
				}
			}
		}
	}
}

func (j *judge) leadsToInside(v *types.Var) bool {
	t := v.Type()
	if list := borrowedList(t); list != nil {
		t = list.Elem()
	}
	return j.sharedPointer(t) && j.pointsInside(v)
}

func (j *judge) lendsFromOne(fn *types.Func, from sources) bool {
	sig := fn.Signature()
	for v := range from {
		if v == nil || !isParameter(v) || !j.lentPointer(v.Type()) && !j.lendsShared(v) || j.reader.mutable[v] && !j.sharedPointer(v.Type()) {
			return false
		}
		if sig.Recv() != nil && v != sig.Recv() {
			return false
		}
	}
	if sig.Recv() != nil {
		return true
	}
	lent := 0
	for v := range sig.Params().Variables() {
		switch t := v.Type().Underlying().(type) {
		case *types.Basic:
			if t.Info()&types.IsString != 0 {
				lent++
			}
		default:
			lent++
		}
	}
	return lent == 1
}

func (j *judge) keepsSources(at ast.Node, from sources) {
	start, end := j.reachOf(at)
	for v := range from {
		if v == nil || !j.holdsStill(v) {
			j.no(at, "a pointer leads into something no rule follows")
			continue
		}
		if !isParameter(v) && !v.Parent().Contains(at.Pos()) {
			j.no(at, "a pointer outlives the record it leads into")
		}
		for _, id := range j.reader.uses[v] {
			if id.Pos() >= start && id.Pos() < end && j.changesSource(id) {
				j.no(id, "a record is changed while a pointer to something inside it is kept")
			}
		}
	}
}

func (j *judge) holdsStill(v *types.Var) bool {
	if v.IsField() || v.Parent() == v.Pkg().Scope() {
		return false
	}
	t := v.Type()
	if p, ok := types.Unalias(t).(*types.Pointer); ok {
		return j.reader.recordPointer(p)
	}
	_, record := t.Underlying().(*types.Struct)
	return record && !j.rangedOver(v)
}

func (j *judge) rangedOver(v *types.Var) bool {
	for id, obj := range j.TypesInfo.Defs {
		if obj == v {
			_, ranged := j.reader.parents[id].(*ast.RangeStmt)
			return ranged
		}
	}
	return false
}

func (j *judge) reachOf(at ast.Node) (start, end token.Pos) {
	for n := at; ; n = j.reader.parents[n] {
		var list []ast.Stmt
		switch block := j.reader.parents[n].(type) {
		case *ast.BlockStmt:
			list = block.List
		case *ast.CaseClause:
			list = block.Body
		case nil:
			return at.Pos(), at.End()
		}
		s, ok := n.(ast.Stmt)
		if !ok || !slices.Contains(list, s) {
			continue
		}
		switch s.(type) {
		case *ast.AssignStmt, *ast.DeclStmt:
			if _, name := at.(*ast.Ident); name {
				return s.Pos(), list[len(list)-1].End()
			}
		}
		return s.Pos(), s.End()
	}
}

func (j *judge) changesSource(id *ast.Ident) bool {
	l := j.reader
	if l.written(l.outer(id)) {
		return true
	}
	r := l.follow(j.Types, id)
	changedBy := func(v *types.Var) bool { return v != nil && !j.sharedPointer(v.Type()) && l.mutable[v] }
	switch {
	case r.lost:
		return true
	case r.method != nil:
		return changedBy(r.method.Signature().Recv())
	case r.to != nil:
		return changedBy(r.to)
	}
	return l.written(r.place) && j.cellField(r.place) == nil
}

func (e *writer) refers(x ast.Expr) bool {
	if !e.sharedPointer(e.typ(x)) {
		return false
	}
	s := e.sharer()
	if c, ok := ast.Unparen(x).(*ast.CallExpr); ok {
		fn := s.declared(c)
		return fn != nil && fn.Signature().Results().Len() == 1 && e.pointsInside(fn.Signature().Results().At(0))
	}
	v := s.place(x)
	return v != nil && !v.IsField() && (e.lendsShared(v) || e.pointsInside(v))
}

func (e *writer) lendsList(x ast.Expr) bool {
	s := e.sharer()
	if c, ok := ast.Unparen(x).(*ast.CallExpr); ok {
		fn := s.declared(c)
		return fn != nil && fn.Signature().Results().Len() == 1 && e.leadsToInside(fn.Signature().Results().At(0))
	}
	v := s.place(x)
	return v != nil && e.leadsToInside(v)
}

func (e *writer) eachReference(loop *ast.RangeStmt, s string) (string, rangeForm) {
	if _, call := ast.Unparen(loop.X).(*ast.CallExpr); call {
		return s, rangeCollection
	}
	v := e.variable(loop.X)
	if v != nil && !isParameter(v) && len(e.reader.uses[v]) == 1 && e.declaredBeside(v, loop) {
		return s, rangeCollection
	}
	return s, rangeCopied
}

func (e *writer) declaredBeside(v *types.Var, s ast.Stmt) bool {
	block, ok := e.reader.parents[s].(*ast.BlockStmt)
	if !ok {
		return false
	}
	for _, one := range block.List {
		if set, ok := one.(*ast.AssignStmt); ok && set.Tok == token.DEFINE {
			if slices.ContainsFunc(set.Lhs, func(x ast.Expr) bool { return e.TypesInfo.Defs[x.(*ast.Ident)] == types.Object(v) }) {
				return true
			}
		}
	}
	return false
}
