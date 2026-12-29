package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strconv"
	"strings"

	"go2rust/facts"
)

func (e *Emitter) typeOf(x ast.Expr) types.Type {
	return e.facts.Types.TypeOf(x)
}

// under is a value of a newtype as its underlying value, the operand of
// a built-in operation; other values are unchanged.
func (e *Emitter) under(v string, t types.Type) string {
	if isNewtype(t) {
		if i := strings.IndexByte(v, '('); i > 0 && strings.HasSuffix(v, ")") {
			switch inner := v[i+1 : len(v)-1]; {
			case isNumber(inner):
				number := inner + basicType(core(t).(*types.Basic))
				if isSimple(number) {
					return number
				}
				return "(" + number + ")"
			case isCharLit(inner):
				return "(" + inner + ")"
			case textLength(inner) > 0 && inner[textLength(inner):] == ".into()":
				return "GoString::lit(" + strings.TrimSuffix(inner, ".into()") + ")"
			case plainText(inner) != inner:
				return inner
			case isIntegerType(core(t)) && isArithmetic(inner):
				return "(" + suffixed(inner, core(t).(*types.Basic)) + ")"
			}
		}
		return stepsFrom(v) + ".0"
	}
	if tp, ok := types.Unalias(t).(*types.TypeParam); ok && coreType(tp) != nil {
		if c, ok := coreType(tp).(*types.Struct); ok {
			return "gort::go::reshape::<" + e.rustType(c) + ", _>(" + v + ")"
		}
		return "GoUnder::under(" + v + ")"
	}
	return v
}

// result is a binary expression's value v as its underlying value: what the
// operation computes, not made a newtype first.
func (e *Emitter) result(x ast.Expr, v string) string {
	t := e.typeOf(x)
	of, ok := unparen(x).(*ast.BinaryExpr)
	if !ok || !isNewtype(t) || e.facts.Types.Types[x].Value != nil {
		return e.under(v, t)
	}
	made := bare(v)
	first := strings.IndexByte(made, '(')
	if first < 0 || !wrapped(unplaced(made[first:])) {
		return e.under(v, t)
	}
	mark, ok := strings.CutSuffix(made[:first+1], strings.TrimSuffix(e.wrap("", t), ")"))
	if !ok || unplaced(mark) != "" {
		return e.under(v, t)
	}
	computed := mark + made[first:]
	switch of.Op {
	case token.QUO, token.REM, token.SHL, token.SHR:
		return bare(computed)
	}
	return computed
}

// wrap makes an underlying value a value of t when t is a newtype.
func (e *Emitter) wrap(v string, t types.Type) string {
	if isNewtype(t) {
		v = bare(v)
		// The newtype's constructor; Rust infers its type arguments.
		name := e.rustType(t)
		if i := strings.Index(name, "<"); i >= 0 {
			name = name[:i]
		}
		if n, ok := types.Unalias(t).(*types.Named); ok && newtypeMarked(n) {
			// Only the marker names the type parameter: Rust cannot
			// infer it from the value, so the type is spelled out.
			return strings.Replace(e.rustType(t), "<", "::<", 1) + "(" + v + ", std::marker::PhantomData)"
		}
		return name + "(" + v + ")"
	}
	if tp, ok := types.Unalias(t).(*types.TypeParam); ok && coreType(tp) != nil {
		if _, ok := coreType(tp).(*types.Struct); ok {
			return "gort::go::reshape::<" + e.rustType(t) + ", _>(" + v + ")"
		}
		return "<" + e.rustType(t) + " as GoUnder>::wrap(" + v + ")"
	}
	return v
}

// expr is an expression's value: an owned copy, as Go's values are
// (translation_rules.md 4).
func (e *Emitter) expr(x ast.Expr) string {
	tv := e.facts.Types.Types[x]
	if tv.Value != nil {
		return e.constExpr(x, tv)
	}
	switch x := x.(type) {
	case *ast.ParenExpr:
		v := e.expr(x.X)
		if isSimple(v) || bare(v) != v {
			return v
		}
		return "(" + v + ")"
	case *ast.Ident:
		return e.identExpr(x) + e.copyMark(x)
	case *ast.BinaryExpr:
		return placed(exprPos(x), e.binary(x))
	case *ast.UnaryExpr:
		return placed(exprPos(x), e.unary(x))
	case *ast.StarExpr:
		read := ".load()"
		if isUnsafePointer(e.typeOf(x)) {
			read = ".load_address()"
		}
		return placed(exprPos(x), e.under(e.expr(x.X), e.typeOf(x.X))+read)
	case *ast.CallExpr:
		return placed(exprPos(x), e.call(x))
	case *ast.SelectorExpr:
		return placed(exprPos(x), e.selector(x)) + e.copyMark(x)
	case *ast.IndexExpr:
		return placed(exprPos(x), e.index(x)) + e.copyMark(x)
	case *ast.IndexListExpr:
		return e.funcValue(x)
	case *ast.SliceExpr:
		return placed(exprPos(x), e.sliceExpr(x))
	case *ast.CompositeLit:
		return e.composite(x, e.typeOf(x))
	case *ast.FuncLit:
		return e.funcLit(x)
	case *ast.TypeAssertExpr:
		return placed(exprPos(x), e.typeAssert(x))
	}
	return unsupported("expression", x)
}

