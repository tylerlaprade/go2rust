package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (e *writer) sum(x *ast.BinaryExpr) string {
	if parts := e.parts(x); e.numbered(parts) {
		return e.format(parts)
	}
	var terms []ast.Expr
	var left ast.Expr = x
	for {
		add, ok := ast.Unparen(left).(*ast.BinaryExpr)
		if !ok || add.Op != token.ADD || e.TypesInfo.Types[left].Value != nil {
			break
		}
		terms = append(terms, add.Y)
		left = add.X
	}
	var result strings.Builder
	result.WriteByte('(')
	if e.mayMove(left, x) {
		result.WriteString(e.expr(left))
	} else {
		result.WriteString(e.value(left))
	}
	for _, term := range slices.Backward(terms) {
		result.WriteString(" + ")
		result.WriteString(e.ref(term))
	}
	result.WriteByte(')')
	return result.String()
}

func (e *writer) mayMove(left ast.Expr, sum *ast.BinaryExpr) bool {
	if !left.Pos().IsValid() || e.borrowed(left) != owned || e.TypesInfo.Types[left].Value != nil || e.fn == nil {
		return false
	}
	set, ok := e.parents[sum].(*ast.AssignStmt)
	if !ok || len(set.Lhs) != 1 || (set.Tok != token.ASSIGN && set.Tok != token.DEFINE) {
		return false
	}
	var field types.Object
	base := ast.Unparen(left)
	if s, ok := base.(*ast.SelectorExpr); ok {
		sel := e.TypesInfo.Selections[s]
		if sel == nil || sel.Kind() != types.FieldVal || len(sel.Index()) != 1 {
			return false
		}
		field = sel.Obj()
		base = ast.Unparen(s.X)
	}
	v, ok := e.object(base).(*types.Var)
	if !ok || e.owners[v] || e.borrows[v] != owned || v.Parent() == e.Package.Types.Scope() || e.captures(sum, v) {
		return false
	}
	if v == e.fn.Sig.Recv() || slices.ContainsFunc(e.fn.Results, func(r *types.Var) bool { return r == v }) {
		return false
	}
	replacing := e.object(set.Lhs[0]) == v
	if !replacing {
		for node := ast.Node(set); node != nil; node = e.parents[node] {
			switch node.(type) {
			case *ast.ForStmt, *ast.RangeStmt:
				return false
			}
		}
	}
	for n := range ast.Preorder(e.fn.Node) {
		id, ok := n.(*ast.Ident)
		if !ok || id == base || e.TypesInfo.Uses[id] != v || replacing && (id.Pos() < sum.Pos() || id.Pos() >= sum.End()) || !replacing && id.Pos() < base.Pos() {
			continue
		}
		if field != nil {
			if s, ok := e.parents[id].(*ast.SelectorExpr); ok {
				sel := e.TypesInfo.Selections[s]
				if sel != nil && sel.Kind() == types.FieldVal && len(sel.Index()) == 1 && sel.Obj() != field {
					continue
				}
			}
		}
		return false
	}
	return true
}

func (e *writer) emptyComparison(x *ast.BinaryExpr) string {
	if x.Op != token.EQL && x.Op != token.NEQ {
		return ""
	}
	other := x.X
	k := e.TypesInfo.Types[x.Y].Value
	if k == nil {
		other = x.Y
		k = e.TypesInfo.Types[x.X].Value
	}
	if k == nil || constant.StringVal(k) != "" {
		return ""
	}
	neg := ""
	if x.Op == token.NEQ {
		neg = "!"
	}
	return neg + e.expr(other) + ".is_empty()"
}

func (e *writer) infers(x ast.Expr) bool {
	if is(e.typ(x), types.IsString|types.IsBoolean) || e.pointer(e.typ(x)) {
		return true
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.BinaryExpr:
		return e.TypesInfo.Types[x].Value == nil
	case *ast.CompositeLit:
		_, ok := e.typ(x).Underlying().(*types.Struct)
		return ok
	case *ast.CallExpr:
		return e.TypesInfo.Types[v].Value == nil && e.builtin(v) != "make"
	case *ast.Ident:
		return !e.TypesInfo.Types[v].IsNil() && e.TypesInfo.Types[v].Value == nil
	}
	return false
}

func (e *writer) fieldReadsOnly(t types.Type) bool {
	if e.fn == nil {
		return false
	}
	for n := range ast.Preorder(e.fn.Node) {
		x, ok := n.(ast.Expr)
		if !ok || e.typ(x) == nil || !types.Identical(t, e.typ(x)) {
			continue
		}
		if e.TypesInfo.Types[x].IsType() {
			if _, ok := e.parents[x].(*ast.CompositeLit); !ok {
				return false
			}
			continue
		}
		if id, ok := x.(*ast.Ident); ok && e.TypesInfo.Defs[id] != nil {
			continue
		}
		if _, ok := x.(*ast.CompositeLit); ok {
			if _, ok := e.parents[x].(*ast.AssignStmt); !ok {
				return false
			}
			continue
		}
		s, ok := e.parents[x].(*ast.SelectorExpr)
		if !ok || s.X != x || e.TypesInfo.Selections[s] == nil || e.TypesInfo.Selections[s].Kind() != types.FieldVal {
			return false
		}
	}
	return true
}

