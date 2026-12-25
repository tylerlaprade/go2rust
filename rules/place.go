package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"

	"go2rust/facts"
)

// A place (translation_rules.md 2) is an assignable, addressable
// location, written as three parts: the statements that evaluate the
// operands its path needs (indexes, pointers met on the way) in Go's
// order; a root pointer; and a path of field and array projections from
// the root, "" for the root itself. A plain variable (1.2) has no root:
// its path starts with its name.

// placeOf resolves a place expression.
func (e *Emitter) placeOf(x ast.Expr) (pre []string, root, path string) {
	switch x := x.(type) {
	case *ast.ParenExpr:
		return e.placeOf(x.X)
	case *ast.Ident:
		v, ok := e.facts.Types.ObjectOf(x).(*types.Var)
		if !ok {
			return nil, unsupported("place", x), ""
		}
		root, path := e.varRoot(v)
		return nil, root, path
	case *ast.StarExpr:
		// The pointer, out of a named pointer type or a type parameter
		// whose core type is a pointer.
		pre, v := e.recvOperand(x.X)
		return pre, e.under(v, e.typeOf(x.X)), ""
	case *ast.SelectorExpr:
		sel := e.facts.Types.Selections[x]
		if sel == nil {
			if v, ok := e.facts.Types.ObjectOf(x.Sel).(*types.Var); ok {
				root, path := e.varRoot(v)
				return nil, root, path
			}
			return nil, unsupported("place selector", x), ""
		}
		if sel.Kind() != types.FieldVal {
			return nil, unsupported("place selector", x), ""
		}
		return e.fieldPlace(x.X, sel.Index())
	case *ast.IndexExpr:
		return e.indexPlace(x)
	}
	return nil, unsupported("place", x), ""
}

// varRoot is a variable as the root of a place: its Ptr, or for a plain
// variable no root and its name as the path.
func (e *Emitter) varRoot(v *types.Var) (root, path string) {
	if e.isGlobal(v) {
		return e.varName(v) + "()", ""
	}
	if e.facts.ShapeOf(v) != facts.Shared {
		return "", e.varName(v)
	}
	return e.varName(v), ""
}

// fieldPlace follows a field selection's path of (embedded) fields from
// a base expression. Each pointer met on the way starts a new root.
func (e *Emitter) fieldPlace(base ast.Expr, indexes []int) (pre []string, root, path string) {
	t := e.typeOf(base)
	if pt, isPtr := core(t).(*types.Pointer); isPtr {
		// The pointer, out of a named pointer type (type PS *dch).
		pre, root = e.recvOperand(base)
		root = e.under(root, t)
		t = pt.Elem()
	} else {
		pre, root, path = e.placeOf(base)
	}
	for k, i := range indexes {
		st := core(t).(*types.Struct)
		path += "." + fieldIdent(st, i)
		t = st.Field(i).Type()
		if k < len(indexes)-1 {
			if pt, isPtr := core(t).(*types.Pointer); isPtr {
				// An embedded pointer: read it, and continue from it.
				tmp := e.fresh("p")
				pre = append(pre, fmt.Sprintf("let %s = %s;", tmp, placed(base.End(), e.readPlace(root, path, t))))
				root, path = tmp, ""
				t = pt.Elem()
			}
		}
	}
	return pre, root, path
}

