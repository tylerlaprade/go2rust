package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"
	"unicode/utf8"

	"go2rust/facts"
)

// A place (translation_rules.md 2) is an assignable, addressable
// location, written as a root pointer and a path from it, "" for the
// root itself. The path is the one Go writes: get!, set! and addr!
// follow the pointers on it and check its indexes, left to right. A
// plain variable (1.2) has no root: its path starts with its name. An
// element of a type parameter's array or slice also needs statements
// before it.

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
		return nil, e.under(e.expr(x.X), e.typeOf(x.X)), ""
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
		return "(*" + e.varName(v) + ")", ""
	}
	if e.facts.ShapeOf(v) != facts.Shared {
		return "", e.ownedVar(v)
	}
	return e.varName(v), ""
}

func stepsFrom(path string) string {
	return strings.TrimPrefix(path, "*")
}

// fieldPlace follows a field selection's path of (embedded) fields from
// a base expression.
func (e *Emitter) fieldPlace(base ast.Expr, indexes []int) (pre []string, root, path string) {
	t := e.typeOf(base)
	if pt, isPtr := core(t).(*types.Pointer); isPtr {
		pre, root, path = e.throughPointer(base)
		t = pt.Elem()
	} else {
		pre, root, path = e.placeOf(base)
	}
	for k, i := range indexes {
		st := core(t).(*types.Struct)
		path = stepsFrom(path) + fieldStep(t, st, i)
		t = st.Field(i).Type()
		if k < len(indexes)-1 {
			if pt, isPtr := core(t).(*types.Pointer); isPtr {
				root, path = pointee(root, e.under(path, t))
				t = pt.Elem()
			}
		}
	}
	return pre, root, path
}

func (e *Emitter) throughPointer(x ast.Expr) (pre []string, root, path string) {
	t := e.typeOf(x)
	if i, ok := unparen(x).(*ast.IndexExpr); ok && !isNewtype(t) && !isTypeParam(t) {
		if m, ok := core(e.typeOf(i.X)).(*types.Map); ok {
			return e.elementPlace(i, bare(e.given(i.Index, m.Key())))
		}
	}
	if !e.isAddressable(x) || isTypeParam(t) {
		return nil, e.under(e.expr(x), t), ""
	}
	pre, root, path = e.placeOf(x)
	root, path = pointee(root, e.under(path, t))
	return pre, root, path
}

func pointee(root, path string) (string, string) {
	if root == "" {
		return path, ""
	}
	return root, path
}

// indexPlace is an element of an array, a pointer to an array, or a
// slice. A map element is a place only at the end of a path that is read
// or stored to whole (elementPlace), or where the path goes on through the
// pointer it is (throughPointer).
func (e *Emitter) indexPlace(x *ast.IndexExpr) (pre []string, root, path string) {
	bt := e.typeOf(x.X)
	switch u := core(bt).(type) {
	case *types.Array:
		if tp, ok := types.Unalias(bt).(*types.TypeParam); ok {
			pre, root, path = e.placeOf(x.X)
			ipre, iv := e.operand(x.Index)
			pre = append(pre, ipre...)
			return pre, placed(x.Lbrack, fmt.Sprintf("gort::GoArray::elem_ptr(%s, %s)", sequenceAddress(root, path, tp), e.asIndex(iv, x.Index))), ""
		}
		index := bare(e.asIndex(e.expr(x.Index), x.Index))
		pre, root, path = e.placeOf(x.X)
		if root == "" {
			return pre, "", fmt.Sprintf("%s[%s]", stepsFrom(e.under(path, bt)), placed(x.Lbrack, fmt.Sprintf("go_index(%s, %d)", index, u.Len())))
		}
		return pre, root, e.under(path, bt) + "[" + index + "]"
	case *types.Pointer:
		pre, root, path = e.throughPointer(x.X)
		return pre, root, e.under(path, u.Elem()) + "[" + bare(e.asIndex(e.expr(x.Index), x.Index)) + "]"
	case *types.Slice:
		return e.elementPlace(x, bare(e.asIndex(e.expr(x.Index), x.Index)))
	}
	if tp, ok := types.Unalias(bt).(*types.TypeParam); ok && seqElem(tp) != nil {
		pre, base := e.sequenceBase(x.X, tp)
		ipre, iv := e.operand(x.Index)
		pre = append(pre, ipre...)
		i := e.fresh("i")
		pre = append(pre, fmt.Sprintf("let %s = %s;", i, bare(e.asIndex(iv, x.Index))))
		saved := e.fresh("seq")
		pre = append(pre, fmt.Sprintf("let %s = gort::GoSeq::save(|| %s);", saved, readRoot(base)))
		if !facts.MayBeArray(bt) {
			base = readRoot(base)
		}
		return pre, placed(x.Lbrack, fmt.Sprintf("gort::GoSeq::element(|| %s, %s, %s)", base, saved, i)), ""
	}
	return nil, unsupported("index place", x), ""
}

func (e *Emitter) elementPlace(x *ast.IndexExpr, k string) (pre []string, root, path string) {
	bt := e.typeOf(x.X)
	if !e.isAddressable(x.X) || isTypeParam(bt) {
		return nil, e.under(e.expr(x.X), bt), "[" + k + "]"
	}
	pre, root, path = e.placeOf(x.X)
	if root == "" {
		return pre, e.under(path, bt), "[" + k + "]"
	}
	return pre, root, e.under(path, bt) + "[" + k + "]"
}