// constExpr is a constant: by name when it names a constant of its
// type, otherwise its value (4.1).
func (e *Emitter) constExpr(x ast.Expr, tv types.TypeAndValue) string {
	t := tv.Type
	if b, ok := t.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
		t = types.Default(t)
	}
	if name, ok := e.constName(x, t); ok {
		return name + constMark(tv.Value, t)
	}
	return e.constAs(x, tv.Value, t) + constMark(tv.Value, t)
}

// constName is the name x gives a package's constant of type t.
func (e *Emitter) constName(x ast.Expr, t types.Type) (string, bool) {
	var id *ast.Ident
	switch y := x.(type) {
	case *ast.Ident:
		id = y
	case *ast.SelectorExpr:
		id = y.Sel
	}
	if id != nil {
		if c, ok := e.facts.Types.ObjectOf(id).(*types.Const); ok && c.Pkg() != nil && c.Parent() == c.Pkg().Scope() {
			ct := c.Type()
			if b, ok := ct.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
				ct = types.Default(ct)
			}
			if types.Identical(ct, t) {
				return e.objName(c), true
			}
		}
	}
	return "", false
}

// constAs is the constant v of type t as x wrote it: a character, an
// operation, or its value.
func (e *Emitter) constAs(x ast.Expr, v constant.Value, t types.Type) string {
	if c, ok := e.constChar(x, v, t); ok {
		return c
	}
	if c, ok := e.constLines(x, v, t); ok {
		return c
	}
	if c, ok := e.constOperation(x, t); ok {
		return c
	}
	return e.constValue(v, t)
}

func (e *Emitter) constChar(x ast.Expr, v constant.Value, t types.Type) (string, bool) {
	x = unparen(x)
	if c, ok := x.(*ast.CallExpr); ok && e.facts.Types.Types[c.Fun].IsType() {
		x = unparen(c.Args[0])
	}
	lit, ok := x.(*ast.BasicLit)
	if !ok || lit.Kind != token.CHAR || !isIntegerType(core(t)) || isTypeParam(t) {
		return "", false
	}
	return e.wrap(charLit(v, core(t).(*types.Basic)), t), true
}

// identExpr reads a name: a variable, a function as a value, nil.
func (e *Emitter) identExpr(x *ast.Ident) string {
	switch obj := e.facts.Types.ObjectOf(x).(type) {
	case *types.Var:
		return e.readVar(obj)
	case *types.Func:
		return e.funcValue(x)
	case *types.Nil:
		return e.zeroValue(e.typeOf(x))
	}
	return unsupported("name", x)
}

// funcValue is a named function used as a value, instantiated when
// generic.
func (e *Emitter) funcValue(x ast.Expr) string {
	if sel, ok := selectorOf(x); ok && e.facts.Types.Selections[sel] != nil {
		return e.selector(sel)
	}
	return e.runtimeType("Func") + "::from(" + e.funcName(x) + ")"
}

// givenFunc is a named function where the Rust around it has the type of
// the value it becomes.
func (e *Emitter) givenFunc(x ast.Expr, target types.Type) (string, bool) {
	x = unparen(x)
	switch y := x.(type) {
	case *ast.Ident:
		if _, ok := e.facts.Types.Uses[y].(*types.Func); !ok {
			return "", false
		}
	case *ast.SelectorExpr:
		if _, ok := e.facts.Types.Uses[y.Sel].(*types.Func); !ok || e.facts.Types.Selections[y] != nil {
			return "", false
		}
	default:
		return "", false
	}
	if _, ok := target.Underlying().(*types.Signature); !ok || isTypeParam(target) {
		return "", false
	}
	return e.convertValue(e.funcName(x)+".into()", e.typeOf(x), target), true
}

// funcName is the Rust path of a named function, with its type arguments
// when it is an instance of a generic function.
func (e *Emitter) funcName(x ast.Expr) string {
	var id *ast.Ident
	switch y := x.(type) {
	case *ast.Ident:
		id = y
	case *ast.SelectorExpr:
		id = y.Sel
	case *ast.IndexExpr:
		return e.funcName(y.X)
	case *ast.IndexListExpr:
		return e.funcName(y.X)
	case *ast.ParenExpr:
		return e.funcName(y.X)
	}
	if id == nil {
		return unsupported("function name", x)
	}
	obj := e.facts.Types.ObjectOf(id)
	return e.objName(obj) + e.typeArgs(id)
}

// ---- Operators (4.7).

