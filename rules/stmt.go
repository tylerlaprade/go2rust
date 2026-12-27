package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"

	"go2rust/facts"
)

// ---- Statements (translation_rules.md 3).

func (e *Emitter) stmtList(list []ast.Stmt) string {
	// A list that holds a goto's label runs as a loop over its parts
	// (3.10).
	for _, s := range list {
		if t := e.facts.Targets[s]; t != nil && t.Label != "" {
			if _, ok := s.(*ast.LabeledStmt); ok {
				return e.gotoList(list, t.Label)
			}
		}
	}
	var b strings.Builder
	for _, s := range list {
		b.WriteString(e.stmt(s))
	}
	return b.String() + e.localTypeTables(list)
}

func (e *Emitter) localTypeTables(list []ast.Stmt) string {
	var b strings.Builder
	for _, s := range list {
		if d := localTypeDecl(s); d != nil {
			_, tables := e.genDecl(d.Decl.(*ast.GenDecl))
			b.WriteString(tables)
		}
	}
	return b.String()
}

func (e *Emitter) stmt(s ast.Stmt) string {
	return e.marked(s, e.stmtText(s))
}

// marked is a statement's text with the marks of its comments and
// position.
func (e *Emitter) marked(s ast.Stmt, text string) string {
	if text == "" {
		return ""
	}
	return commentMark(s.Pos()) + posMark(s.Pos()) + text + trailingMark(s.Pos(), s.End())
}

func (e *Emitter) blockBody(b *ast.BlockStmt) string {
	return e.stmtList(b.List) + commentMark(b.Rbrace)
}

func (e *Emitter) clauseBody(clause token.Pos, body []ast.Stmt) string {
	return commentMark(clause) + e.stmtList(body)
}

func (e *Emitter) stmtText(s ast.Stmt) string {
	switch s := s.(type) {
	case *ast.BlockStmt:
		return "{\n" + e.blockBody(s) + "}\n"
	case *ast.ExprStmt:
		return e.expr(s.X) + ";\n"
	case *ast.DeclStmt:
		return e.declStmt(s)
	case *ast.AssignStmt:
		return e.assign(s)
	case *ast.IncDecStmt:
		return e.incDec(s)
	case *ast.ReturnStmt:
		return e.returnStmt(s)
	case *ast.IfStmt:
		return e.ifStmt(s)
	case *ast.ForStmt:
		return e.forStmt(s)
	case *ast.RangeStmt:
		return e.rangeStmt(s)
	case *ast.SwitchStmt:
		return e.switchStmt(s)
	case *ast.TypeSwitchStmt:
		return e.typeSwitch(s)
	case *ast.BranchStmt:
		return e.branch(s)
	case *ast.LabeledStmt:
		// The label is on the loop or switch it names (facts.Targets).
		return e.stmt(s.Stmt)
	case *ast.DeferStmt:
		return e.deferStmt(s)
	case *ast.GoStmt:
		return e.goStmt(s)
	case *ast.SendStmt:
		chPre, chVal := e.recvOperand(s.Chan)
		ct := core(e.typeOf(s.Chan)).(*types.Chan)
		v := e.convert(s.Value, ct.Elem())
		return block(chPre, e.under(chVal, e.typeOf(s.Chan))+".send("+v+")") + ";\n"
	case *ast.SelectStmt:
		return e.selectStmt(s)
	case *ast.EmptyStmt:
		return ""
	}
	return unsupported("statement", s) + ";\n"
}

// ---- Declarations (3.1).

func (e *Emitter) declStmt(s *ast.DeclStmt) string {
	g := s.Decl.(*ast.GenDecl)
	var b strings.Builder
	for _, spec := range g.Specs {
		switch sp := spec.(type) {
		case *ast.ValueSpec:
			if g.Tok == token.CONST {
				// A local constant is written as its value where it is
				// used: a Rust const item would be visible in its whole
				// block, before the Go constant's scope begins.
				continue
			}
			b.WriteString(posMark(sp.Pos()) + e.varSpec(sp))
		case *ast.TypeSpec:
			decl, _ := e.typeSpec(sp)
			b.WriteString(decl)
		}
	}
	return b.String()
}

