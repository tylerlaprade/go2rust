package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

func (j *judge) hiddenByRust(fn *types.Func) bool {
	name := unmarked(j.rustName(fn))
	return name == "into" || name == "try_into" || j.mutable[fn.Signature().Recv()] && slices.Contains([]string{"clone", "to_owned", "eq", "ne"}, name)
}
func (l *lender) lendValues(judges []*judge) {
	l.lent, l.fixed = map[*types.Var]bool{}, map[*types.Func]bool{}
	of := map[*types.Package]*judge{}
	for _, j := range judges {
		of[j.Types] = j
	}
	for fn := range l.returns {
		j, sig := of[fn.Pkg()], fn.Signature()
		if recv := sig.Recv(); recv != nil && j.mayLend(recv) && !j.hiddenByRust(fn) {
			l.lent[recv] = true
		}
		for v := range sig.Params().Variables() {
			if j.mayLend(v) {
				l.lent[v] = true
			}
		}
		if results := sig.Results(); results.Len() == 1 && results.At(0).Name() == "" && plainText(results.At(0).Type()) {
			l.fixed[fn] = true
		}
	}
	for l.strike(l.lent, func(v *types.Var, id *ast.Ident) bool { return l.onlyLooks(of[v.Pkg()], id) }) {
	}
	for changed := true; changed; {
		changed = false
		for fn := range l.fixed {
			if len(l.returns[fn]) == 0 || slices.ContainsFunc(l.returns[fn], func(back *ast.ReturnStmt) bool {
				x := back.Results[0]
				return of[fn.Pkg()].TypesInfo.Types[x].Value == nil && !of[fn.Pkg()].givesFixedText(x)
			}) {
				delete(l.fixed, fn)
				changed = true
			}
		}
	}
}

func (l *lender) onlyLooks(j *judge, id *ast.Ident) bool {
	r := l.follow(j.Types, id)
	switch {
	case r.lost || r.pointer:
		return false
	case r.method != nil:
		recv := r.method.Signature().Recv()
		if !r.called {
			return false
		}
		if _, pointer := recv.Type().Underlying().(*types.Pointer); pointer {
			return l.borrowing[recv] && !l.mutable[recv]
		}
		return r.part || l.lent[recv]
	case r.address:
		return l.borrowing[r.to] && !l.mutable[r.to]
	}
	if l.written(r.place) {
		return false
	}
	whole := !r.part && !plainText(j.TypesInfo.TypeOf(r.place))
	switch p := l.parents[r.place].(type) {
	case *ast.AssignStmt:
		return r.part || p.Tok == token.ADD_ASSIGN
	case *ast.SliceExpr:
		return false
	case *ast.UnaryExpr:
		return true
	case *ast.BinaryExpr, *ast.SwitchStmt, *ast.CaseClause, *ast.RangeStmt:
		return !whole
	case *ast.IndexExpr:
		return r.part || !l.written(l.outer(p))
	case *ast.CallExpr:
		if r.part {
			return true
		}
		if name := j.builtin(p); name != "" {
			return name == "len" || name == "delete"
		}
		if r.to != nil {
			return l.lent[r.to]
		}
		return !whole && slices.Contains([]string{"fmt.Print", "fmt.Println", "fmt.Printf", "fmt.Sprintf", "strings.Contains", "strings.HasPrefix", "strings.HasSuffix", "strings.TrimSpace", "strings.ToUpper", "strconv.Atoi"}, j.functionName(p)) || !whole && slices.Contains(writesText, j.functionName(p))
	}
	return r.part
}

func (j *judge) givesFixedText(x ast.Expr) bool {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	return ok && j.fixed[j.callee(c)]
}

func (j *judge) parameter(c *ast.CallExpr, x ast.Expr) *types.Var {
	fn := j.callee(c)
	if fn == nil || fn.Pkg() == nil || fn.Pkg() != j.Types && j.local[fn.Pkg().Path()] == "" {
		return nil
	}
	return parameterOf(j.TypesInfo, fn, c, x)
}