func (e *Emitter) binary(x *ast.BinaryExpr) string {
	// A comparison or a logical operation is a bool, or a named boolean
	// type when the context gives it one (var on Flag = a > b).
	t := e.typeOf(x)
	xt, yt := e.typeOf(x.X), e.typeOf(x.Y)
	switch x.Op {
	case token.LAND, token.LOR:
		return e.wrap(e.operation(x, e.result(x.X, e.expr(x.X)), e.result(x.Y, e.expr(x.Y))), t)
	}
	// Comparison with nil, the only comparison of a slice, map or func.
	if x.Op == token.EQL || x.Op == token.NEQ {
		if isNilExpr(e, x.Y) || isNilExpr(e, x.X) {
			other, ot := x.X, xt
			if isNilExpr(e, x.X) {
				other, ot = x.Y, yt
			}
			v := e.under(e.expr(other), ot)
			if b, ok := e.borrowed(other); ok {
				// == borrows: a plain variable is read in place.
				v = e.under(b, ot)
			}
			return e.wrap("("+v+" "+x.Op.String()+" nil())", t)
		}
	}
	// Mixed interface and concrete operands compare as interfaces.
	if (x.Op == token.EQL || x.Op == token.NEQ) && isInterface(xt) != isInterface(yt) {
		l, r := e.convert(x.X, xt), e.convert(x.Y, xt)
		if isInterface(yt) {
			l, r = e.convert(x.X, yt), e.convert(x.Y, yt)
		}
		return e.wrap("("+l+" "+x.Op.String()+" "+r+")", t)
	}
	// Operands of two interface types compare as interface values.
	if (x.Op == token.EQL || x.Op == token.NEQ) && isInterface(xt) && isInterface(yt) && e.rustType(xt) != e.rustType(yt) {
		any := types.NewInterfaceType(nil, nil)
		l, r := e.ifaceAs(e.expr(x.X), xt, any), e.ifaceAs(e.expr(x.Y), yt, any)
		return e.wrap("("+l+" "+x.Op.String()+" "+r+")", t)
	}
	l, r := e.operands(x)
	switch x.Op {
	case token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ:
		// A comparison borrows its operands: a plain variable, or a field
		// of one, is compared in place, not copied first.
		if b, ok := e.borrowed(x.X); ok && types.Identical(xt, yt) {
			l = b
		}
		if b, ok := e.borrowed(x.Y); ok && types.Identical(xt, yt) {
			r = b
		}
		if !types.Identical(xt, yt) {
			// Operands of two types, one assignable to the other's
			// (*int and type T *int): as values of one type.
			if types.AssignableTo(xt, yt) {
				l = e.convert(x.X, yt)
			} else {
				r = e.convert(x.Y, xt)
			}
		}
		if x.Op != token.LSS {
			l = asOperand(l)
		}
		return e.wrap(e.operation(x, l, asOperand(r)), t)
	case token.SHL, token.SHR:
		r, yt := e.shiftCount(x.Y)
		return e.wrap(fmt.Sprintf("go_%s(%s, %s)", map[token.Token]string{token.SHL: "shl", token.SHR: "shr"}[x.Op], bare(e.result(x.X, l)), bare(e.under(r, yt))), t)
	}
	l, r = e.result(x.X, l), e.result(x.Y, r)
	if e.facts.Types.Types[x.X].Value != nil {
		l = plainText(unsuffixed(l, xt))
	}
	if e.facts.Types.Types[x.Y].Value != nil {
		r = plainText(unsuffixed(r, yt))
	}
	r = asOperand(r)
	var v string
	switch x.Op {
	case token.QUO, token.REM:
		if e.dividesPlainly(x.Y, xt) {
			v = e.operation(x, asOperand(l), r)
		} else {
			v = divide(x.Op, e.divisionMark(xt)+l, r)
		}
	case token.AND_NOT:
		v = fmt.Sprintf("(%s & !%s)", leftOperand(x, l), r)
	default:
		// + - * & | ^ wrap on overflow, as Go's do: the generated crate
		// turns overflow checks off. + on strings concatenates.
		v = e.operation(x, asOperand(l), r)
	}
	return e.wrap(v, t)
}

// operation joins a binary expression's operands, without the parentheses
// around an operand that Rust groups the same way on its own. Go's own
// parentheses stay.
func (e *Emitter) operation(x *ast.BinaryExpr, l, r string) string {
	return "(" + leftOperand(x, l) + " " + x.Op.String() + e.textMark(e.typeOf(x.X)) + " " + rightOperand(x, r) + ")"
}

func leftOperand(x *ast.BinaryExpr, v string) string {
	if x.Op == token.LSS && endsInType(bare(v)) {
		return v
	}
	binds, needs := bindingOf(x.X), rustPrecedence(x.Op)
	if binds > needs || binds == needs && !comparing(x.Op) {
		return ungrouped(v)
	}
	return v
}

func rightOperand(x *ast.BinaryExpr, v string) string {
	if bindingOf(x.Y) > rustPrecedence(x.Op) {
		return ungrouped(v)
	}
	return v
}

// bindingOf is how tightly Rust binds an operation, a unary one tightest,
// and 0 for anything else, which keeps its parentheses.
func bindingOf(x ast.Expr) int {
	switch x := x.(type) {
	case *ast.BinaryExpr:
		return rustPrecedence(x.Op)
	case *ast.UnaryExpr:
		return 10
	}
	return 0
}

// ungrouped is v without its parentheses, unless it starts with a block,
// which Rust could take for a whole statement.
func ungrouped(v string) string {
	if inner := bare(v); !strings.HasPrefix(unplaced(inner), "{") {
		return inner
	}
	return v
}