// varSpec declares local variables, with values or zero.
func (e *Emitter) varSpec(sp *ast.ValueSpec) string {
	var b strings.Builder
	vars := make([]*types.Var, len(sp.Names))
	for i, n := range sp.Names {
		vars[i], _ = e.facts.Types.Defs[n].(*types.Var)
	}
	switch {
	case len(sp.Values) == 0:
		for _, v := range vars {
			if v == nil {
				continue
			}
			b.WriteString(e.declareVar(v, e.zeroValue(v.Type())))
		}
	case len(sp.Values) == 1 && len(sp.Names) > 1:
		b.WriteString(e.declareFromTuple(sp.Names, sp.Values[0]))
	case len(sp.Names) == 1:
		if isBlank(sp.Names[0]) && e.readsThroughAPointer(sp.Values[0]) {
			b.WriteString(e.discard(sp.Values[0]))
		} else if vars[0] != nil {
			b.WriteString(e.declareVar(vars[0], e.convert(sp.Values[0], vars[0].Type())))
		} else {
			fmt.Fprintf(&b, "let _ = %s;\n", e.expr(sp.Values[0]))
		}
	default:
		// All values first, in order, then the variables.
		var tmps []string
		for i, x := range sp.Values {
			if isBlank(sp.Names[i]) && e.readsThroughAPointer(x) {
				b.WriteString(e.discard(x))
				tmps = append(tmps, "")
				continue
			}
			t := e.fresh("v")
			var target types.Type
			if vars[i] != nil {
				target = vars[i].Type()
			}
			fmt.Fprintf(&b, "let %s = %s;\n", t, e.convert(x, target))
			tmps = append(tmps, t)
		}
		for i, v := range vars {
			if v == nil || tmps[i] == "" {
				continue
			}
			b.WriteString(e.declareVar(v, tmps[i]))
		}
	}
	return b.String()
}

// declareFromTuple declares variables from one multi-valued expression.
func (e *Emitter) declareFromTuple(names []*ast.Ident, x ast.Expr) string {
	var b strings.Builder
	// New plain variables of the tuple's own types take its values where
	// they are declared: let (mut v, mut ok): (T, bool) = …;
	var pats, ts []string
	for i, n := range names {
		if n.Name == "_" {
			pats, ts = append(pats, "_"), append(ts, "_")
			continue
		}
		v, ok := e.facts.Types.Defs[n].(*types.Var)
		if !ok || e.facts.ShapeOf(v) == facts.Shared || !types.Identical(v.Type(), e.tupleElemType(x, i)) {
			pats = nil
			break
		}
		pats, ts = append(pats, "mut "+e.localName(v)), append(ts, e.rustType(v.Type()))
	}
	if pats != nil {
		fmt.Fprintf(&b, "let (%s): (%s) = %s;\n", strings.Join(pats, ", "), strings.Join(ts, ", "), e.tupleExpr(x, len(names)))
		return b.String()
	}
	tmps := make([]string, len(names))
	for i := range names {
		tmps[i] = e.fresh("v")
	}
	fmt.Fprintf(&b, "let (%s) = %s;\n", strings.Join(tmps, ", "), e.tupleExpr(x, len(names)))
	for i, n := range names {
		v, ok := e.facts.Types.Defs[n].(*types.Var)
		if !ok {
			// := redeclaring an existing variable assigns it.
			if u, ok := e.facts.Types.Uses[n].(*types.Var); ok {
				b.WriteString(e.writeVar(u, e.convertValue(tmps[i], e.tupleElemType(x, i), u.Type())) + ";\n")
			}
			continue
		}
		b.WriteString(e.declareVar(v, e.convertValue(tmps[i], e.tupleElemType(x, i), v.Type())))
	}
	return b.String()
}

// tupleExpr is a multi-valued expression as a Rust tuple: a call, or a
// comma-ok form.
func (e *Emitter) tupleExpr(x ast.Expr, n int) string {
	switch y := unparen(x).(type) {
	case *ast.IndexExpr:
		mt := core(e.typeOf(y.X)).(*types.Map)
		k := e.convert(y.Index, mt.Key())
		mPre, mVal := e.recvOperandBefore(y.X, k)
		return block(mPre, placed(exprPos(y), fmt.Sprintf("%s.get_ok(&%s)", e.under(mVal, e.typeOf(y.X)), k)))
	case *ast.TypeAssertExpr:
		return placed(exprPos(y), e.typeAssertOk(y))
	case *ast.UnaryExpr:
		if y.Op == token.ARROW {
			return placed(exprPos(y), e.under(e.expr(y.X), e.typeOf(y.X))+".recv_ok()")
		}
	}
	return e.expr(x)
}

