package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"maps"
	"slices"
)

type knownValue struct {
	number constant.Value
	parts  []knownValue
}

type knownValues struct {
	*writer
	of                map[types.Object]knownValue
	overflows, panics bool
}

func (e *writer) loweredLints(d *ast.FuncDecl) string {
	k := &knownValues{writer: e, of: map[types.Object]knownValue{}}
	for v := range e.fn.Sig.Results().Variables() {
		k.of[v] = startingValue(v.Type())
	}
	k.statement(d.Body)
	var attributes string
	if k.overflows {
		attributes += "#[warn(arithmetic_overflow)]\n"
	}
	if k.panics {
		attributes += "#[warn(unconditional_panic)]\n"
	}
	return attributes
}

func startingValue(t types.Type) knownValue {
	switch t := t.Underlying().(type) {
	case *types.Basic:
		if t.Info()&types.IsInteger != 0 {
			return knownValue{number: constant.MakeInt64(0)}
		}
	case *types.Struct:
		var parts []knownValue
		for field := range t.Fields() {
			parts = append(parts, startingValue(field.Type()))
		}
		return knownValue{parts: parts}
	case *types.Array:
		if t.Len() <= 1000 {
			return knownValue{parts: slices.Repeat([]knownValue{startingValue(t.Elem())}, int(t.Len()))}
		}
	}
	return knownValue{}
}

func (k *knownValues) statement(s ast.Stmt) {
	switch s := s.(type) {
	case nil, *ast.EmptyStmt, *ast.BranchStmt:
	case *ast.BlockStmt:
		k.statements(s.List)
	case *ast.LabeledStmt:
		k.statement(s.Stmt)
	case *ast.ExprStmt:
		if c, ok := s.X.(*ast.CallExpr); ok && k.calledAtOnce(c.Fun) {
			k.statement(c.Fun.(*ast.FuncLit).Body)
			k.forget(s)
			return
		}
		k.value(s.X)
	case *ast.DeferStmt:
		k.value(s.Call)
	case *ast.ReturnStmt:
		k.values(s.Results)
	case *ast.DeclStmt:
		k.declaration(s.Decl.(*ast.GenDecl))
	case *ast.AssignStmt:
		k.assignment(s)
	case *ast.IncDecStmt:
		op := token.ADD
		if s.Tok == token.DEC {
			op = token.SUB
		}
		k.store(s.X, k.calculated(op, s.X, k.value(s.X), knownValue{number: constant.MakeInt64(1)}))
	case *ast.IfStmt:
		k.statement(s.Init)
		k.value(s.Cond)
		k.perhaps(s, func() { k.statement(s.Body) })
		k.perhaps(s, func() { k.statement(s.Else) })
		k.forget(s)
	case *ast.ForStmt:
		k.statement(s.Init)
		k.forget(s)
		k.value(s.Cond)
		k.statement(s.Body)
		k.statement(s.Post)
		k.forget(s)
	case *ast.RangeStmt:
		k.value(s.X)
		k.forget(s)
		k.statement(s.Body)
		k.forget(s)
	case *ast.SwitchStmt:
		k.statement(s.Init)
		k.value(s.Tag)
		for _, clause := range s.Body.List {
			clause := clause.(*ast.CaseClause)
			k.values(clause.List)
			k.perhaps(s, func() { k.statements(clause.Body) })
		}
		k.forget(s)
	default:
		panic(fmt.Sprintf("plain: unchecked statement %T", s))
	}
}

func (k *knownValues) statements(list []ast.Stmt) {
	for _, s := range list {
		k.statement(s)
	}
}

func (k *knownValues) perhaps(whole ast.Stmt, branch func()) {
	before := maps.Clone(k.of)
	branch()
	k.of = before
}

func (k *knownValues) forget(changed ast.Node) {
	for n := range ast.Preorder(changed) {
		switch n := n.(type) {
		case *ast.AssignStmt:
			for _, to := range n.Lhs {
				delete(k.of, k.rootOf(to))
			}
		case *ast.IncDecStmt:
			delete(k.of, k.rootOf(n.X))
		}
	}
}