// endsInType reports a value that ends in a cast: Rust would read a <
// after it as the start of the type's arguments.
func endsInType(v string) bool {
	v = unplaced(v)
	i := strings.LastIndex(v, " as ")
	return i >= 0 && isSimple(v[i+len(" as "):])
}

func comparing(op token.Token) bool {
	switch op {
	case token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ:
		return true
	}
	return false
}

// rustPrecedence orders the operators as Rust binds them, which for the
// bitwise ones is not as Go does.
func rustPrecedence(op token.Token) int {
	switch op {
	case token.MUL, token.QUO, token.REM:
		return 9
	case token.ADD, token.SUB:
		return 8
	case token.SHL, token.SHR:
		return 7
	case token.AND, token.AND_NOT:
		return 6
	case token.XOR:
		return 5
	case token.OR:
		return 4
	case token.LAND:
		return 2
	case token.LOR:
		return 1
	}
	return 3
}

// asOperand is an operand of an operator other than <: a character needs
// no parentheses there, since as binds more tightly. Before <, Rust would
// read the type's arguments.
func asOperand(v string) string {
	if isCharLit(v) {
		return bare(v)
	}
	return v
}

// dividesPlainly reports an integer divided by a constant other than 0 and
// -1, the two that Go and Rust treat differently.
func (e *Emitter) dividesPlainly(by ast.Expr, t types.Type) bool {
	if b, ok := core(t).(*types.Basic); !ok || isTypeParam(t) || b.Info()&types.IsInteger == 0 {
		return false
	}
	v := e.facts.Types.Types[by].Value
	return v != nil && constant.Sign(v) != 0 && !constant.Compare(v, token.EQL, constant.MakeInt64(-1))
}

func divide(op token.Token, l, r string) string {
	return fmt.Sprintf("%s(%s, %s)", map[token.Token]string{token.QUO: "go_div", token.REM: "go_rem"}[op], bare(l), bare(r))
}

// isNilExpr reports the predeclared nil.
func isNilExpr(e *Emitter, x ast.Expr) bool {
	for {
		p, ok := x.(*ast.ParenExpr)
		if !ok {
			break
		}
		x = p.X
	}
	id, ok := x.(*ast.Ident)
	if !ok {
		return false
	}
	_, isNil := e.facts.Types.ObjectOf(id).(*types.Nil)
	return isNil
}

// addrOf is the address of a place. That of *p is p, once it is known not
// to be nil.
func (e *Emitter) addrOf(place ast.Expr) ([]string, string) {
	pre, root, path := e.placeOf(place)
	if _, deref := unparen(place).(*ast.StarExpr); deref && path == "" {
		return pre, placedAcross(e.accessPositions(place), fmt.Sprintf("{ let p_ = %s; if p_.is_nil() { gort::panic::nil_deref() } p_ }", root))
	}
	return pre, e.addrAt(place, root, path)
}

func (e *Emitter) unary(x *ast.UnaryExpr) string {
	t := e.typeOf(x)
	switch x.Op {
	case token.AND:
		// &T{...} is a new variable; &place is the place's address.
		if cl, ok := unparen(x.X).(*ast.CompositeLit); ok {
			return e.newLiteral(cl, e.typeOf(cl))
		}
		if m, ok := e.mapIndex(x.X); ok {
			mt := core(e.typeOf(m.X)).(*types.Map)
			return placed(m.Lbrack, e.under(e.recvOperand(m.X), e.typeOf(m.X))+".entry("+bare(e.convert(m.Index, mt.Key()))+")")
		}
		return block(e.addrOf(x.X))
	case token.ARROW:
		return e.under(e.expr(x.X), e.typeOf(x.X)) + ".recv()"
	case token.NOT:
		return e.wrap("!"+e.under(e.expr(x.X), t), t)
	case token.SUB:
		v := e.under(e.expr(x.X), t)
		if b, ok := core(t).(*types.Basic); ok && b.Info()&types.IsUnsigned != 0 {
			// Negating an unsigned integer wraps around in Go.
			return e.wrap("("+v+").wrapping_neg()", t)
		}
		if isTypeParam(core(t)) {
			return e.wrap("go_neg("+v+")", t)
		}
		return e.wrap("(-"+v+")", t)
	case token.XOR:
		return e.wrap("(!"+e.under(e.expr(x.X), t)+")", t)
	case token.ADD:
		return e.expr(x.X)
	}
	return unsupported("unary operator "+x.Op.String(), x)
}

// shiftCount is a shift's count and its type: an untyped constant count,
// which Go lets be written 1.0 or 1+0i, or be beyond an int, is a uint.
func (e *Emitter) shiftCount(y ast.Expr) (string, types.Type) {
	tv := e.facts.Types.Types[y]
	if b, ok := tv.Type.(*types.Basic); ok && tv.Value != nil && (b.Info()&types.IsUntyped != 0 || !isIntegerType(b)) {
		u := types.Typ[types.Uint]
		return intLit(constant.ToInt(tv.Value), u), u
	}
	return e.expr(y), e.typeOf(y)
}

func unparen(x ast.Expr) ast.Expr {
	for {
		p, ok := x.(*ast.ParenExpr)
		if !ok {
			return x
		}
		x = p.X
	}
}

// ---- Selectors (4.4).