// tupleElemType is the type of element i of a multi-valued expression.
func (e *Emitter) tupleElemType(x ast.Expr, i int) types.Type {
	if tup, ok := e.typeOf(x).(*types.Tuple); ok {
		return tup.At(i).Type()
	}
	if i == 0 {
		return e.typeOf(x)
	}
	return types.Typ[types.Bool]
}

// ---- Assignment (3.3).

func (e *Emitter) assign(s *ast.AssignStmt) string {
	if s.Tok == token.DEFINE {
		return e.define(s)
	}
	if s.Tok != token.ASSIGN {
		return e.opAssign(s)
	}
	if len(s.Rhs) == 1 && len(s.Lhs) > 1 {
		// a, b = f(): every place's operands, then the tuple, then each
		// store, in order (Go's two phases).
		var b strings.Builder
		b.WriteString("{\n")
		stores := e.placeStores(&b, s.Lhs)
		tmps := make([]string, len(s.Lhs))
		for i := range s.Lhs {
			tmps[i] = e.fresh("v")
		}
		fmt.Fprintf(&b, "let (%s) = %s;\n", strings.Join(tmps, ", "), e.tupleExpr(s.Rhs[0], len(s.Lhs)))
		for i, st := range stores {
			if st[0] == "" {
				continue
			}
			b.WriteString(st[0] + e.convertValue(tmps[i], e.tupleElemType(s.Rhs[0], i), e.typeOf(s.Lhs[i])) + st[1])
		}
		b.WriteString("}\n")
		return b.String()
	}
	if len(s.Lhs) == 1 {
		l := s.Lhs[0]
		if isBlank(l) {
			return e.discard(s.Rhs[0])
		}
		// The place's operands, then the value, then the store (Go's
		// two phases).
		if m, ok := e.mapIndex(l); ok {
			moPre, moVal := e.recvOperand(m.X)
			mt := core(e.typeOf(m.X)).(*types.Map)
			kPre, kv := e.mapKey(m)
			v := e.convert(s.Rhs[0], mt.Elem())
			return block(append(moPre, kPre...), placed(m.Lbrack, fmt.Sprintf("%s.insert(%s, %s)", e.under(moVal, e.typeOf(m.X)), kv, v))) + ";\n"
		}
		pPre, pRoot, pPath := e.placeOf(l)
		if grow, ok := e.appendInPlace(l, s.Rhs[0]); ok && len(pPre) == 0 && pRoot != "" {
			return e.addrAt(l, pRoot, pPath) + grow + ";\n"
		}
		v := e.convert(s.Rhs[0], e.typeOf(l))
		if len(pPre) == 0 {
			return e.writeAt(l, pRoot, pPath, v) + ";\n"
		}
		t := e.tmpName("value")
		return "{ " + strings.Join(pPre, " ") + " let " + t + " = " + v + "; " + e.writeAt(l, pRoot, pPath, t) + "; }\n"
	}
	// a, b = x, y: every place's operands first, then every value, then
	// every store, in order.
	var b strings.Builder
	b.WriteString("{\n")
	stores := e.placeStores(&b, s.Lhs)
	var vals []string
	for i, r := range s.Rhs {
		if isBlank(s.Lhs[i]) && e.readsThroughAPointer(r) {
			b.WriteString(e.discard(r))
			vals = append(vals, "")
			continue
		}
		t := e.fresh("v")
		var lt types.Type
		if !isBlank(s.Lhs[i]) {
			lt = e.typeOf(s.Lhs[i])
		}
		fmt.Fprintf(&b, "let %s = %s;\n", t, e.convert(r, lt))
		vals = append(vals, t)
	}
	for i, st := range stores {
		if st[0] == "" {
			continue
		}
		b.WriteString(st[0] + vals[i] + st[1])
	}
	b.WriteString("}\n")
	return b.String()
}