func (e *writer) parts(x ast.Expr) []ast.Expr {
	x = ast.Unparen(x)
	if add, ok := x.(*ast.BinaryExpr); ok && add.Op == token.ADD && e.TypesInfo.Types[x].Value == nil {
		return append(e.parts(add.X), e.parts(add.Y)...)
	}
	return []ast.Expr{x}
}

func (e *writer) number(x ast.Expr) ast.Expr {
	if c, ok := ast.Unparen(x).(*ast.CallExpr); ok && e.functionName(c) == "strconv.Itoa" {
		return c.Args[0]
	}
	return nil
}

func (e *writer) numbered(parts []ast.Expr) bool {
	numbers, calls, places := 0, false, false
	for _, part := range parts {
		if _, unnamed := types.Unalias(e.typ(part)).(*types.Basic); !unnamed || e.byteValue(part) {
			return false
		}
		if n := e.number(part); n != nil {
			numbers++
			part = n
		}
		calls = calls || e.callsFunction(part)
		places = places || e.TypesInfo.Types[part].Value == nil && e.object(part) == nil && !e.callsFunction(part)
	}
	return len(parts) > 1 && numbers > 0 && !(calls && places)
}

func (e *writer) callsFunction(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		if c, ok := n.(*ast.CallExpr); ok && e.builtin(c) == "" && !e.TypesInfo.Types[c.Fun].IsType() && e.TypesInfo.Types[c].Value == nil {
			return true
		}
	}
	return false
}

func (e *writer) format(parts []ast.Expr) string {
	var d display
	for _, part := range parts {
		d.show(e, part, "{}")
	}
	return d.write("format")
}

func (e *writer) extend(x ast.Expr, op token.Token, operand ast.Expr) string {
	if op != token.ADD_ASSIGN && op != token.ASSIGN || !is(e.typ(x), types.IsString) || e.borrowed(x) != owned || e.byteValue(x) || e.byteValue(operand) {
		return ""
	}
	var field types.Object
	base := ast.Unparen(x)
	switch place := base.(type) {
	case *ast.SelectorExpr:
		field, base = e.TypesInfo.Uses[place.Sel], ast.Unparen(place.X)
	case *ast.IndexExpr:
		base = ast.Unparen(place.X)
		if e.isMap(base) || op != token.ADD_ASSIGN {
			return ""
		}
	}
	v, ok := e.object(base).(*types.Var)
	if !ok || e.owners[v] {
		return ""
	}
	parts := e.parts(operand)
	if op == token.ASSIGN {
		if len(parts) == 1 || !e.samePlace(x, parts[0]) {
			return ""
		}
		parts = parts[1:]
	}
	_, element := ast.Unparen(x).(*ast.IndexExpr)
	for _, part := range parts {
		if element && e.TypesInfo.Types[part].Value == nil && e.object(part) == nil || e.mentions(part, v, field) {
			return ""
		}
	}
	place := e.expr(x)
	switch {
	case len(parts) == 1:
		return place + " += " + e.ref(parts[0]) + ";\n"
	case e.numbered(parts):
		return place + " += &" + e.format(parts) + ";\n"
	case op == token.ASSIGN:
		return ""
	case ast.Unparen(x) == base && !e.captures(x, v):
		for _, part := range parts {
			place += " + " + e.ref(part)
		}
		return e.expr(x) + " = " + place + ";\n"
	}
	return place + " += " + e.ref(operand) + ";\n"
}

func (e *writer) samePlace(a, b ast.Expr) bool {
	a, b = ast.Unparen(a), ast.Unparen(b)
	if s, ok := a.(*ast.SelectorExpr); ok {
		other, ok := b.(*ast.SelectorExpr)
		return ok && e.TypesInfo.Uses[s.Sel] == e.TypesInfo.Uses[other.Sel] && e.samePlace(s.X, other.X)
	}
	return e.object(a) != nil && e.object(a) == e.object(b)
}

func (e *writer) mentions(x ast.Expr, v *types.Var, except types.Object) bool {
	apart := map[ast.Expr]bool{}
	for n := range ast.Preorder(x) {
		if s, ok := n.(*ast.SelectorExpr); ok && except != nil && !e.callsFunction(x) {
			sel := e.TypesInfo.Selections[s]
			apart[s.X] = sel != nil && sel.Kind() == types.FieldVal && len(sel.Index()) == 1 && sel.Obj() != except
		}
		if id, ok := n.(*ast.Ident); ok && e.TypesInfo.Uses[id] == v && !apart[id] {
			return true
		}
	}
	return false
}
