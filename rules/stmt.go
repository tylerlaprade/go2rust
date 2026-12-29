package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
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
		if call, ok := unparen(s.X).(*ast.CallExpr); ok {
			pre, value := e.callParts(call)
			return placed(exprPos(call), inOrder(pre, value)) + ";\n"
		}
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
		ct := core(e.typeOf(s.Chan)).(*types.Chan)
		return e.under(e.recvOperand(s.Chan), e.typeOf(s.Chan)) + ".send(" + bare(e.given(s.Value, ct.Elem())) + ");\n"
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
			b.WriteString(e.declareUnset(v))
		}
	case len(sp.Values) == 1 && len(sp.Names) > 1:
		b.WriteString(e.declareFromTuple(sp.Names, sp.Values[0]))
	case len(sp.Names) == 1:
		if isBlank(sp.Names[0]) && e.readsThroughAPointer(sp.Values[0]) {
			b.WriteString(e.discard(sp.Values[0]))
		} else if vars[0] != nil {
			b.WriteString(e.declareWith(vars[0], sp.Values[0]))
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
			fmt.Fprintf(&b, "let %s = %s;\n", t, bare(e.convert(x, target)))
			tmps = append(tmps, t)
		}
		for i, v := range vars {
			if v == nil || tmps[i] == "" {
				continue
			}
			b.WriteString(e.declareTyped(v, tmps[i]))
		}
	}
	return b.String()
}

func (e *Emitter) declareWith(v *types.Var, x ast.Expr) string {
	cl, ok := unparen(x).(*ast.CompositeLit)
	if ok && e.filledInPlace(v.Type()) && types.Identical(v.Type(), e.typeOf(cl)) {
		switch {
		case e.facts.ShapeOf(v) == facts.Shared:
			return fmt.Sprintf("let %s: Ptr<%s> = %s;\n", e.localName(v), e.rustType(v.Type()), e.newLiteral(cl, v.Type()))
		case e.isBoxed(v):
			return fmt.Sprintf("let %s%s: Box<%s> = %s;\n", e.mut(v), e.localName(v), e.rustType(v.Type()), e.boxedLiteral(cl, v.Type()))
		}
	}
	value := e.given
	if v.Name() == "_" {
		value = e.convert
	}
	if e.namesType(x, v.Type()) {
		return e.declareTyped(v, bare(value(x, v.Type())))
	}
	return e.declareVar(v, bare(value(x, v.Type())))
}

// declareFromTuple declares variables from one multi-valued expression.
func (e *Emitter) declareFromTuple(names []*ast.Ident, x ast.Expr) string {
	var b strings.Builder
	// New plain variables of the tuple's own types take its values where
	// they are declared: let (mut v, mut ok): (T, bool) = …;
	var pats []string
	for i, n := range names {
		if n.Name == "_" {
			pats = append(pats, "_")
			continue
		}
		v, ok := e.facts.Types.Defs[n].(*types.Var)
		if !ok || !e.isOnStack(v) || !types.Identical(v.Type(), e.tupleElemType(x, i)) {
			pats = nil
			break
		}
		pats = append(pats, e.mut(v)+e.localName(v))
	}
	if pats != nil {
		fmt.Fprintf(&b, "let (%s) = %s;\n", strings.Join(pats, ", "), e.tupleExpr(x, len(names)))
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
		b.WriteString(e.declareTyped(v, e.convertValue(tmps[i], e.tupleElemType(x, i), v.Type())))
	}
	return b.String()
}