// placeStores evaluates the operands of the places an assignment stores
// to, in order, writing them to b, and returns each store as the Rust
// before and after its value; blank places get none. A map key is read
// now, into a variable unless it is one already: a variable the
// assignment stores to first would otherwise be read with its new value.
func (e *Emitter) placeStores(b *strings.Builder, lhs []ast.Expr) [][2]string {
	var stores [][2]string
	for _, l := range lhs {
		if isBlank(l) {
			stores = append(stores, [2]string{})
			continue
		}
		if m, ok := e.mapIndex(l); ok {
			mPre, mVal := e.operand(m.X)
			kPre, kv := e.mapKey(m)
			if isSimple(kv) {
				k := e.fresh("k")
				kPre = append(kPre, fmt.Sprintf("let %s = %s;", k, kv))
				kv = k
			}
			for _, st := range append(mPre, kPre...) {
				b.WriteString(st + "\n")
			}
			stores = append(stores, aroundValue(placed(m.Lbrack, e.under(mVal, e.typeOf(m.X))+".insert("+kv+", "+valueHere+")")))
			continue
		}
		pre, root, path := e.placeOf(l)
		for _, st := range pre {
			b.WriteString(st + "\n")
		}
		stores = append(stores, aroundValue(e.writeAt(l, root, path, valueHere)))
	}
	return stores
}

const valueHere = "\x00"

func aroundValue(store string) [2]string {
	before, after, _ := strings.Cut(store, valueHere)
	return [2]string{before, after + ";\n"}
}

// mapIndex reports m[k] with m a map: an assignment inserts.
func (e *Emitter) mapIndex(l ast.Expr) (*ast.IndexExpr, bool) {
	ix, ok := unparen(l).(*ast.IndexExpr)
	if !ok {
		return nil, false
	}
	_, isMap := core(e.typeOf(ix.X)).(*types.Map)
	return ix, isMap
}

func (e *Emitter) discard(x ast.Expr) string {
	if !e.readsThroughAPointer(x) {
		return "let _ = " + e.expr(x) + ";\n"
	}
	operands, probe, checks := e.probe(x)
	statements := strings.Join(append(append(operands, probe), checks...), "\n") + "\n"
	if len(operands) == 0 {
		return statements
	}
	return "{\n" + statements + "}\n"
}

func (e *Emitter) probe(x ast.Expr) (operands []string, probe string, checks []string) {
	switch x := unparen(x).(type) {
	case *ast.SelectorExpr:
		field := e.facts.Types.Selections[x]
		if !field.Indirect() {
			return e.probe(x.X)
		}
		operands, pointer, _ := e.fieldPlace(x.X, field.Index())
		return operands, probeAt(e.accessPos(x), pointer), nil
	case *ast.IndexExpr:
		t := e.typeOf(x.X)
		if p, ok := core(t).(*types.Pointer); ok {
			operands, probe = e.probePointer(x.X, exprPos(x))
			t = p.Elem()
		} else {
			operands, probe, checks = e.probe(x.X)
		}
		if e.facts.Types.Types[x.Index].Value != nil {
			return operands, probe, checks
		}
		before, index := e.operand(x.Index)
		check := fmt.Sprintf("let _ = %s;", indexAt(x, e.asIndex(index, x.Index), core(t).(*types.Array)))
		return append(operands, before...), probe, append(checks, check)
	case *ast.StarExpr:
		operands, probe = e.probePointer(x.X, exprPos(x))
		return operands, probe, nil
	}
	return nil, unsupported("discarded read", x) + ";", nil
}

func (e *Emitter) probePointer(x ast.Expr, at token.Pos) (operands []string, probe string) {
	operands, pointer := e.recvOperand(x)
	return operands, probeAt(at, e.under(pointer, e.typeOf(x)))
}

func probeAt(at token.Pos, pointer string) string {
	return placed(at, pointer+".probe()") + ";"
}

func (e *Emitter) readsThroughAPointer(x ast.Expr) bool {
	switch x := unparen(x).(type) {
	case *ast.StarExpr:
		return true
	case *ast.SelectorExpr:
		field := e.facts.Types.Selections[x]
		return field != nil && field.Kind() == types.FieldVal && (field.Indirect() || e.readsThroughAPointer(x.X))
	case *ast.IndexExpr:
		_, isArray := core(e.typeOf(x.X)).(*types.Array)
		return isPointer(e.typeOf(x.X)) || isArray && e.readsThroughAPointer(x.X)
	}
	return false
}