// indexPlace is an element of an array, a pointer to an array, or a
// slice. A map element is not a place in Go.
func (e *Emitter) indexPlace(x *ast.IndexExpr) (pre []string, root, path string) {
	bt := e.typeOf(x.X)
	switch u := core(bt).(type) {
	case *types.Array:
		pre, root, path = e.placeOf(x.X)
		ipre, iv := e.operand(x.Index)
		pre = append(pre, ipre...)
		// The index now, its check when the place is read or written
		// (an assignment checks after storing what comes before, 3.3).
		i := e.fresh("i")
		pre = append(pre, fmt.Sprintf("let %s = %s;", i, e.asIndex(iv, x.Index)))
		if tp, ok := types.Unalias(bt).(*types.TypeParam); ok {
			base := sequenceAddress(root, path, tp)
			return pre, placed(x.Lbrack, fmt.Sprintf("gort::GoArray::elem_ptr(%s, %s)", base, i)), ""
		}
		return pre, root, fmt.Sprintf("%s[%s]", e.under(path, bt), indexAt(x, i, u))
	case *types.Pointer:
		arr := core(u.Elem()).(*types.Array)
		pre, root = e.recvOperand(x.X)
		ipre, iv := e.operand(x.Index)
		pre = append(pre, ipre...)
		i := e.fresh("i")
		pre = append(pre, fmt.Sprintf("let %s = %s;", i, e.asIndex(iv, x.Index)))
		root = e.under(root, bt)
		return pre, root, fmt.Sprintf("%s[%s]", e.under("", u.Elem()), indexAt(x, i, arr))
	case *types.Slice:
		// The slice and the index now, the element (and its bounds
		// check) when the place is read or written.
		var s string
		pre, s = e.heldOperand(x.X)
		ipre, iv := e.heldOperand(x.Index)
		pre = append(pre, ipre...)
		return pre, placed(x.Lbrack, fmt.Sprintf("%s.elem_ptr(%s)", e.under(s, bt), e.asIndex(iv, x.Index))), ""
	}
	if tp, ok := types.Unalias(bt).(*types.TypeParam); ok && seqElem(tp) != nil {
		pre, base := e.sequenceBase(x.X, tp)
		ipre, iv := e.operand(x.Index)
		pre = append(pre, ipre...)
		i := e.fresh("i")
		pre = append(pre, fmt.Sprintf("let %s = %s;", i, e.asIndex(iv, x.Index)))
		saved := e.fresh("seq")
		pre = append(pre, fmt.Sprintf("let %s = gort::GoSeq::save(|| %s);", saved, readRoot(base)))
		if !facts.MayBeArray(bt) {
			base = readRoot(base)
		}
		return pre, placed(x.Lbrack, fmt.Sprintf("gort::GoSeq::element(|| %s, %s, %s)", base, saved, i)), ""
	}
	return nil, unsupported("index place", x), ""
}

func indexAt(x *ast.IndexExpr, i string, array *types.Array) string {
	return placed(x.Lbrack, fmt.Sprintf("go_index(%s, %d)", i, array.Len()))
}

// asInt converts a length to int (isize), whatever integer type it has.
func (e *Emitter) asInt(v string, x ast.Expr) string {
	t := e.typeOf(x)
	switch {
	case isTypeParam(t):
		// An integer type parameter: Rust's as does not apply.
		return fmt.Sprintf("go_convert::<%s, isize>(%s)", e.rustType(t), v)
	case isInt(t):
		return e.under(v, t)
	default:
		return "(" + e.under(v, t) + " as isize)"
	}
}

// asIndex is an index or a slice's bound as a bounds check takes it: an
// int, or, when it may be past the largest int, a number with its type
// (gort::index_of), which a failed check's message goes by.
func (e *Emitter) asIndex(v string, x ast.Expr) string {
	t := e.typeOf(x)
	switch {
	case isTypeParam(t):
		return "gort::index_of(" + v + ")"
	case pastInt(t):
		return "gort::index_of(" + e.under(v, t) + ")"
	default:
		return e.asInt(v, x)
	}
}

// isInt reports whether a type's values are ints, or constants that are.
func isInt(t types.Type) bool {
	b, ok := core(t).(*types.Basic)
	return ok && (b.Kind() == types.Int || b.Kind() == types.UntypedInt)
}

// pastInt reports whether a type has values past the largest int.
func pastInt(t types.Type) bool {
	b, ok := core(t).(*types.Basic)
	return ok && (b.Kind() == types.Uint || b.Kind() == types.Uint64 || b.Kind() == types.Uintptr)
}

const localBorrow = "\x02"

func (e *Emitter) sequenceBase(x ast.Expr, tp *types.TypeParam) ([]string, string) {
	if e.isAddressable(x) {
		pre, root, path := e.placeOf(x)
		return pre, sequenceAddress(root, path, tp)
	}
	pre, v := e.operand(x)
	return pre, sequenceAddress("", v, tp)
}

func sequenceAddress(root, path string, tp *types.TypeParam) string {
	if root == "" {
		return fmt.Sprintf("Ptr::from_raw((&raw %s %s) as *mut %s)", localBorrow, path, tparamName(tp))
	}
	if path == "" {
		return root
	}
	return "addr!(" + projection(root, path) + ")"
}

func readRoot(root string) string {
	return strings.ReplaceAll(root, localBorrow, "const")
}

func projection(root, path string) string {
	if !token.IsIdentifier(root) {
		root = "(" + root + ")"
	}
	return root + path
}

// readPlace reads a copy of the value at a place.
func (e *Emitter) readPlace(root, path string, t types.Type) string {
	root = readRoot(root)
	if path == "" {
		return root + ".load()"
	}
	if root == "" {
		return path
	}
	return "get!(" + projection(root, path) + ")"
}

