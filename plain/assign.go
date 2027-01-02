package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (e *writer) membership(lookup *ast.IndexExpr) string {
	if e.sets[e.object(lookup.X)] {
		return e.expr(lookup.X).method("contains", e.ref(lookup.Index)).code
	}
	return e.expr(lookup.X).method("contains_key", e.ref(lookup.Index)).code
}

func (e *writer) bind(left, right []ast.Expr) string {
	if len(left) == 1 && e.sets[e.object(left[0])] {
		return e.setBinding(e.object(left[0]))
	}
	if len(left) == 1 && e.boxes.held[e.object(left[0])] {
		return "let " + e.name(e.object(left[0])) + " = " + e.expr(right[0]).code + ";\n"
	}
	if e.apart(left, right) {
		var lets strings.Builder
		for i := range left {
			lets.WriteString(e.bind(left[i:i+1], right[min(i, len(right)):min(i+1, len(right))]))
		}
		return lets.String()
	}
	if line := e.bindLine(left, right); line != "" {
		return line
	}
	var names, typs []string
	var replaced strings.Builder
	for _, x := range left {
		id := x.(*ast.Ident)
		if id.Name == "_" {
			names = append(names, "_")
			typs = append(typs, "_")
			continue
		}
		v := e.TypesInfo.ObjectOf(id)
		if e.keepsItsPlace(id) {
			name := e.temp("value", "result", "saved")
			names = append(names, name)
			typs = append(typs, e.held(e.variable(id)))
			if e.replacesShared(id) {
				replaced.WriteString(e.store(id, token.ASSIGN, atom(name), nil))
			} else {
				replaced.WriteString(put(e.name(v), "", name))
			}
			continue
		}
		names = append(names, e.changeable(v)+e.name(v))
		typ := e.held(e.variable(id))
		if e.byteText[v] {
			typ = "Vec<u8>"
			e.ownedBytes[v] = true
		}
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
		} else {
			values = append(values, e.value(x).code)
		}
	}
	if len(right) == 0 {
		for _, x := range left {
			values = append(values, e.zero(e.typ(x)))
		}
	}
	for i, x := range left {
		if e.shared(e.TypesInfo.Defs[x.(*ast.Ident)]) {
			values[i] = e.newShared(values[i])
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
		return "let " + tuple(names) + " = " + values[0] + ";\n" + replaced.String()
	}
	return "let " + tuple(names) + ": " + tuple(typs) + " = " + tuple(values) + ";\n" + replaced.String()
}

func (e *writer) plainLocals(places []ast.Expr) bool {
	named := false
	for _, x := range places {
		if isBlank(x) {
			continue
		}
		id, ok := x.(*ast.Ident)
		if !ok {
			return false
		}
		v := e.variable(id)
		if v == nil || packageVariable(v) || e.shared(v) || e.expr(id).code != e.name(v) {
			return false
		}
		named = true
	}
	return named
}

func (e *writer) replacesShared(x ast.Expr) bool {
	id, ok := ast.Unparen(x).(*ast.Ident)
	return ok && e.shared(e.TypesInfo.Uses[id])
}

func (e *writer) keepsItsPlace(x ast.Expr) bool {
	id, ok := ast.Unparen(x).(*ast.Ident)
	if !ok {
		return false
	}
	v, ok := e.TypesInfo.Uses[id].(*types.Var)
	return ok && (v.Kind() == types.RecvVar || e.shared(v))
}