func isBlank(x ast.Expr) bool {
	id, ok := x.(*ast.Ident)
	return ok && id.Name == "_"
}

// store writes a computed value to a place expression.
// mapKey is the key of a map element being stored: converted to the
// map's key type (nil as its zero) and held in a temporary, which a
// compound assignment reads and then stores with.
func (e *Emitter) mapKey(m *ast.IndexExpr) ([]string, string) {
	kt := core(e.typeOf(m.X)).(*types.Map).Key()
	kv := e.convert(m.Index, kt)
	if isSimple(kv) {
		return nil, kv
	}
	t := e.fresh("k")
	return []string{fmt.Sprintf("let %s = %s;", t, kv)}, t
}

func (e *Emitter) store(l ast.Expr, value string) string {
	if isBlank(l) {
		return "let _ = " + value + ";\n"
	}
	if m, ok := e.mapIndex(l); ok {
		moPre, moVal := e.recvOperand(m.X)
		kPre, kv := e.mapKey(m)
		return block(append(moPre, kPre...), placed(m.Lbrack, fmt.Sprintf("%s.insert(%s, %s)", e.under(moVal, e.typeOf(m.X)), kv, value))) + ";\n"
	}
	pPre, pRoot, pPath := e.placeOf(l)
	return block(pPre, e.writeAt(l, pRoot, pPath, value)) + ";\n"
}

// define is :=, declaring the new names and assigning the old ones.
func (e *Emitter) define(s *ast.AssignStmt) string {
	names := make([]*ast.Ident, len(s.Lhs))
	for i, l := range s.Lhs {
		names[i] = l.(*ast.Ident)
	}
	if len(s.Rhs) == 1 && len(s.Lhs) > 1 {
		return e.declareFromTuple(names, s.Rhs[0])
	}
	var b strings.Builder
	var tmps []string
	single := len(s.Lhs) == 1
	for i, r := range s.Rhs {
		if !single && isBlank(names[i]) && e.readsThroughAPointer(r) {
			b.WriteString(e.discard(r))
			tmps = append(tmps, "")
			continue
		}
		var target types.Type
		if v, ok := e.facts.Types.ObjectOf(names[i]).(*types.Var); ok {
			target = v.Type()
		}
		val := e.convert(r, target)
		if single {
			tmps = append(tmps, val)
			continue
		}
		t := e.fresh("v")
		fmt.Fprintf(&b, "let %s = %s;\n", t, val)
		tmps = append(tmps, t)
	}
	for i, n := range names {
		if n.Name == "_" {
			if single {
				fmt.Fprintf(&b, "let _ = %s;\n", tmps[i])
			}
			continue
		}
		if v, ok := e.facts.Types.Defs[n].(*types.Var); ok {
			b.WriteString(e.declareVar(v, tmps[i]))
		} else if v, ok := e.facts.Types.Uses[n].(*types.Var); ok {
			b.WriteString(e.writeVar(v, tmps[i]) + ";\n")
		}
	}
	return b.String()
}

func (e *Emitter) appendInPlace(place, value ast.Expr) (string, bool) {
	call, ok := ast.Unparen(value).(*ast.CallExpr)
	if !ok || len(call.Args) < 2 || !e.samePlace(place, call.Args[0]) {
		return "", false
	}
	name, ok := ast.Unparen(call.Fun).(*ast.Ident)
	if !ok || e.facts.Types.Uses[name] != types.Universe.Lookup("append") {
		return "", false
	}
	for _, x := range call.Args[1:] {
		if _, variable := ast.Unparen(x).(*ast.Ident); !variable && e.facts.Types.Types[x].Value == nil {
			return "", false
		}
	}
	slice, ok := types.Unalias(e.typeOf(place)).(*types.Slice)
	if !ok {
		return "", false
	}
	if call.Ellipsis.IsValid() {
		more := e.expr(call.Args[1])
		if !isSimple(more) {
			return "", false
		}
		switch t := types.Unalias(e.typeOf(call.Args[1])).(type) {
		case *types.Slice:
			return ".append_slice(&" + more + ")", true
		case *types.Basic:
			return ".append_str(" + more + ")", isString(t)
		}
		return "", false
	}
	var elements []string
	for _, x := range call.Args[1:] {
		v := e.convert(x, slice.Elem())
		if !isSimple(v) {
			return "", false
		}
		elements = append(elements, v)
	}
	return ".append(&[" + strings.Join(elements, ", ") + "])", true
}