func (k *knownValues) rootOf(x ast.Expr) types.Object {
	for {
		switch place := x.(type) {
		case *ast.ParenExpr:
			x = place.X
		case *ast.SelectorExpr:
			x = place.X
		case *ast.IndexExpr:
			x = place.X
		default:
			return k.object(x)
		}
	}
}

func (k *knownValues) declaration(d *ast.GenDecl) {
	for _, spec := range d.Specs {
		v, ok := spec.(*ast.ValueSpec)
		if !ok || d.Tok != token.VAR {
			continue
		}
		values := k.values(v.Values)
		for i, name := range v.Names {
			if obj := k.TypesInfo.Defs[name]; obj != nil {
				if len(v.Values) == 0 {
					k.of[obj] = startingValue(obj.Type())
				} else if len(values) == len(v.Names) {
					k.of[obj] = values[i]
				}
			}
		}
	}
}

func (k *knownValues) assignment(s *ast.AssignStmt) {
	values := k.values(s.Rhs)
	for i, to := range s.Lhs {
		var value knownValue
		if len(values) == len(s.Lhs) {
			value = values[i]
		}
		if s.Tok != token.ASSIGN && s.Tok != token.DEFINE {
			value = k.calculated(s.Tok-token.ADD_ASSIGN+token.ADD, to, k.value(to), value)
		}
		k.store(to, value)
	}
}

func (k *knownValues) store(to ast.Expr, value knownValue) {
	switch to := to.(type) {
	case *ast.ParenExpr:
		k.store(to.X, value)
	case *ast.Ident:
		if obj := k.TypesInfo.ObjectOf(to); obj != nil {
			k.of[obj] = value
		}
	case *ast.SelectorExpr:
		if sel := k.TypesInfo.Selections[to]; sel != nil && len(sel.Index()) == 1 {
			k.storePart(to.X, sel.Index()[0], value)
		}
	case *ast.IndexExpr:
		k.value(to)
		if at, known := exactly(k.value(to.Index)); known {
			k.storePart(to.X, at, value)
		} else if _, array := k.typ(to.X).Underlying().(*types.Array); array {
			k.store(to.X, knownValue{})
		}
	}
}

func (k *knownValues) storePart(whole ast.Expr, i int, value knownValue) {
	if parts := slices.Clone(k.value(whole).parts); i >= 0 && i < len(parts) {
		parts[i] = value
		k.store(whole, knownValue{parts: parts})
	}
}

func exactly(v knownValue) (int, bool) {
	if v.number == nil {
		return 0, false
	}
	n, exact := constant.Int64Val(v.number)
	return int(n), exact
}

func (k *knownValues) values(list []ast.Expr) []knownValue {
	var values []knownValue
	for _, x := range list {
		values = append(values, k.value(x))
	}
	return values
}

func (k *knownValues) value(x ast.Expr) knownValue {
	if x == nil {
		return knownValue{}
	}
	tv := k.TypesInfo.Types[x]
	if tv.Value != nil {
		if n := constant.ToInt(tv.Value); is(tv.Type, types.IsInteger) && n.Kind() == constant.Int {
			return knownValue{number: n}
		}
		return knownValue{}
	}
	switch x := x.(type) {
	case *ast.ParenExpr:
		return k.value(x.X)
	case *ast.Ident:
		return k.of[k.TypesInfo.ObjectOf(x)]
	case *ast.SelectorExpr:
		if sel := k.TypesInfo.Selections[x]; sel != nil {
			if parts := k.value(x.X).parts; len(sel.Index()) == 1 && sel.Index()[0] < len(parts) {
				return parts[sel.Index()[0]]
			}
		}
		return knownValue{}
	case *ast.UnaryExpr:
		a := k.value(x.X)
		switch x.Op {
		case token.ADD:
			return a
		case token.SUB:
			if is(tv.Type, types.IsUnsigned) {
				return knownValue{}
			}
			return k.calculated(token.SUB, x, knownValue{number: constant.MakeInt64(0)}, a)
		case token.XOR:
			return k.calculated(token.XOR, x, knownValue{number: constant.MakeInt64(-1)}, a)
		}
		return knownValue{}
	case *ast.BinaryExpr:
		return k.calculated(x.Op, x, k.value(x.X), k.value(x.Y))
	case *ast.IndexExpr:
		parts := k.value(x.X).parts
		at, known := exactly(k.value(x.Index))
		if list, array := k.typ(x.X).Underlying().(*types.Array); array && known && (at < 0 || int64(at) >= list.Len()) {
			k.panics = true
		}
		if known && at >= 0 && at < len(parts) {
			return parts[at]
		}
		return knownValue{}
	case *ast.CompositeLit:
		return k.composite(x)
	case *ast.CallExpr:
		values := k.values(x.Args)
		if k.TypesInfo.Types[x.Fun].IsType() && len(values) == 1 && values[0].number != nil && is(tv.Type, types.IsInteger) {
			return knownValue{number: wrapped(values[0].number, tv.Type)}
		}
		return knownValue{}
	}
	for n := range ast.Preorder(x) {
		if part, ok := n.(ast.Expr); ok && part != x && k.parents[part] == x {
			k.value(part)
		}
	}
	return knownValue{}
}