func (e *Emitter) selector(x *ast.SelectorExpr) string {
	sel := e.facts.Types.Selections[x]
	if sel == nil {
		// A package-qualified name.
		switch obj := e.facts.Types.ObjectOf(x.Sel).(type) {
		case *types.Var:
			return e.readVar(obj)
		case *types.Func:
			return e.funcValue(x)
		}
		return unsupported("qualified name", x)
	}
	switch sel.Kind() {
	case types.FieldVal:
		if e.isAddressable(x.X) || isPointer(e.typeOf(x.X)) || e.hasPointerHop(x.X, sel.Index()) {
			pPre, pRoot, pPath := e.fieldPlace(x.X, sel.Index())
			return block(pPre, e.readAt(x, pRoot, pPath, e.typeOf(x)))
		}
		// A field of a value that is not a variable, such as a call's
		// result: read it from the value.
		v := e.expr(x.X)
		t := e.typeOf(x.X)
		for _, i := range sel.Index() {
			st := core(t).(*types.Struct)
			v = "(" + v + ")" + fieldStep(t, st, i)
			t = st.Field(i).Type()
		}
		return v
	case types.MethodVal:
		return e.methodValue(x, sel)
	case types.MethodExpr:
		return e.methodExpr(x, sel)
	}
	return unsupported("selector", x)
}

// hasPointerHop reports a field path that passes through an embedded
// pointer, which makes the rest of the path a place.
func (e *Emitter) hasPointerHop(base ast.Expr, path []int) bool {
	t := e.typeOf(base)
	for k, i := range path {
		st, ok := core(t).(*types.Struct)
		if !ok {
			return false
		}
		t = st.Field(i).Type()
		if k < len(path)-1 && isPointer(t) {
			return true
		}
	}
	return false
}

func isPointer(t types.Type) bool {
	_, ok := core(t).(*types.Pointer)
	return ok
}

// isAddressable reports a Go expression that denotes a variable or a
// part of one.
func (e *Emitter) isAddressable(x ast.Expr) bool {
	switch x := unparen(x).(type) {
	case *ast.Ident:
		_, ok := e.facts.Types.ObjectOf(x).(*types.Var)
		return ok
	case *ast.StarExpr:
		return true
	case *ast.SelectorExpr:
		sel := e.facts.Types.Selections[x]
		if sel == nil {
			_, ok := e.facts.Types.ObjectOf(x.Sel).(*types.Var)
			return ok
		}
		if sel.Kind() != types.FieldVal {
			return false
		}
		return isPointer(e.typeOf(x.X)) || e.isAddressable(x.X) || e.hasPointerHop(x.X, sel.Index())
	case *ast.IndexExpr:
		switch core(e.typeOf(x.X)).(type) {
		case *types.Slice:
			return true
		case *types.Array:
			return e.isAddressable(x.X)
		case *types.Pointer:
			return true
		case *types.TypeParam:
			return e.facts.Types.Types[x].Addressable()
		}
	}
	return false
}

// ---- Index and slice expressions (4.3).

func (e *Emitter) index(x *ast.IndexExpr) string {
	if _, ok := core(e.typeOf(x.X)).(*types.Signature); ok {
		return e.funcValue(x)
	}
	bt := e.typeOf(x.X)
	if tp, ok := core(bt).(*types.TypeParam); ok && e.isByteSeq(tp) {
		return fmt.Sprintf("%s.byte_at(%s)", e.recvOperand(x.X), bare(e.asIndex(e.expr(x.Index), x.Index)))
	}
	switch u := core(bt).(type) {
	case *types.Map:
		pre, root, path := e.elementPlace(x, bare(e.given(x.Index, u.Key())))
		return block(pre, e.readPlace(root, path, e.typeOf(x))+MapMark)
	case *types.Basic:
		if e.facts.Types.Types[x.X].Value != nil {
			return fmt.Sprintf("%s.byte_at(%s)", e.under(e.expr(x.X), bt), bare(e.asIndex(e.expr(x.Index), x.Index)))
		}
		pre, root, path := e.elementPlace(x, bare(e.asIndex(e.expr(x.Index), x.Index)))
		return block(pre, e.readPlace(root, path, e.typeOf(x)))
	case *types.Array:
		if !e.isAddressable(x.X) {
			return fmt.Sprintf("%s[go_index(%s, %d)]", e.under(e.expr(x.X), bt), bare(e.asIndex(e.expr(x.Index), x.Index)), u.Len())
		}
	}
	pPre, pRoot, pPath := e.indexPlace(x)
	return block(pPre, e.readAt(x, pRoot, pPath, e.typeOf(x)))
}

// rangeEnd is a bound of a slice expression as an end of a Rust range: an
// int, or nothing where Go has none.
func (e *Emitter) rangeEnd(x ast.Expr) (string, bool) {
	if x == nil {
		return "", true
	}
	if t := e.typeOf(x); isTypeParam(t) || pastInt(t) {
		return "", false
	}
	return bare(e.asIndex(e.expr(x), x)), true
}