func (e *writer) apart(left, right []ast.Expr) bool {
	if len(left) < 2 || len(right) != 0 && len(right) != len(left) || slices.ContainsFunc(left, e.keepsItsPlace) {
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
	if len(s.Rhs) == 1 && e.functionName(s.Rhs[0]) == makeCommand {
		return e.expr(s.Rhs[0]).code + ";\n"
	}
	if s.Tok == token.DEFINE {
		if len(s.Rhs) == 1 && e.functionName(s.Rhs[0]) == "math/big.NewInt" {
			return "let " + e.name(e.object(s.Lhs[0])) + ": i64 = " + e.expr(s.Rhs[0].(*ast.CallExpr).Args[0]).code + ";\n"
		}
		if scan := e.scanBinding(s); scan != "" {
			return scan
		}
		if cursor := e.startsCursor(s); cursor != "" {
			return cursor
		}
		return e.bind(s.Lhs, s.Rhs)
	}
	if len(s.Rhs) == 1 && e.builtin(s.Rhs[0]) == "append" {
		var items []string
		for _, item := range s.Rhs[0].(*ast.CallExpr).Args[1:] {
			if e.lineLists[e.object(s.Lhs[0])] {
				items = append(items, e.ownLine(item))
			} else {
				items = append(items, e.value(item).code)
			}
		}
		base := e.listBase(s.Lhs[0], e.expr(s.Lhs[0])).code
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
	if len(s.Lhs) == 1 && e.byteText[e.object(s.Lhs[0])] {
		return e.storeLine(s)
	}
	if e.shrinks(s) {
		return e.expr(s.Lhs[0]).method("pop").method("unwrap").code + ";\n"
	}
	if len(s.Lhs) == 1 {
		return e.store(s.Lhs[0], s.Tok, e.value(s.Rhs[0]), s.Rhs[0])
	}
	if e.plainLocals(s.Lhs) {
		names := make([]string, len(s.Lhs))
		for i, x := range s.Lhs {
			names[i] = "_"
			if !isBlank(x) {
				names[i] = e.expr(x).code
			}
		}
		return tuple(names) + " = " + tuple(e.values(s.Rhs)) + ";\n"
	}
	var targets, post strings.Builder
	var temps []string
	for _, x := range s.Lhs {
		if isBlank(x) {
			temps = append(temps, "_")
			continue
		}
		name := e.temp("value", "result", "saved")
		if e.replacesShared(x) {
			post.WriteString(e.store(x, token.ASSIGN, atom(name), nil))
		} else {
			place, key := e.destination(x, &targets)
			post.WriteString(put(place.code, key, name))
		}
		temps = append(temps, name)
	}
	values := "let " + tuple(temps) + " = " + tuple(e.values(s.Rhs)) + ";\n"
	if slices.ContainsFunc(s.Rhs, e.callsTheProgram) {
		return "{\n" + values + targets.String() + post.String() + "}\n"
	}
	return "{\n" + targets.String() + values + post.String() + "}\n"
}

func put(place, key, value string) string {
	if key != "" {
		return place + ".insert(" + key + ", " + value + ");\n"
	}
	return place + " = " + value + ";\n"
}

func (e *writer) destination(x ast.Expr, pre *strings.Builder) (rustExpr, string) {
	if held := e.early[ast.Unparen(x)]; held.code != "" {
		return held, ""
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		return e.expr(v), ""
	case *ast.SelectorExpr:
		if at := e.locks.through[v]; at != nil {
			return atom(e.lockName(at)).prefix("*"), ""
		}
		place := pointee(v.X)
		var base rustExpr
		if at := e.slotAt(place); at != nil {
			base = atom(e.slotMut(at))
		} else if e.locked(place) {
			base = e.expr(place)
		} else {
			base, _ = e.destination(place, pre)
		}
		sel := e.TypesInfo.Selections[v]
		return atom(e.fields(base.postfix(), sel.Recv(), sel.Index())), ""
	case *ast.StarExpr:
		if at := e.slotAt(v.X); at != nil {
			return atom(e.slotMut(at)).prefix("*"), ""
		}
		place := e.whole(v.X)
		if e.lentWhole(v) && e.holding(v).form == reference {
			return place.prefix("*"), ""
		}
		return place, ""
	case *ast.IndexExpr:
		var base rustExpr
		if e.lentWhole(v.X) || e.locked(v.X) {
			base = e.expr(v.X)
		} else {
			base, _ = e.destination(v.X, pre)
		}
		if e.isMap(v.X) {
			key := e.temp("key", "lookup")
			fmt.Fprintf(pre, "let %s = %s;\n", key, e.value(v.Index).code)
			return base, key
		}
		index := e.index(v.Index)
		if pre != nil && e.TypesInfo.Types[v.Index].Value == nil {
			name := e.temp("index", "position")
			fmt.Fprintf(pre, "let %s = %s;\n", name, index)
			index = name
		}
		return e.listBase(v.X, base).at(index), ""
	}
	panic(fmt.Sprintf("plain: unchecked assignment to %T", x))
}

func directUpdate(op token.Token, t types.Type) bool {
	return op != token.QUO_ASSIGN && op != token.REM_ASSIGN && op != token.AND_NOT_ASSIGN && !is(t, types.IsString)
}

func (e *writer) store(x ast.Expr, op token.Token, right rustExpr, operand ast.Expr) string {
	if id, ok := x.(*ast.Ident); ok && id.Name == "_" {
		return "let _ = " + right.code + ";\n"
	}
	if slot := e.slotAt(x); (slot == nil || e.throughMap(slot.X) || len(e.changesWithin(operand)) > 0) && e.valueFirst(x, op, operand) {
		name := e.temp("value", "result", "saved")
		defer e.keep(operand, atom(name))()
		return "{\nlet " + name + " = " + right.code + ";\n" + e.store(x, op, atom(name), operand) + "}\n"
	}
	if write := e.recordWrite(x, op, right, operand); write != "" {
		return write
	}
	if slot, ok := x.(*ast.IndexExpr); ok && e.sets[e.object(slot.X)] {
		return e.expr(slot.X).method("insert", e.value(slot.Index).code).code + ";\n"
	}
	if slot, ok := x.(*ast.IndexExpr); ok && e.isMap(slot.X) && op == token.ASSIGN && (e.kept(operand) != "" || (e.object(slot.Index) != nil || e.TypesInfo.Types[slot.Index].Value != nil) && (e.object(operand) != nil || e.TypesInfo.Types[operand].Value != nil)) {
		return put(e.expr(slot.X).code, e.value(slot.Index).code, right.code)
	}
	if slot := e.slotAt(x); slot != nil && !e.throughMap(slot.X) && len(e.changesWithin(operand)) == 0 {
		return put(e.expr(slot.X).code, e.value(slot.Index).code, right.code)
	}
	if grown := e.extendSlot(x, op, operand); grown != "" {
		return grown
	}
	if grown := e.extend(x, op, operand); grown != "" {
		return grown
	}
	var pre strings.Builder
	saved := &pre
	if e.needsNoCopies(x, op) {
		saved = nil
	}
	place, key := e.destination(x, saved)
	t := e.typ(x)
	if key != "" {
		t = e.typ(x.(*ast.IndexExpr).X).Underlying().(*types.Map).Elem()
	}
	if op != token.ASSIGN {
		if is(t, types.IsString) {
			right = atom(e.ref(operand))
		}
		if e.locked(x) && op == token.ADD_ASSIGN && !e.readsLocked(operand) {
			return place.code + " += " + right.code + ";\n"
		}
		if key == "" && pre.Len() == 0 && directUpdate(op, t) {
			return place.code + " " + op.String() + " " + right.code + ";\n"
		}
		old := place
		if key == "" && e.inSlot(x) != nil {
			old = e.expr(x)
		}
		if key != "" {
			copy := "copied"
			if e.needsClone(t) {
				copy = "cloned"
			}
			old = old.method("get", "&"+key).method(copy).method("unwrap_or_default")
		} else if e.needsClone(t) {
			if e.locked(x) {
				old = e.expr(x)
			}
			old = old.method("clone")
		}
		right = binary(token.ADD+op-token.ADD_ASSIGN, t, old, right, e.TypesInfo.Types[operand].Value)
	}
	if op == token.ASSIGN && e.kept(operand) != "" {
		return pre.String() + put(place.code, key, right.code)
	}
	if key != "" || pre.Len() > 0 {
		tmp := e.temp("value", "result", "saved")
		fmt.Fprintf(&pre, "let %s = %s;\n", tmp, right.code)
		return "{\n" + pre.String() + put(place.code, key, tmp) + "}\n"
	}
	return put(place.code, key, right.code)
}

func (e *writer) valueFirst(x ast.Expr, op token.Token, operand ast.Expr) bool {
	if operand == nil || e.kept(operand) != "" || !e.callsTheProgram(operand) {
		return false
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.IndexExpr:
		if e.isMap(v.X) {
			return !e.sets[e.object(v.X)]
		}
		if e.view(v.X) {
			return op != token.ASSIGN || e.TypesInfo.Types[v.Index].Value == nil
		}
	case *ast.SelectorExpr:
		if e.cellField(v) != nil || e.projectedField(v) != nil {
			return op != token.ASSIGN || !e.stays(v.X)
		}
	case *ast.StarExpr:
		if !e.lentPointer(e.typ(v.X)) {
			return true
		}
	case *ast.Ident:
		if e.shared(e.object(v)) {
			return false
		}
	}
	if op == token.ASSIGN {
		return false
	}
	if is(e.typ(x), types.IsString) {
		return e.extend(x, op, operand) == ""
	}
	return op == token.QUO_ASSIGN || op == token.REM_ASSIGN || op == token.AND_NOT_ASSIGN
}

func (e *writer) stays(x ast.Expr) bool {
	v, ok := e.object(x).(*types.Var)
	if !ok || v.Parent() == e.Package.Types.Scope() || e.optional(x) {
		return false
	}
	return e.sharedPointer(v.Type()) || e.record(v.Type()) || !e.lentPointer(v.Type()) && e.hasCells(v.Type())
}

func (e *writer) needsNoCopies(x ast.Expr, op token.Token) bool {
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
		return op == token.ASSIGN || e.object(x) != nil
	}
}

func (j *judge) callsTheProgram(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		c, ok := n.(*ast.CallExpr)
		if !ok || j.TypesInfo.Types[c.Fun].IsType() || j.builtin(c) != "" || j.used.reads[c] {
			continue
		}
		fn := j.callee(c)
		if fn == nil || fn.Pkg() == nil || fn.Pkg() == j.Types || fn.Signature().Recv() != nil || j.local[fn.Pkg().Path()] != "" {
			return true
		}
		for _, arg := range c.Args {
			switch j.TypesInfo.TypeOf(arg).Underlying().(type) {
			case *types.Basic:
			default:
				return true
			}
		}
	}
	return false
}