func (k *knownValues) composite(x *ast.CompositeLit) knownValue {
	whole := startingValue(k.typ(x))
	next := 0
	for _, element := range x.Elts {
		value := element
		if pair, ok := element.(*ast.KeyValueExpr); ok {
			value = pair.Value
			if field, ok := pair.Key.(*ast.Ident); ok {
				if s, ok := k.typ(x).Underlying().(*types.Struct); ok {
					next = slices.Index(slices.Collect(s.Fields()), k.TypesInfo.ObjectOf(field).(*types.Var))
				}
			}
			if at, known := exactly(k.value(pair.Key)); known {
				next = at
			}
		}
		if v := k.value(value); next >= 0 && next < len(whole.parts) {
			whole.parts[next] = v
		}
		next++
	}
	return whole
}

func (k *knownValues) calculated(op token.Token, at ast.Expr, a, b knownValue) knownValue {
	t := k.typ(at)
	operands := []ast.Expr{at}
	if binary, ok := at.(*ast.BinaryExpr); ok && binary.Op == op {
		t = k.typ(binary.X)
		operands = []ast.Expr{binary.X, binary.Y}
	}
	if !is(t, types.IsInteger) {
		return knownValue{}
	}
	divides := op == token.QUO || op == token.REM
	if divides && b.number != nil && constant.Sign(b.number) == 0 {
		k.panics = k.panics || is(t, types.IsUnsigned)
		return knownValue{}
	}
	if a.number == nil || b.number == nil {
		return knownValue{}
	}
	var n constant.Value
	switch op {
	case token.ADD, token.SUB, token.MUL, token.REM, token.AND, token.OR, token.XOR, token.AND_NOT:
		n = constant.BinaryOp(a.number, op, b.number)
	case token.QUO:
		n = constant.BinaryOp(a.number, token.QUO_ASSIGN, b.number)
	case token.SHL, token.SHR:
		places, _ := constant.Uint64Val(b.number)
		n = constant.Shift(a.number, op, uint(places))
	default:
		return knownValue{}
	}
	if op == token.ADD || op == token.SUB || op == token.MUL {
		counts := slices.ContainsFunc(operands, func(x ast.Expr) bool { return k.unsigned[k.object(x)] })
		k.overflows = k.overflows || !fits(n, t) || counts && constant.Sign(n) < 0
	}
	return knownValue{number: wrapped(n, t)}
}

func wrapped(n constant.Value, t types.Type) constant.Value {
	b, ok := t.Underlying().(*types.Basic)
	if !ok || fits(n, t) {
		return n
	}
	whole := constant.Shift(constant.MakeInt64(1), token.SHL, uint(widthOf(b)))
	n = constant.BinaryOp(n, token.AND, constant.BinaryOp(whole, token.SUB, constant.MakeInt64(1)))
	if !fits(n, t) {
		n = constant.BinaryOp(n, token.SUB, whole)
	}
	return n
}
