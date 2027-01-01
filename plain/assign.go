package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"
)

func (e *writer) membership(lookup *ast.IndexExpr) string {
	if e.sets[e.object(lookup.X)] {
		return e.expr(lookup.X) + ".contains(" + e.ref(lookup.Index) + ")"
	}
	return e.expr(lookup.X) + ".contains_key(" + e.ref(lookup.Index) + ")"
}

func (e *writer) bind(left, right []ast.Expr) string {
	if len(left) == 1 && e.sets[e.object(left[0])] {
		return e.setBinding(e.object(left[0]))
	}
	if e.apart(left, right) {
		var lets strings.Builder
		for i := range left {
			lets.WriteString(e.bind(left[i:i+1], right[min(i, len(right)):min(i+1, len(right))]))
		}
		return lets.String()
	}
	var names, typs []string
	for _, x := range left {
		id := x.(*ast.Ident)
		if id.Name == "_" {
			names = append(names, "_")
			typs = append(typs, "_")
			continue
		}
		v := e.TypesInfo.ObjectOf(id)
		names = append(names, e.changeable(v)+e.name(v))
		typ := e.held(e.variable(id))
		if e.unsigned[v] {
			typ = "usize"
		}
		if e.view(id) {
			typ = sliceName
		}
		if e.shared(v) {
			typ = "Rc<" + typ + ">"
		}
		typs = append(typs, typ)
	}
	var values []string
	for i, x := range right {
		if item, ok := x.(*ast.IndexExpr); ok && e.borrowElement(left[i], item) {
			value := e.ref(item)
			e.borrows[e.object(left[i])] = byRef
			values = append(values, value)
		} else if e.unsigned[e.object(left[i])] {
			values = append(values, e.index(x))
		} else if e.view(left[i]) {
			values = append(values, e.newView(x))
		} else if e.byteText[e.object(left[i])] && e.ownsBytes(x) {
			values = append(values, e.expr(x)+".as_slice()")
		} else {
			values = append(values, e.value(x))
		}
	}
	if len(right) == 0 {
		for _, x := range left {
			values = append(values, e.zero(e.typ(x)))
		}
	}
	for i, x := range left {
		if e.shared(e.TypesInfo.ObjectOf(x.(*ast.Ident))) {
			values[i] = "Rc::new(" + values[i] + ")"
		}
	}
	if len(left) == 2 && names[0] == "_" && len(right) == 1 {
		if lookup, ok := right[0].(*ast.IndexExpr); ok && e.isMap(lookup.X) {
			return "let " + names[1] + " = " + e.membership(lookup) + ";\n"
		}
	}
	if len(left) == 1 && len(right) == 0 && e.scannedUntyped(e.object(left[0])) {
		return "let " + names[0] + " = " + values[0] + ";\n"
	}
	if len(right) == 1 && (len(names) > 1 || names[0] != "_") && (e.view(left[0]) || e.infers(right[0])) {
		return "let " + tuple(names) + " = " + values[0] + ";\n"
	}
	return "let " + tuple(names) + ": " + tuple(typs) + " = " + tuple(values) + ";\n"
}

func (e *writer) apart(left, right []ast.Expr) bool {
	if len(left) < 2 || len(right) != 0 && len(right) != len(left) {
		return false
	}
	declared := map[string]bool{}
	for i, x := range left {
		if i < len(right) {
			for n := range ast.Preorder(right[i]) {
				if id, ok := n.(*ast.Ident); ok && declared[id.Name] {
					return false
				}
			}
		}
		if name := x.(*ast.Ident).Name; name != "_" {
			declared[name] = true
			continue
		}
		return false
	}
	return true
}

func (e *writer) assignment(s *ast.AssignStmt) string {
	if s.Tok == token.DEFINE {
		if scan := e.scanBinding(s); scan != "" {
			return scan
		}
		return e.bind(s.Lhs, s.Rhs)
	}
	if len(s.Rhs) == 1 && e.builtin(s.Rhs[0]) == "append" {
		items := e.values(s.Rhs[0].(*ast.CallExpr).Args[1:])
		base := e.expr(s.Lhs[0])
		if e.view(s.Lhs[0]) {
			e.methods.append = true
			e.methods.growth = e.methods.growth || e.needsRoom(s)
			return base + ".append([" + strings.Join(items, ", ") + "]);\n"
		}
		if len(items) == 1 {
			return base + ".push(" + items[0] + ");\n"
		}
		return base + ".extend([" + strings.Join(items, ", ") + "]);\n"
	}
	if e.shrinks(s) {
		return e.expr(s.Lhs[0]) + ".pop().unwrap();\n"
	}
	if len(s.Lhs) == 1 {
		return e.store(s.Lhs[0], s.Tok, e.value(s.Rhs[0]), s.Rhs[0])
	}
	var pre, post strings.Builder
	var temps []string
	for _, x := range s.Lhs {
		name := e.temp("value")
		if id, ok := x.(*ast.Ident); ok && id.Name == "_" {
			name = "_"
		} else {
			place, key := e.destination(x, &pre)
			post.WriteString(put(place, key, name))
		}
		temps = append(temps, name)
	}
	fmt.Fprintf(&pre, "let %s = %s;\n", tuple(temps), tuple(e.values(s.Rhs)))
	return "{\n" + pre.String() + post.String() + "}\n"
}