func (e *Emitter) samePlace(x, y ast.Expr) bool {
	switch x := ast.Unparen(x).(type) {
	case *ast.Ident:
		y, ok := ast.Unparen(y).(*ast.Ident)
		return ok && e.facts.Types.ObjectOf(x) == e.facts.Types.ObjectOf(y)
	case *ast.SelectorExpr:
		y, ok := ast.Unparen(y).(*ast.SelectorExpr)
		if !ok || e.facts.Types.ObjectOf(x.Sel) != e.facts.Types.ObjectOf(y.Sel) {
			return false
		}
		return e.facts.Types.Selections[x] == nil || e.samePlace(x.X, y.X)
	case *ast.StarExpr:
		y, ok := ast.Unparen(y).(*ast.StarExpr)
		return ok && e.samePlace(x.X, y.X)
	}
	return false
}

// opAssign is x op= y: the place's operands once, then the new value.
func (e *Emitter) opAssign(s *ast.AssignStmt) string {
	op := map[token.Token]token.Token{
		token.ADD_ASSIGN: token.ADD, token.SUB_ASSIGN: token.SUB, token.MUL_ASSIGN: token.MUL,
		token.QUO_ASSIGN: token.QUO, token.REM_ASSIGN: token.REM, token.AND_ASSIGN: token.AND,
		token.OR_ASSIGN: token.OR, token.XOR_ASSIGN: token.XOR, token.SHL_ASSIGN: token.SHL,
		token.SHR_ASSIGN: token.SHR, token.AND_NOT_ASSIGN: token.AND_NOT,
	}[s.Tok]
	l := s.Lhs[0]
	lt := e.typeOf(l)
	rhs, rt := e.expr(s.Rhs[0]), e.typeOf(s.Rhs[0])
	if op == token.SHL || op == token.SHR {
		rhs, rt = e.shiftCount(s.Rhs[0])
	}
	if m, ok := e.mapIndex(l); ok {
		return e.updateMapEntry(m, op, rhs, lt, rt)
	}
	pPre, pRoot, pPath := e.placeOf(l)
	nv := e.applyOp(op, e.readAt(l, pRoot, pPath, lt), rhs, lt, rt)
	return e.updatePlace(l, pPre, pRoot, pPath, nv)
}

func (e *Emitter) updateMapEntry(m *ast.IndexExpr, op token.Token, rhs string, lt, rt types.Type) string {
	moPre, moVal := e.recvOperand(m.X)
	kPre, kv := e.mapKey(m)
	mv := e.under(moVal, e.typeOf(m.X))
	pre := append(moPre, kPre...)
	if op == token.QUO || op == token.REM {
		tv := e.tmpName("value")
		nv := e.applyOp(op, placed(m.Lbrack, fmt.Sprintf("%s.get(&%s)", mv, kv)), rhs, lt, rt)
		return block(pre, fmt.Sprintf("{ let %s = %s; %s }", tv, nv, placed(m.Lbrack, fmt.Sprintf("%s.insert(%s, %s)", mv, kv, tv)))) + ";\n"
	}
	if !isSimple(rhs) {
		by := e.tmpName("by")
		pre = append(pre, fmt.Sprintf("let %s = %s;", by, rhs))
		rhs = by
	}
	old := e.tmpName("old")
	return block(pre, placed(m.Lbrack, fmt.Sprintf("%s.update(%s, |%s| %s)", mv, kv, old, e.applyOp(op, old, rhs, lt, rt)))) + ";\n"
}

// updatePlace writes a place's new value computed from its old one: a
// plain variable's path takes it directly, x = (x + 1); through a
// pointer the value is computed first, outside the write.
func (e *Emitter) updatePlace(place ast.Expr, pre []string, root, path, nv string) string {
	if root == "" && len(pre) == 0 {
		return e.writeAt(place, root, path, nv) + ";\n"
	}
	if root == "" {
		return "{ " + strings.Join(pre, " ") + " " + e.writeAt(place, root, path, nv) + "; }\n"
	}
	tv := e.tmpName("value")
	return "{ " + strings.Join(pre, " ") + " let " + tv + " = " + nv + "; " + e.writeAt(place, root, path, tv) + "; }\n"
}