func (e *Emitter) sliceExpr(x *ast.SliceExpr) string {
	bt := e.typeOf(x.X)
	opt := func(y ast.Expr) string {
		if y == nil {
			return "None"
		}
		i := bare(e.asIndex(e.expr(y), y))
		if t := e.typeOf(y); isTypeParam(t) || pastInt(t) {
			return i
		}
		return "Some(" + i + ")"
	}
	var base string
	var pre []string
	switch u := core(bt).(type) {
	case *types.Array:
		// Slicing an array shares it: the slice points at the variable.
		// A pointer to an array slices with an array's bounds checks
		// and messages ("with length 3").
		pPre, pRoot, pPath := e.placeOf(x.X)
		pre = pPre
		base = e.arrayPtr(e.addrAt(x.X, pRoot, pPath), bt)
	case *types.Pointer:
		base = e.arrayPtr(e.under(e.expr(x.X), bt), u.Elem())
	default:
		base = e.under(e.recvOperand(x.X), bt)
	}
	v := fmt.Sprintf("%s.slice(%s, %s, %s)", base, opt(x.Low), opt(x.High), opt(x.Max))
	if low, ok := e.rangeEnd(x.Low); ok && x.Max == nil {
		if high, ok := e.rangeEnd(x.High); ok {
			return block(pre, e.wrap(base+".part("+low+".."+high+")", e.typeOf(x)))
		}
	}
	if isString(bt) {
		v = fmt.Sprintf("%s.substr(%s, %s)", base, opt(x.Low), opt(x.High))
	}
	return block(pre, e.wrap(v, e.typeOf(x)))
}

// arrayPtrOf is a pointer to a Rust array as a pointer to arr, a named
// array type when it is one: arrayPtr's other direction.
func (e *Emitter) arrayPtrOf(p string, arr types.Type) string {
	if isNewtype(arr) {
		return p + ".cast::<" + e.rustType(arr) + ">()"
	}
	return p
}

// arrayPtr is a pointer to an array as a pointer to the Rust array: a
// named array type's newtype has the array's layout.
func (e *Emitter) arrayPtr(p string, arr types.Type) string {
	if isNewtype(arr) {
		return p + ".cast::<" + e.rustType(core(arr)) + ">()"
	}
	return p
}

func isString(t types.Type) bool {
	b, ok := core(t).(*types.Basic)
	return ok && b.Info()&types.IsString != 0
}

// ---- Type assertions (4.6).

func (e *Emitter) typeAssert(x *ast.TypeAssertExpr) string {
	v := e.expr(x.X)
	t := e.typeOf(x.Type)
	if isInterface(t) {
		any := types.NewInterfaceType(nil, nil)
		return e.ifaceAs(fmt.Sprintf("%s.assert_iface(%s)", v, e.neededBy(t)), any, t)
	}
	return fmt.Sprintf("%s.assert::<%s>()", v, e.rustType(t))
}

// typeAssertOk is x.(T) in a comma-ok assignment: a (value, ok) tuple.
func (e *Emitter) typeAssertOk(x *ast.TypeAssertExpr) string {
	v := e.expr(x.X)
	t := e.typeOf(x.Type)
	if isInterface(t) {
		if e.rustType(t) == "Iface" {
			return fmt.Sprintf("%s.assert_iface_ok(%s)", v, e.neededBy(t))
		}
		r, ok := e.tmpName("r"), e.tmpName("ok")
		any := types.NewInterfaceType(nil, nil)
		return fmt.Sprintf("{ let (%s, %s) = %s.assert_iface_ok(%s); (%s, %s) }", r, ok, v, e.neededBy(t), e.ifaceAs(r, any, t), ok)
	}
	return fmt.Sprintf("%s.assert_ok::<%s>()", v, e.rustType(t))
}

// neededBy is what a dynamic check needs of a type's methods for the
// interface type t: its descriptor, which has each
// method's function type, as an instance's type arguments make it.
func (e *Emitter) neededBy(t types.Type) string {
	return "<" + e.rustType(t) + " as GoType>::go_type()"
}

// ---- Implicit conversions.

// convert is an expression's value converted to the type it is assigned
// to: a concrete value boxed into an interface, nil as the target's
// zero, or a value of an unnamed type given a newtype's name.
func (e *Emitter) convert(x ast.Expr, target types.Type) string {
	if isNilExpr(e, x) {
		return e.zeroValue(target)
	}
	src := e.typeOf(x)
	v := e.expr(x)
	return e.convertValue(v, src, target)
}

func (e *Emitter) given(x ast.Expr, target types.Type) string {
	if isNilExpr(e, x) {
		return "nil()"
	}
	if f, ok := e.givenFunc(x, target); ok {
		return f
	}
	return inferredText(unsuffixed(e.convert(x, target), target), target)
}

// operands is the two operands of a built-in operation. When one of them is
// a constant, the other has the type of both.
func (e *Emitter) operands(x *ast.BinaryExpr) (string, string) {
	l, r := e.expr(x.X), e.expr(x.Y)
	if x.Op == token.SHL || x.Op == token.SHR {
		return l, r
	}
	if e.facts.Types.Types[x.X].Value != nil {
		return besideOperator(l, e.typeOf(x.X)), r
	}
	if e.facts.Types.Types[x.Y].Value != nil {
		return l, besideOperator(r, e.typeOf(x.Y))
	}
	return l, r
}