func put(place, key, value string) string {
	if key != "" {
		return place + ".insert(" + key + ", " + value + ");\n"
	}
	return place + " = " + value + ";\n"
}

func (e *writer) destination(x ast.Expr, pre *strings.Builder) (string, string) {
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		return e.expr(v), ""
	case *ast.SelectorExpr:
		base, _ := e.destination(pointee(v.X), pre)
		sel := e.TypesInfo.Selections[v]
		return e.fields(base, sel.Recv(), sel.Index()), ""
	case *ast.StarExpr:
		place := e.whole(v.X)
		if inner, star := strings.CutPrefix(place, "(*"); star {
			return "*" + strings.TrimSuffix(inner, ")"), ""
		}
		return place, ""
	case *ast.IndexExpr:
		base, _ := e.destination(v.X, pre)
		if e.isMap(v.X) {
			key := e.temp("key")
			fmt.Fprintf(pre, "let %s = %s;\n", key, e.value(v.Index))
			return base, key
		}
		index := e.index(v.Index)
		if pre != nil && e.TypesInfo.Types[v.Index].Value == nil {
			name := e.temp("index")
			fmt.Fprintf(pre, "let %s = %s;\n", name, index)
			index = name
		}
		return base + "[" + index + "]", ""
	}
	panic(fmt.Sprintf("plain: unchecked assignment to %T", x))
}

func (e *writer) store(x ast.Expr, op token.Token, right string, operand ast.Expr) string {
	if id, ok := x.(*ast.Ident); ok && id.Name == "_" {
		return "let _ = " + right + ";\n"
	}
	if write := e.recordWrite(x, op, right, operand); write != "" {
		return write
	}
	if slot, ok := x.(*ast.IndexExpr); ok && e.sets[e.object(slot.X)] {
		return e.expr(slot.X) + ".insert(" + e.value(slot.Index) + ");\n"
	}
	if slot, ok := x.(*ast.IndexExpr); ok && e.isMap(slot.X) && op == token.ASSIGN && (e.object(slot.Index) != nil || e.TypesInfo.Types[slot.Index].Value != nil) && (e.object(operand) != nil || e.TypesInfo.Types[operand].Value != nil) {
		return put(e.expr(slot.X), e.value(slot.Index), right)
	}
	if grown := e.extend(x, op, operand); grown != "" {
		return grown
	}
	var pre strings.Builder
	saved := &pre
	if e.needsNoCopies(x, op, operand) {
		saved = nil
	}
	place, key := e.destination(x, saved)
	t := e.typ(x)
	if key != "" {
		t = e.typ(x.(*ast.IndexExpr).X).Underlying().(*types.Map).Elem()
	}
	if op != token.ASSIGN {
		if is(t, types.IsString) {
			right = e.ref(operand)
		}
		if key == "" && pre.Len() == 0 && op != token.QUO_ASSIGN && op != token.REM_ASSIGN && op != token.AND_NOT_ASSIGN && !is(t, types.IsString) {
			return place + " " + op.String() + " " + right + ";\n"
		}
		old := place
		if key != "" {
			copy := "copied"
			if e.needsClone(t) {
				copy = "cloned"
			}
			old += ".get(&" + key + ")." + copy + "().unwrap_or_default()"
		} else if e.needsClone(t) {
			old += ".clone()"
		}
		right = binary(token.ADD+op-token.ADD_ASSIGN, t, old, right, e.TypesInfo.Types[operand].Value)
	}
	if key != "" || pre.Len() > 0 {
		tmp := e.temp("value")
		fmt.Fprintf(&pre, "let %s = %s;\n", tmp, right)
		return "{\n" + pre.String() + put(place, key, tmp) + "}\n"
	}
	return put(place, key, right)
}

func (e *writer) needsNoCopies(x ast.Expr, op token.Token, operand ast.Expr) bool {
	if operand != nil && e.callsTheProgram(operand) && (op != token.ASSIGN || !e.ownVariables(x)) {
		return false
	}
	for {
		switch v := ast.Unparen(x).(type) {
		case *ast.SelectorExpr:
			x = v.X
			continue
		case *ast.IndexExpr:
			if e.isMap(v.X) || e.callsTheProgram(v.Index) {
				return false
			}
			x = v.X
			continue
		}
		return e.object(x) != nil
	}
}

func (e *writer) ownVariables(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		id, ok := n.(*ast.Ident)
		if !ok {
			continue
		}
		v, ok := e.TypesInfo.Uses[id].(*types.Var)
		if ok && !v.IsField() && (v.Parent() == e.Package.Types.Scope() || v.Pkg() != e.Package.Types || e.shared(v) || e.owners[v]) {
			return false
		}
	}
	return true
}

func (e *writer) callsTheProgram(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		c, ok := n.(*ast.CallExpr)
		if !ok || e.TypesInfo.Types[c.Fun].IsType() || e.builtin(c) != "" || e.used.reads[c] {
			continue
		}
		fn := e.callee(c)
		if fn == nil || fn.Pkg() == nil || fn.Pkg() == e.Package.Types || fn.Signature().Recv() != nil || e.local[fn.Pkg().Path()] != "" {
			return true
		}
		for _, arg := range c.Args {
			switch e.typ(arg).Underlying().(type) {
			case *types.Basic:
			default:
				return true
			}
		}
	}
	return false
}