// applyOp is the arithmetic of op= and ++, as the binary rule writes it.
func (e *Emitter) applyOp(op token.Token, l, r string, lt, rt types.Type) string {
	lu, ru := e.under(l, lt), e.under(r, rt)
	var v string
	switch op {
	case token.QUO, token.REM:
		v = divide(op, lu, ru)
	case token.SHL:
		v = fmt.Sprintf("go_shl(%s, %s)", lu, ru)
	case token.SHR:
		v = fmt.Sprintf("go_shr(%s, %s)", lu, ru)
	case token.AND_NOT:
		v = fmt.Sprintf("(%s & !%s)", lu, ru)
	default:
		v = fmt.Sprintf("(%s %s %s)", lu, op, ru)
	}
	return e.wrap(v, lt)
}

// incDec is x++ and x--.
func (e *Emitter) incDec(s *ast.IncDecStmt) string {
	op := token.ADD
	if s.Tok == token.DEC {
		op = token.SUB
	}
	t := e.typeOf(s.X)
	one := e.constValue(constant.MakeInt64(1), core(t))
	if b, ok := core(t).(*types.Basic); ok && b.Info()&types.IsFloat != 0 {
		one = e.constValue(constant.MakeFloat64(1), core(t))
	}
	if m, ok := e.mapIndex(s.X); ok {
		return e.updateMapEntry(m, op, one, t, core(t))
	}
	pPre, pRoot, pPath := e.placeOf(s.X)
	nv := e.applyOp(op, e.readAt(s.X, pRoot, pPath, t), one, t, core(t))
	return e.updatePlace(s.X, pPre, pRoot, pPath, nv)
}

// ---- return (3.11).

func (e *Emitter) returnStmt(s *ast.ReturnStmt) string {
	fn := e.fn
	if _, ok := fn.Node.(*ast.RangeStmt); ok {
		return e.rangeReturn(s)
	}
	results := fn.Sig.Results()
	if fn.HasDefer {
		// Results are variables; return assigns them and leaves the
		// defer scope, which then runs the deferred calls.
		vars := e.resultVars(fn)
		values := e.resultValues(s, results, vars)
		if values == "" {
			return "return;\n"
		}
		return "{\n" + values + "return;\n}\n"
	}
	if len(s.Results) == 0 {
		if fn.Results != nil {
			return "return " + e.namedResultsValue(fn) + ";\n"
		}
		return "return;\n"
	}
	if len(s.Results) == 1 && results.Len() > 1 {
		// return f(): each of f's results converted to the result type
		// that receives it, as an assignment converts.
		tup := e.typeOf(s.Results[0]).(*types.Tuple)
		same := true
		for i := 0; i < tup.Len(); i++ {
			same = same && types.Identical(tup.At(i).Type(), results.At(i).Type())
		}
		if same {
			return "return " + e.expr(s.Results[0]) + ";\n"
		}
		tmps := make([]string, tup.Len())
		vals := make([]string, tup.Len())
		for i := range tmps {
			tmps[i] = e.fresh("r")
			vals[i] = e.convertValue(tmps[i], tup.At(i).Type(), results.At(i).Type())
		}
		return fmt.Sprintf("{\nlet (%s) = %s;\nreturn (%s);\n}\n", strings.Join(tmps, ", "), e.expr(s.Results[0]), strings.Join(vals, ", "))
	}
	var vals []string
	for i, r := range s.Results {
		vals = append(vals, e.convert(r, results.At(i).Type()))
	}
	if len(vals) == 1 {
		return "return " + vals[0] + ";\n"
	}
	return "return (" + strings.Join(vals, ", ") + ");\n"
}

// rangeReturn is a return in the body of a range over a function: the
// values go to the function's result variables, which the iterator may
// read and change before the function returns. The yield function returns
// false, and the code after the range returns the values (rangeExitMatch).
func (e *Emitter) rangeReturn(s *ast.ReturnStmt) string {
	values := e.resultValues(s, e.fn.Sig.Results(), e.resultVars(e.fn))
	return fmt.Sprintf("{\n%s%s.store(\"return\");\nreturn %s.stop();\n}\n", values, rangeExit, rangeState)
}