// tupleExpr is a multi-valued expression as a Rust tuple: a call, or a
// comma-ok form.
func (e *Emitter) tupleExpr(x ast.Expr, n int) string {
	switch y := unparen(x).(type) {
	case *ast.IndexExpr:
		mt := core(e.typeOf(y.X)).(*types.Map)
		k := e.given(y.Index, mt.Key())
		return placed(exprPos(y), fmt.Sprintf("%s.get_ok(&%s)", e.under(e.recvOperand(y.X), e.typeOf(y.X)), k))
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
	if len(s.Lhs) == 1 {
		l := s.Lhs[0]
		if isBlank(l) {
			return e.discard(s.Rhs[0])
		}
		return e.store(l, e.given(s.Rhs[0], e.typeOf(l)))
	}
	var value string
	from := make([]types.Type, len(s.Lhs))
	if len(s.Rhs) == 1 {
		value = e.tupleExpr(s.Rhs[0], len(s.Lhs))
		for i := range s.Lhs {
			from[i] = e.tupleElemType(s.Rhs[0], i)
		}
	} else {
		vals := make([]string, len(s.Rhs))
		for i, r := range s.Rhs {
			if !isBlank(s.Lhs[i]) {
				from[i] = e.typeOf(s.Lhs[i])
			}
			if isBlank(s.Lhs[i]) && e.readsThroughAPointer(r) {
				vals[i] = e.discardedRead(r)
			} else {
				vals[i] = bare(e.given(r, from[i]))
			}
		}
		value = "(" + strings.Join(vals, ", ") + ")"
	}
	targets := make([]string, len(s.Lhs))
	var stores strings.Builder
	direct := true
	for i, l := range s.Lhs {
		if isBlank(l) {
			targets[i] = "_"
			continue
		}
		if v, ok := e.plainVar(l); ok && types.Identical(from[i], e.typeOf(l)) {
			targets[i] = v
			continue
		}
		direct = false
	}
	if direct {
		return "(" + strings.Join(targets, ", ") + ") = " + value + ";\n"
	}
	for i, l := range s.Lhs {
		if targets[i] != "_" {
			targets[i] = e.fresh("v")
			stores.WriteString(e.store(l, e.convertValue(targets[i], from[i], e.typeOf(l))))
		}
	}
	return "let (" + strings.Join(targets, ", ") + ") = " + value + ";\n" + stores.String()
}

func (e *Emitter) plainVar(x ast.Expr) (string, bool) {
	id, ok := unparen(x).(*ast.Ident)
	if !ok {
		return "", false
	}
	v, ok := e.facts.Types.ObjectOf(id).(*types.Var)
	if !ok || e.isGlobal(v) || e.facts.ShapeOf(v) == facts.Shared {
		return "", false
	}
	return e.ownedVar(v), true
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
	if e.readsThroughAPointer(x) {
		return e.discardedRead(x) + ";\n"
	}
	return "let _ = " + bare(e.expr(x)) + ";\n"
}

func (e *Emitter) discardedRead(x ast.Expr) string {
	operands, probe, checks := e.probe(x)
	if len(operands) == 0 && len(checks) == 0 {
		return strings.TrimSuffix(probe, ";")
	}
	return "{ " + strings.Join(append(append(operands, probe), checks...), " ") + " }"
}

func (e *Emitter) probe(x ast.Expr) (operands []string, probe string, checks []string) {
	switch x := unparen(x).(type) {
	case *ast.SelectorExpr:
		field := e.facts.Types.Selections[x]
		if !field.Indirect() {
			return e.probe(x.X)
		}
		if last := e.lastPointerHop(x.X, field.Index()); last > 0 {
			hops := field.Index()[:last]
			operands, root, path := e.fieldPlace(x.X, hops)
			pointer := e.fieldType(x.X, hops)
			value := placedAcross(e.fieldPositions(x.X, hops), e.readPlace(root, path, pointer))
			return operands, probeAt(exprPos(x), e.under(value, pointer)), nil
		}
		operands, probe = e.probePointer(x.X, exprPos(x))
		return operands, probe, nil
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
		check := placed(x.Lbrack, fmt.Sprintf("go_index(%s, %d)", bare(e.asIndex(index, x.Index)), core(t).(*types.Array).Len()))
		return append(operands, before...), probe, append(checks, "let _ = "+check+";")
	case *ast.StarExpr:
		operands, probe = e.probePointer(x.X, exprPos(x))
		return operands, probe, nil
	}
	return nil, unsupported("discarded read", x) + ";", nil
}

func (e *Emitter) probePointer(x ast.Expr, at token.Pos) (operands []string, probe string) {
	operands, pointer := e.operand(x)
	return operands, probeAt(at, e.under(pointer, e.typeOf(x)))
}

func probeAt(at token.Pos, pointer string) string {
	return placed(at, pointer+".probe()") + ";"
}

func (e *Emitter) lastPointerHop(base ast.Expr, indexes []int) int {
	for last := len(indexes) - 1; last > 0; last-- {
		if isPointer(e.fieldType(base, indexes[:last])) {
			return last
		}
	}
	return 0
}

func (e *Emitter) fieldType(base ast.Expr, indexes []int) types.Type {
	t := e.typeOf(base)
	for _, i := range indexes {
		if p, ok := core(t).(*types.Pointer); ok {
			t = p.Elem()
		}
		t = core(t).(*types.Struct).Field(i).Type()
	}
	return t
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

func (e *Emitter) target(l ast.Expr) (pre []string, root, path string) {
	if m, ok := e.mapIndex(l); ok {
		return e.elementPlace(m, bare(e.given(m.Index, core(e.typeOf(m.X)).(*types.Map).Key())))
	}
	return e.placeOf(l)
}

func (e *Emitter) store(l ast.Expr, value string) string {
	if isBlank(l) {
		return "let _ = " + bare(value) + ";\n"
	}
	pre, root, path := e.target(l)
	if len(pre) > 0 && !isSimple(value) {
		t := e.tmpName("value")
		return inOrder(append([]string{"let " + t + " = " + bare(value) + ";"}, pre...), e.writeAt(l, root, path, t)) + ";\n"
	}
	return inOrder(pre, e.writeAt(l, root, path, value)) + ";\n"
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
	if v, ok := e.facts.Types.Defs[names[0]].(*types.Var); ok && len(names) == 1 {
		return e.declareWith(v, s.Rhs[0])
	}
	declared := make([]types.Type, len(names))
	vals := make([]string, len(names))
	for i, r := range s.Rhs {
		if v, ok := e.facts.Types.ObjectOf(names[i]).(*types.Var); ok {
			declared[i] = v.Type()
		}
		if isBlank(names[i]) && e.readsThroughAPointer(r) {
			vals[i] = e.discardedRead(r)
		} else {
			vals[i] = bare(e.given(r, declared[i]))
		}
	}
	declare := func(n *ast.Ident, value string) string {
		if n.Name == "_" {
			return "let _ = " + value + ";\n"
		}
		if v, ok := e.facts.Types.Defs[n].(*types.Var); ok {
			return e.declareTyped(v, value)
		}
		return e.writeVar(e.facts.Types.Uses[n].(*types.Var), value) + ";\n"
	}
	if len(names) == 1 {
		return declare(names[0], vals[0])
	}
	pats, ts := make([]string, len(names)), make([]string, len(names))
	var b strings.Builder
	named := true
	for i, n := range names {
		pats[i], ts[i] = "_", "_"
		named = named && (n.Name == "_" || e.namesType(s.Rhs[i], declared[i]))
		if n.Name == "_" {
			continue
		}
		if v, ok := e.facts.Types.Defs[n].(*types.Var); ok && e.isOnStack(v) {
			pats[i], ts[i] = e.mut(v)+e.localName(v), e.rustType(v.Type())
			continue
		}
		pats[i], ts[i] = e.fresh("v"), e.rustType(declared[i])
		b.WriteString(declare(n, pats[i]))
	}
	typed := ""
	if !named {
		typed = ": (" + strings.Join(ts, ", ") + ")"
	}
	return "let (" + strings.Join(pats, ", ") + ")" + typed + " = (" + strings.Join(vals, ", ") + ");\n" + b.String()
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
	rhs, rt := besideOperator(e.expr(s.Rhs[0]), e.typeOf(s.Rhs[0])), e.typeOf(s.Rhs[0])
	if op == token.SHL || op == token.SHR {
		rhs, rt = e.shiftCount(s.Rhs[0])
	}
	return e.update(l, op, s.Rhs[0], rhs, lt, rt)
}

func (e *Emitter) update(l ast.Expr, op token.Token, by ast.Expr, rhs string, lt, rt types.Type) string {
	divides := op == token.QUO || op == token.REM
	if m, ok := e.mapIndex(l); ok && (!divides || e.dividesPlainly(by, lt)) {
		var pre []string
		if !isSimple(rhs) {
			by := e.tmpName("by")
			pre, rhs = append(pre, fmt.Sprintf("let %s = %s;", by, bare(rhs))), by
		}
		mt := core(e.typeOf(m.X)).(*types.Map)
		old := e.tmpName("old")
		key, value := bare(e.given(m.Index, mt.Key())), bare(e.applyOp(op, by, old, rhs, lt, rt))
		return inOrder(pre, placed(m.Lbrack, fmt.Sprintf("%s.update(%s, |%s| %s)", e.under(e.recvOperand(m.X), e.typeOf(m.X)), key, old, value)+MapMark+typeMark(mt.Elem()))) + ";\n"
	}
	pre, root, path := e.target(l)
	if len(pre) == 0 && (updates(op, lt) || divides && e.dividesPlainly(by, lt)) && (root != "" || isSimple(path) || isSimple(rhs)) {
		path, rhs = e.under(path, lt), bare(unsuffixed(e.under(rhs, rt), rt))
		if root == "" {
			return path + " " + op.String() + "= " + rhs + ";\n"
		}
		return placedAcross(e.accessPositions(l), "set!("+projection(root, path)+" "+op.String()+"= "+rhs+")") + ";\n"
	}
	return inOrder(pre, e.writeAt(l, root, path, e.applyOp(op, by, e.readAt(l, root, path, lt), rhs, lt, rt))) + ";\n"
}

func updates(op token.Token, t types.Type) bool {
	b, ok := core(t).(*types.Basic)
	if !ok || isTypeParam(t) || b.Info()&(types.IsInteger|types.IsFloat) == 0 {
		return false
	}
	switch op {
	case token.ADD, token.SUB, token.MUL, token.AND, token.OR, token.XOR:
		return true
	}
	return false
}

// applyOp is the arithmetic of op= and ++, as the binary rule writes it.
func (e *Emitter) applyOp(op token.Token, by ast.Expr, l, r string, lt, rt types.Type) string {
	lu, ru := e.under(l, lt), e.under(r, rt)
	if op != token.SHL && op != token.SHR {
		ru = plainText(unsuffixed(ru, rt))
	}
	var v string
	switch op {
	case token.QUO, token.REM:
		if e.dividesPlainly(by, lt) {
			v = fmt.Sprintf("(%s %s %s)", lu, op, ru)
		} else {
			v = divide(op, e.divisionMark(lt)+lu, ru)
		}
	case token.SHL:
		v = fmt.Sprintf("go_shl(%s, %s)", bare(lu), bare(ru))
	case token.SHR:
		v = fmt.Sprintf("go_shr(%s, %s)", bare(lu), bare(ru))
	case token.AND_NOT:
		v = fmt.Sprintf("(%s & !%s)", lu, ru)
	default:
		v = fmt.Sprintf("(%s %s%s %s)", lu, op, e.textMark(lt), ru)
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
	return e.update(s.X, op, nil, unsuffixed(one, core(t)), t, core(t))
}

// ---- return (3.11).

func (e *Emitter) returnStmt(s *ast.ReturnStmt) string {
	if e.inRangeBody() {
		return e.rangeReturn(s)
	}
	pre, value := e.returned(s)
	switch {
	case value == "" && e.endsFunction(s):
		return pre
	case value == "":
		return pre + "return;\n"
	case e.endsFunction(s):
		return pre + blockFirst(value) + "\n"
	}
	return pre + "return " + value + ";\n"
}

// inRangeBody reports the body of a range over a function, whose returns
// leave the function around it.
func (e *Emitter) inRangeBody() bool {
	_, ok := e.fn.Node.(*ast.RangeStmt)
	return ok
}

// endsFunction reports a return that the function's value ends with, which
// Rust writes without the word.
func (e *Emitter) endsFunction(s *ast.ReturnStmt) bool {
	if e.fn.Sig.Results().Len() == 0 || !e.endsInReturn(e.fn) {
		return false
	}
	last := ast.Stmt(e.fnBody().(*ast.BlockStmt))
	for {
		switch at := last.(type) {
		case *ast.ReturnStmt:
			return at == s
		case *ast.BlockStmt:
			if slices.ContainsFunc(at.List, declaresLocalType) {
				return false
			}
			last = lastStmt(at.List)
		case *ast.IfStmt:
			last = at.Else
			if within(s, at.Body) {
				last = at.Body
			}
		case *ast.SwitchStmt:
			if slices.ContainsFunc(at.Body.List, func(c ast.Stmt) bool { return FallsThrough(c.(*ast.CaseClause).Body) }) {
				return false
			}
			last = lastOfClause(s, at.Body)
		case *ast.TypeSwitchStmt:
			last = lastOfClause(s, at.Body)
		case *ast.SelectStmt:
			last = lastOfClause(s, at.Body)
		default:
			return false
		}
	}
}

// declaresLocalType reports a local type, whose tables follow its block's last
// statement.
func declaresLocalType(s ast.Stmt) bool {
	d, ok := s.(*ast.DeclStmt)
	return ok && d.Decl.(*ast.GenDecl).Tok == token.TYPE
}

func lastOfClause(s ast.Stmt, body *ast.BlockStmt) ast.Stmt {
	for _, c := range body.List {
		if !within(s, c) {
			continue
		}
		switch c := c.(type) {
		case *ast.CaseClause:
			return &ast.BlockStmt{List: c.Body}
		case *ast.CommClause:
			return &ast.BlockStmt{List: c.Body}
		}
	}
	return nil
}

// returned is what a return does before it leaves, and the value it leaves
// with.
func (e *Emitter) returned(s *ast.ReturnStmt) (pre, value string) {
	fn := e.fn
	results := fn.Sig.Results()
	if fn.HasDefer {
		// Results are variables; return assigns them and leaves the
		// defer scope, which then runs the deferred calls.
		vars := e.resultVars(fn)
		return e.resultValues(s, results, vars), ""
	}
	if len(s.Results) == 0 {
		if fn.Results != nil {
			return "", e.namedResultsValue(fn)
		}
		return "", ""
	}
	if e.hasSharedResult(fn) {
		return e.resultValues(s, results, e.resultVars(fn)), e.namedResultsValue(fn)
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
			return "", e.expr(s.Results[0])
		}
		tmps := make([]string, tup.Len())
		vals := make([]string, tup.Len())
		for i := range tmps {
			tmps[i] = e.fresh("r")
			vals[i] = e.convertValue(tmps[i], tup.At(i).Type(), results.At(i).Type())
		}
		return fmt.Sprintf("let (%s) = %s;\n", strings.Join(tmps, ", "), e.expr(s.Results[0])), "(" + strings.Join(vals, ", ") + ")"
	}
	var vals []string
	for i, r := range s.Results {
		vals = append(vals, bare(e.given(r, results.At(i).Type())))
	}
	if len(vals) == 1 {
		return "", vals[0]
	}
	return "", "(" + strings.Join(vals, ", ") + ")"
}

func (e *Emitter) hasSharedResult(fn *facts.Func) bool {
	return slices.ContainsFunc(fn.Results, func(v *types.Var) bool { return e.facts.Shapes[v] == facts.Shared })
}

// rangeReturn is a return in the body of a range over a function: the
// values go to the function's result variables, which the iterator may
// read and change before the function returns. The yield function returns
// false, and the code after the range returns the values (rangeExitMatch).
func (e *Emitter) rangeReturn(s *ast.ReturnStmt) string {
	values := e.resultValues(s, e.fn.Sig.Results(), e.resultVars(e.fn))
	return fmt.Sprintf("%s%s.store(\"return\");\nreturn %s.stop();\n", values, rangeExit, rangeState)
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
		vals := make([]string, len(s.Results))
		var first, rest []int
		for i, r := range s.Results {
			vals[i] = bare(e.given(r, results.At(i).Type()))
			result := -1
			if id, ok := unparen(r).(*ast.Ident); ok {
				v, _ := e.facts.Types.ObjectOf(id).(*types.Var)
				result = slices.Index(e.fn.Results, v)
			}
			if result == i {
				continue
			}
			if tv := e.facts.Types.Types[r]; tv.Value != nil || tv.IsNil() || result < 0 && isSimple(vals[i]) {
				rest = append(rest, i)
			} else {
				first = append(first, i)
			}
		}
		if len(first) > 1 {
			var tmps, hold []string
			for _, i := range first {
				t := e.fresh("r")
				tmps, hold = append(tmps, t), append(hold, vals[i])
				vals[i] = t
			}
			fmt.Fprintf(&b, "let (%s) = (%s);\n", strings.Join(tmps, ", "), strings.Join(hold, ", "))
		}
		for _, i := range append(first, rest...) {
			b.WriteString(e.storeResult(i, vars[i], vals[i]))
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
	return name + ".store(" + bare(value) + ");\n"
}

// ---- if (3.4).

func (e *Emitter) ifStmt(s *ast.IfStmt) string {
	var b strings.Builder
	scoped := len(e.loopVars(s.Init)) > 0
	if scoped {
		b.WriteString("{\n")
	}
	if s.Init != nil {
		b.WriteString(e.stmt(s.Init))
	}
	b.WriteString("if " + e.condition(s.Cond) + " {\n" + e.blockBody(s.Body) + "}")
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
	if scoped {
		b.WriteString("}\n")
	}
	return b.String()
}

// ---- break, continue, goto, fallthrough (3.10).

func (e *Emitter) branch(s *ast.BranchStmt) string {
	if s.Tok == token.FALLTHROUGH {
		// The switch rule writes it, as the end of its clause.
		return ""
	}
	br := e.facts.Branches[s]
	if br == nil {
		return unsupported("branch", s) + ";\n"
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
		return fmt.Sprintf("%s.store(%q);\nreturn %s.stop();\n", rangeExit, branchExit(s, br), rangeState)
	}
	if s.Tok == token.GOTO {
		return e.gotoJump(br)
	}
	post := ""
	if loop, ok := br.Target.(*ast.ForStmt); ok && loop.Post != nil && br.Keyword == "continue" {
		post = e.stmt(loop.Post)
	}
	if br.Label != "" {
		return post + br.Keyword + " " + br.Label + ";\n"
	}
	return post + br.Keyword + ";\n"
}

// label is the Rust label a loop or switch carries, with its colon.
func (e *Emitter) label(s ast.Stmt) string {
	if t := e.facts.Targets[s]; t != nil && t.Label != "" {
		return t.Label + ": "
	}
	return ""
}