// writePlace stores an already-computed value at a place.
func (e *Emitter) writePlace(root, path, value string) string {
	root = strings.ReplaceAll(root, localBorrow, "mut")
	if path == "" {
		return root + ".store(" + value + ")"
	}
	if root == "" {
		return path + " = " + value
	}
	target := "set!(" + projection(root, path) + " = "
	if !isSimple(value) {
		t := e.tmpName("value")
		return fmt.Sprintf("{ let %s = %s; %s%s) }", t, value, target, t)
	}
	return target + value + ")"
}

// addrPlace is a pointer to a place. A plain variable's address is
// never taken: taking it makes the variable shared.
func (e *Emitter) addrPlace(root, path string) string {
	root = strings.ReplaceAll(root, localBorrow, "mut")
	if path == "" {
		return root
	}
	if root == "" {
		return unsupported("the address of a plain variable", path)
	}
	return "addr!(" + projection(root, path) + ")"
}

// block wraps statements and a final expression into one Rust
// expression; with no statements, the expression alone.
func block(pre []string, value string) string {
	if len(pre) == 0 {
		return value
	}
	return "{ " + strings.Join(pre, " ") + " " + value + " }"
}

// operand is an expression's value with the statements that compute it
// kept apart, so a rule can order several operands: an expression that
// is not a name or a literal goes into a temporary.
func (e *Emitter) operand(x ast.Expr) (pre []string, value string) {
	v := e.expr(x)
	if isSimple(v) {
		return nil, v
	}
	t := e.fresh("t")
	return []string{fmt.Sprintf("let %s = %s;", t, v)}, t
}

// recvOperand is an operand used only as the receiver of a runtime
// method that borrows it (a map's get or insert, a channel's send, a
// slice's len or append): a plain variable, or a field of one, is
// borrowed where it is, not copied into a temporary first, since no
// expression assigns it.
func (e *Emitter) recvOperand(x ast.Expr) (pre []string, value string) {
	if v, ok := e.borrowed(x); ok {
		return nil, v
	}
	return e.operand(x)
}

// recvOperandBefore is recvOperand for a receiver whose call's later
// operands are these: when each is a name or a literal, which reads the
// same whenever it runs, the receiver is written in the call, not read
// into a temporary first.
func (e *Emitter) recvOperandBefore(x ast.Expr, later ...string) (pre []string, value string) {
	if v, ok := e.borrowed(x); ok {
		return nil, v
	}
	for _, l := range later {
		if !isSimple(l) {
			return e.operand(x)
		}
	}
	return nil, e.expr(x)
}

// borrowed is a plain variable, or a field path from one with no
// pointer on the way, as Rust that borrows it in place. A type
// parameter's value reaches its core value by moving it
// (GoUnder::under), so it is not borrowed.
func (e *Emitter) borrowed(x ast.Expr) (string, bool) {
	if isTypeParam(e.typeOf(x)) {
		return "", false
	}
	for y := unparen(x); ; {
		switch z := y.(type) {
		case *ast.Ident:
			v, ok := e.facts.Types.ObjectOf(z).(*types.Var)
			if !ok || e.isGlobal(v) || e.facts.ShapeOf(v) == facts.Shared || isTypeParam(v.Type()) {
				return "", false
			}
			pre, root, path := e.placeOf(x)
			return path, len(pre) == 0 && root == ""
		case *ast.SelectorExpr:
			sel := e.facts.Types.Selections[z]
			if sel == nil || sel.Kind() != types.FieldVal || sel.Indirect() || isPointer(e.typeOf(z.X)) {
				return "", false
			}
			y = unparen(z.X)
		default:
			return "", false
		}
	}
}

// heldOperand is an operand read now: as operand, and a plain variable
// read into a temporary too, since the statement may assign it before
// the operand is used (a, s[a] = 1, 2 indexes with a's old value).
func (e *Emitter) heldOperand(x ast.Expr) (pre []string, value string) {
	pre, v := e.operand(x)
	if id, ok := unparen(x).(*ast.Ident); ok && len(pre) == 0 {
		if _, isVar := e.facts.Types.ObjectOf(id).(*types.Var); isVar {
			t := e.fresh("t")
			return []string{fmt.Sprintf("let %s = %s;", t, v)}, t
		}
	}
	return pre, v
}

// isSimple reports Rust that is a name or literal, which evaluates to
// the same thing whenever it runs.
func isSimple(v string) bool {
	if v == "" {
		return false
	}
	for _, r := range v {
		if !(r == '_' || r >= '0' && r <= '9' || r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r == '.') {
			return false
		}
	}
	return !strings.Contains(v, "..")
}