// resultValues stores a return statement's values in the result
// variables of the function it returns from.
func (e *Emitter) resultValues(s *ast.ReturnStmt, results *types.Tuple, vars []string) string {
	var b strings.Builder
	switch {
	case len(s.Results) == 0:
		// A bare return: the named results already hold the values.
	case len(s.Results) == 1 && results.Len() > 1:
		tmps := make([]string, results.Len())
		for i := range tmps {
			tmps[i] = e.fresh("r")
		}
		fmt.Fprintf(&b, "let (%s) = %s;\n", strings.Join(tmps, ", "), e.expr(s.Results[0]))
		tup := e.typeOf(s.Results[0]).(*types.Tuple)
		for i := range tmps {
			b.WriteString(e.storeResult(i, vars[i], e.convertValue(tmps[i], tup.At(i).Type(), results.At(i).Type())))
		}
	default:
		tmps := make([]string, len(s.Results))
		for i, r := range s.Results {
			tmps[i] = e.fresh("r")
			fmt.Fprintf(&b, "let %s = %s;\n", tmps[i], e.convert(r, results.At(i).Type()))
		}
		for i := range tmps {
			b.WriteString(e.storeResult(i, vars[i], tmps[i]))
		}
	}
	return b.String()
}

// storeResult assigns result i of a function with a defer: its named
// result variable (one named _ too), or the variable that stands for an
// unnamed result.
func (e *Emitter) storeResult(i int, name, value string) string {
	if i < len(e.fn.Results) {
		return e.writeVar(e.fn.Results[i], value) + ";\n"
	}
	return name + ".store(" + value + ");\n"
}

// ---- if (3.4).

func (e *Emitter) ifStmt(s *ast.IfStmt) string {
	var b strings.Builder
	if s.Init != nil {
		b.WriteString("{\n" + e.stmt(s.Init))
	}
	b.WriteString("if " + unwrapParens(e.under(e.expr(s.Cond), e.typeOf(s.Cond))) + " {\n" + e.blockBody(s.Body) + "}")
	switch el := s.Else.(type) {
	case *ast.IfStmt:
		if el.Init == nil {
			b.WriteString(" else " + e.ifStmt(el))
		} else {
			b.WriteString(" else {\n" + e.ifStmt(el) + "}\n")
		}
	case *ast.BlockStmt:
		b.WriteString(" else {\n" + e.blockBody(el) + "}\n")
	default:
		b.WriteString("\n")
	}
	if s.Init != nil {
		b.WriteString("}\n")
	}
	return b.String()
}

// ---- break, continue, goto, fallthrough (3.10).

func (e *Emitter) branch(s *ast.BranchStmt) string {
	br := e.facts.Branches[s]
	if br == nil {
		return unsupported("branch", s) + ";\n"
	}
	switch s.Tok {
	case token.FALLTHROUGH:
		// The switch rule writes it, as the end of its clause.
		return unsupported("fallthrough not ending a switch clause", s) + ";\n"
	}
	if rs, ok := e.fn.Node.(*ast.RangeStmt); ok && !within(br.Target, rs.Body) {
		// In the body of a range over a function, the yield function:
		// continue of the range returns true; break returns false,
		// which ends the sequence. A branch to a loop or label outside
		// it is left for the code after the range (rangeExitMatch).
		switch {
		case br.Target == rs && s.Tok == token.CONTINUE:
			return "return " + rangeState + ".next();\n"
		case br.Target == rs:
			return "return " + rangeState + ".stop();\n"
		}
		return fmt.Sprintf("{ %s.store(%q); return %s.stop(); }\n", rangeExit, branchExit(s, br), rangeState)
	}
	if s.Tok == token.GOTO {
		return e.gotoJump(br)
	}
	if br.Label != "" {
		return br.Keyword + " " + br.Label + ";\n"
	}
	return br.Keyword + ";\n"
}

// label is the Rust label a loop or switch carries, with its colon.
func (e *Emitter) label(s ast.Stmt) string {
	if t := e.facts.Targets[s]; t != nil && t.Label != "" {
		return t.Label + ": "
	}
	return ""
}