func plainText(t types.Type) bool {
	basic, ok := types.Unalias(t).(*types.Basic)
	return ok && basic.Info()&types.IsString != 0
}

func (j *judge) mayLend(v *types.Var) bool {
	if j.byteText[v] || j.data[v] || j.raw[v] {
		return false
	}
	switch v.Type().Underlying().(type) {
	case *types.Basic:
		return plainText(v.Type())
	case *types.Struct, *types.Array:
		return j.needsClone(v.Type()) && !j.record(v.Type()) && !j.hasCells(v.Type()) && sharesNothing(v.Type())
	}
	return false
}

func sharesNothing(t types.Type) bool {
	switch t := t.Underlying().(type) {
	case *types.Basic:
		return true
	case *types.Array:
		return sharesNothing(t.Elem())
	case *types.Struct:
		for f := range t.Fields() {
			if !sharesNothing(f.Type()) {
				return false
			}
		}
		return true
	}
	return false
}

func (e *writer) lentAs(v *types.Var) borrow {
	if plainText(v.Type()) {
		return textLiteral
	}
	return byRef
}

func (e *writer) lentType(v *types.Var) string {
	if plainText(v.Type()) {
		return "&str"
	}
	return "&" + e.rust(v.Type())
}

func (e *writer) lend(c *ast.CallExpr, x ast.Expr) string {
	if e.changesDuring(c, x) {
		return "&" + e.value(x)
	}
	return e.ref(x)
}

func (e *writer) changesDuring(c *ast.CallExpr, x ast.Expr) bool {
	if e.TypesInfo.Types[x].Value != nil {
		return false
	}
	changes := func(place ast.Expr) bool { return e.overlap(place, pointee(x)) }
	if slices.ContainsFunc(e.changedPlaces(c), changes) {
		return true
	}
	others := c.Args
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && e.TypesInfo.Selections[s] != nil {
		others = append([]ast.Expr{s.X}, others...)
	}
	for _, other := range others {
		if other == x {
			continue
		}
		if slices.ContainsFunc(e.changesWithin(other), changes) {
			return true
		}
		for n := range ast.Preorder(other) {
			if call, ok := n.(*ast.CallExpr); ok && e.callsFunction(call) && e.mayChange(call) {
				return true
			}
		}
	}
	return false
}

func (e *writer) mayChange(c *ast.CallExpr) bool {
	given := c.Args
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && e.TypesInfo.Selections[s] != nil {
		given = append([]ast.Expr{s.X}, given...)
	}
	return slices.ContainsFunc(given, func(x ast.Expr) bool {
		if t := e.typ(x); e.TypesInfo.Types[x].IsType() || e.lentPointer(t) || sharesNothing(t) {
			return false
		}
		v := e.parameter(c, x)
		return v == nil || !e.loans[v]
	})
}

func (e *writer) receiverOf(c *ast.CallExpr, x ast.Expr) string {
	fn, place := e.callee(c), pointee(x)
	recv := fn.Signature().Recv()
	if e.lendsShared(recv) {
		return e.base(x)
	}
	if e.sharedPointer(e.typ(x)) && !e.sharedPointer(recv.Type()) {
		if e.lent[recv] || !e.needsClone(recv.Type()) {
			return e.base(x)
		}
		return e.cloned(recv.Type(), "(*"+e.base(x)+")", "&*"+e.base(x))
	}
	if e.sharedPointer(recv.Type()) && !e.sharedPointer(e.typ(x)) {
		return e.base(x) + ".clone()"
	}
	if e.takesPointer(fn) || e.lent[recv] && !e.changesDuring(c, x) {
		return e.expr(place)
	}
	if t := e.typ(x); e.lentPointer(t) {
		if record := pointedRecord(t); e.needsClone(record) {
			ref := e.expr(place)
			if !e.holdsReference(place) {
				ref = "&" + ref
			}
			return e.cloned(record, e.expr(place), ref)
		}
		return e.expr(place)
	}
	return e.value(x)
}