// convertValue converts an already-computed value from src to target.
func (e *Emitter) convertValue(v string, src, target types.Type) string {
	if target == nil || src == nil {
		return v
	}
	if isInterface(target) {
		if isInterface(src) {
			return e.ifaceAs(v, src, target)
		}
		return e.ifaceAs("Iface::new("+bare(v)+")", types.NewInterfaceType(nil, nil), target)
	}
	// A channel as a channel of one direction: the same channel (4.8).
	if sc, ok := core(src).(*types.Chan); ok {
		if tc, ok := core(target).(*types.Chan); ok && sc.Dir() != tc.Dir() {
			return e.wrap(e.under(v, src)+chanDirection(tc), target)
		}
	}
	// A type parameter's value where its core type is wanted, and back.
	if tp, ok := types.Unalias(src).(*types.TypeParam); ok && coreType(tp) != nil && !isTypeParam(target) && !types.Identical(src, target) {
		return e.convertValue(e.under(v, src), coreType(tp), target)
	}
	if tp, ok := types.Unalias(target).(*types.TypeParam); ok && coreType(tp) != nil && !isTypeParam(src) {
		return e.wrap(e.convertValue(v, src, coreType(tp)), target)
	}
	if isNewtype(target) && !isNewtype(src) && !types.Identical(src, target) && runtimeStruct(target) == nil {
		if _, srcNamed := types.Unalias(src).(*types.Named); !srcNamed {
			return e.wrap(v, target)
		}
	}
	if isNewtype(src) && !isNewtype(target) && runtimeStruct(src) == nil {
		if _, tgtNamed := types.Unalias(target).(*types.Named); !tgtNamed {
			return v + ".0"
		}
	}
	if r, ok := e.sameMemory(e.under(v, src), src, target); ok {
		return e.wrap(r, target)
	}
	return v
}

func runtimeOr(base *types.Named, t types.Type) types.Type {
	if base != nil {
		return base
	}
	return t
}

// chanDirection converts a channel to a channel type's direction:
// .recv_only() for <-chan T, .send_only() for chan<- T.
func chanDirection(t *types.Chan) string {
	switch t.Dir() {
	case types.RecvOnly:
		return ".recv_only()"
	case types.SendOnly:
		return ".send_only()"
	}
	return ""
}

// ifaceAs is an interface value as another interface type (4.6): as
// `any`, its dynamic type and value (to_any), and then as the target
// type (to), whose values hold an itab when it has methods. The value
// keeps its dynamic type; assertions check the methods before they call
// this.
func (e *Emitter) ifaceAs(v string, src, target types.Type) string {
	srcT, tgtT := e.rustType(src), e.rustType(target)
	if srcT == tgtT {
		return v
	}
	if srcT != "Iface" {
		v += ".to_any()"
	}
	if tgtT == "Iface" {
		return v
	}
	return v + ".to::<" + tgtT + ">()"
}

// sameMemory converts between two types with one underlying type that
// Rust declares separately: a struct field by field, a pointer to the
// same memory as a pointer to the other type, whose layout is the same
// (translation_rules.md 4.8). v is the value without its newtype.
func (e *Emitter) sameMemory(v string, from, to types.Type) (string, bool) {
	if fp, ok := core(from).(*types.Pointer); ok {
		if tp, ok := core(to).(*types.Pointer); ok && !types.Identical(fp.Elem(), tp.Elem()) {
			return v + ".cast::<" + e.rustType(tp.Elem()) + ">()", true
		}
	}
	if fs, ok := core(from).(*types.Slice); ok {
		if ts, ok := core(to).(*types.Slice); ok && !types.Identical(fs.Elem(), ts.Elem()) {
			return v + ".cast::<" + e.rustType(ts.Elem()) + ">()", true
		}
	}
	// A type parameter's value is its core struct's here: under and
	// wrap reshape it.
	from, to = runtimeOr(runtimeStruct(from), structCore(from)), runtimeOr(runtimeStruct(to), structCore(to))
	fs, ok := core(from).(*types.Struct)
	if !ok || types.Identical(from, to) {
		return v, false
	}
	ts, ok := core(to).(*types.Struct)
	if !ok {
		return v, false
	}
	s := e.fresh("s")
	var fields []string
	for i := 0; i < ts.NumFields(); i++ {
		fields = append(fields, fieldIdent(ts, i)+": "+s+"."+fieldIdent(fs, i))
	}
	name := e.rustType(to)
	if i := strings.Index(name, "<"); i >= 0 {
		name = name[:i]
	}
	return fmt.Sprintf("{ let %s = %s; %s { %s } }", s, v, name, strings.Join(fields, ", ")), true
}

// structCore is a type parameter whose core type is a struct as that
// struct, and any other type as itself.
func structCore(t types.Type) types.Type {
	if tp, ok := types.Unalias(t).(*types.TypeParam); ok {
		if c, ok := coreType(tp).(*types.Struct); ok {
			return c
		}
	}
	return t
}

// methodKey identifies a method in the runtime's method tables: its name
// (qualified by its package when unexported) and its signature, as in
// "Unwrap() []error". Go's interfaces match methods by both, so
// Unwrap() error and Unwrap() []error are different methods. Types are
// spelled by keyType.
func methodKey(m *types.Func) string {
	return keyID(m) + keySig(m.Type().(*types.Signature))
}