// asInt converts a length to int (isize), whatever integer type it has.
func (e *Emitter) asInt(v string, x ast.Expr) string {
	t := e.typeOf(x)
	switch {
	case isTypeParam(t):
		// An integer type parameter: Rust's as does not apply.
		return fmt.Sprintf("go_convert::<%s, isize>(%s)", e.rustType(t), v)
	case isInt(t):
		return unsuffixed(e.under(v, t), types.Typ[types.Int])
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

// owner is a root as the receiver of a method: a package variable
// itself, which Rust dereferences there.
func owner(root string) string {
	if name, ok := strings.CutPrefix(root, "(*"); ok {
		if name, ok = strings.CutSuffix(name, ")"); ok && isSimple(strings.ReplaceAll(strings.ReplaceAll(strings.ReplaceAll(name, "::", "."), "r#", ""), facts.SpellingMark, "_")) {
			return name
		}
	}
	return root
}

func isName(rust string) bool {
	return token.IsIdentifier(strings.ReplaceAll(strings.TrimPrefix(rust, "r#"), facts.SpellingMark, "_"))
}

func projection(root, path string) string {
	root = owner(root)
	if named, ok := strings.CutSuffix(root, ".0"); ok && isName(named) && strings.HasPrefix(path, "[") {
		return root + path
	}
	if !isGlobalOrName(root) {
		root = "(" + root + ")"
	}
	return root + path
}

// readPlace reads a copy of the value at a place.
func (e *Emitter) readPlace(root, path string, t types.Type) string {
	root = readRoot(root)
	if path == "" {
		return readPointer(root)
	}
	if root == "" {
		return path
	}
	return "get!(" + projection(root, path) + ")"
}

func readPointer(pointer string) string {
	pointer = owner(pointer)
	if isGlobalOrName(unplaced(pointer)) {
		return "get!(" + pointer + ")"
	}
	return "get!(*" + bare(pointer) + ")"
}

func isGlobalOrName(rust string) bool {
	owner, name, qualified := strings.Cut(rust, "::")
	return isName(owner) && (!qualified || isName(name))
}

// writePlace stores a value at a place, evaluating the value first.
func (e *Emitter) writePlace(root, path, value string) string {
	root = strings.ReplaceAll(root, localBorrow, "mut")
	if root == "" {
		return path + " = " + bare(value)
	}
	if path == "" && (isStable(root) || isSimple(value)) {
		return owner(root) + ".store(" + bare(value) + ")"
	}
	return "set!(" + projection(root, path) + " = " + bare(value) + ")"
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

// inOrder is block as statements of the block they are in: their names are
// ones the function has nowhere else.
func inOrder(pre []string, value string) string {
	return strings.Join(append(pre, value), "\n")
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
	return []string{fmt.Sprintf("let %s = %s;", t, bare(v))}, t
}

// recvOperand is an operand used only as the receiver of a runtime
// method that borrows it (a map's get or insert, a channel's send, a
// slice's len or append): a plain variable, or a field of one, is
// borrowed where it is.
func (e *Emitter) recvOperand(x ast.Expr) string {
	if v, ok := e.borrowed(x); ok {
		return v
	}
	return e.expr(x)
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

// isSimple reports Rust that is a name or literal, which evaluates to
// the same thing whenever it runs.
func isSimple(v string) bool {
	if v == "" {
		return false
	}
	if isCharLit(v) || textLength(v) == len(v) {
		return true
	}
	for _, r := range v {
		if !(r == '_' || r >= '0' && r <= '9' || r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z' || r == '.') {
			return false
		}
	}
	return !strings.Contains(v, "..")
}

func isStable(root string) bool {
	return isSimple(root) || owner(root) != root
}

func bare(v string) string {
	if !wrapped(unplaced(v)) {
		return v
	}
	first, last := strings.IndexByte(v, '('), strings.LastIndexByte(v, ')')
	return v[:first] + v[first+1:last] + v[last+1:]
}

// charLength is how far past its first quote a character literal at the
// start of v ends; a label or a lifetime has no second quote.
func charLength(v string) int {
	if strings.HasPrefix(v, `'\`) {
		return 2 + strings.IndexByte(v[3:], '\'') + 1
	}
	if _, size := utf8.DecodeRuneInString(v[1:]); strings.HasPrefix(v[1+size:], "'") {
		return 1 + size
	}
	return 0
}

func wrapped(v string) bool {
	if !strings.HasPrefix(v, "(") {
		return false
	}
	end, list := closing(v)
	return end == len(v)-1 && len(v) > 2 && !list
}

// blockFirst puts parentheses around a value that starts with a block and
// goes on after it: where Rust takes a statement, one ends with its block.
func blockFirst(v string) string {
	if !strings.HasPrefix(unplaced(v), "{") {
		return v
	}
	if end, _ := closing(unplaced(v)); end == len(unplaced(v))-1 {
		return v
	}
	return "(" + v + ")"
}

// closing is where the bracket that starts v closes, and whether a comma
// stands directly inside it.
func closing(v string) (end int, list bool) {
	depth, quoted := 0, false
	for i := 0; i < len(v); i++ {
		switch c := v[i]; {
		case quoted && c == '\\':
			i++
		case c == '"':
			quoted = !quoted
		case quoted:
		case c == '\'':
			i += charLength(v[i:])
		case c == 'r' && strings.HasSuffix(v[:i], "("):
			i += max(textLength(v[i:])-1, 0)
		case c == '(' || c == '[' || c == '{':
			depth++
		case c == ')' || c == ']' || c == '}':
			depth--
			if depth == 0 {
				return i, list
			}
		case c == ',' && depth == 1:
			list = true
		}
	}
	return len(v), list
}