// dynamicKey is the key a call or a check through an interface looks a
// method up by: methodKey, or the name alone (keyID) when the signature
// mentions a type parameter, which no instance's descriptor spells; the
// runtime then matches the method of that name, which a method set has
// one of.
func dynamicKey(m *types.Func) string {
	if facts.HasTypeParam(m.Type()) {
		return keyID(m)
	}
	return methodKey(m)
}

// keyID is a method's name in its key, qualified by its package's path
// when unexported, as go/types' Id is.
func keyID(m *types.Func) string {
	if m.Exported() || m.Pkg() == nil {
		return m.Name()
	}
	return m.Pkg().Path() + "." + m.Name()
}

// keySig is a signature without names: (int, ...string) (int, error).
func keySig(sig *types.Signature) string {
	var ps []string
	for i := 0; i < sig.Params().Len(); i++ {
		t := sig.Params().At(i).Type()
		if sig.Variadic() && i == sig.Params().Len()-1 {
			ps = append(ps, "..."+keyType(t.(*types.Slice).Elem()))
			continue
		}
		ps = append(ps, keyType(t))
	}
	key := "(" + strings.Join(ps, ", ") + ")"
	var rs []string
	for i := 0; i < sig.Results().Len(); i++ {
		rs = append(rs, keyType(sig.Results().At(i).Type()))
	}
	switch len(rs) {
	case 0:
	case 1:
		key += " " + rs[0]
	default:
		key += " (" + strings.Join(rs, ", ") + ")"
	}
	return key
}

// localTypeNumber is the place of a type that a function declares among
// all those of its package's functions, by file and position, aliases and
// types named _ left out. 0 for a type declared outside functions.
func localTypeNumber(o *types.TypeName) int {
	pkg := o.Pkg()
	if pkg == nil || o.Parent() == nil || o.Parent() == pkg.Scope() {
		return 0
	}
	n := 0
	var count func(s *types.Scope, upTo token.Pos)
	count = func(s *types.Scope, upTo token.Pos) {
		for _, name := range s.Names() {
			t, ok := s.Lookup(name).(*types.TypeName)
			if !ok || t.IsAlias() || upTo.IsValid() && t.Pos() > upTo {
				continue
			}
			if _, param := t.Type().(*types.TypeParam); !param {
				n++
			}
		}
		for c := range s.Children() {
			count(c, upTo)
		}
	}
	for file := range pkg.Scope().Children() {
		if file.Contains(o.Pos()) {
			count(file, o.Pos())
			break
		}
		count(file, token.NoPos)
	}
	return n
}

// keyType spells a type for method keys: as types.TypeString with
// packages by path, but with aliases resolved and byte and rune as uint8
// and int32, so that one type has one spelling (os.FileMode is
// io/fs.FileMode).
func keyType(t types.Type) string {
	switch t := types.Unalias(t).(type) {
	case *types.Basic:
		return types.Typ[t.Kind()].Name()
	case *types.Named:
		s := t.Obj().Name()
		if t.Obj().Pkg() != nil {
			s = t.Obj().Pkg().Path() + "." + s
			if n := localTypeNumber(t.Obj()); n > 0 {
				s += fmt.Sprintf("·%d", n)
			}
		}
		if t.TypeArgs().Len() > 0 {
			var args []string
			for i := 0; i < t.TypeArgs().Len(); i++ {
				args = append(args, keyType(t.TypeArgs().At(i)))
			}
			s += "[" + strings.Join(args, ", ") + "]"
		}
		return s
	case *types.TypeParam:
		return t.Obj().Name()
	case *types.Pointer:
		return "*" + keyType(t.Elem())
	case *types.Slice:
		return "[]" + keyType(t.Elem())
	case *types.Array:
		return fmt.Sprintf("[%d]%s", t.Len(), keyType(t.Elem()))
	case *types.Map:
		return "map[" + keyType(t.Key()) + "]" + keyType(t.Elem())
	case *types.Chan:
		switch t.Dir() {
		case types.SendOnly:
			return "chan<- " + keyType(t.Elem())
		case types.RecvOnly:
			return "<-chan " + keyType(t.Elem())
		}
		return "chan " + keyType(t.Elem())
	case *types.Signature:
		return "func" + keySig(t)
	case *types.Struct:
		var fs []string
		for i := 0; i < t.NumFields(); i++ {
			f := t.Field(i)
			s := keyType(f.Type())
			if !f.Embedded() {
				s = f.Name() + " " + s
			}
			if tag := t.Tag(i); tag != "" {
				s += " " + strconv.Quote(tag)
			}
			fs = append(fs, s)
		}
		return "struct{" + strings.Join(fs, "; ") + "}"
	case *types.Interface:
		var ms []string
		for i := 0; i < t.NumMethods(); i++ {
			ms = append(ms, keyID(t.Method(i))+keySig(t.Method(i).Type().(*types.Signature)))
		}
		return "interface{" + strings.Join(ms, "; ") + "}"
	}
	return types.TypeString(t, func(p *types.Package) string { return p.Path() })
}
