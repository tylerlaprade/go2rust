package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/types"
	"math"
	"slices"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"

	"go2rust/facts"
)

// ---- Literals.

// goStringLit writes a Go string constant.
func goStringLit(s string) string {
	if utf8.ValidString(s) {
		return "GoString::lit(" + rustStrLit(s) + ")"
	}
	return "GoString::lit_bytes(" + rustByteLit(s) + ")"
}

// rustByteLit writes a string as a Rust byte string literal.
func rustByteLit(s string) string {
	var b strings.Builder
	b.WriteString(`b"`)
	for i := 0; i < len(s); i++ {
		c := s[i]
		switch {
		case c == '"' || c == '\\':
			b.WriteByte('\\')
			b.WriteByte(c)
		case c >= 0x20 && c < 0x7f:
			b.WriteByte(c)
		default:
			fmt.Fprintf(&b, `\x%02x`, c)
		}
	}
	b.WriteByte('"')
	return b.String()
}

// rustStrLit writes a valid UTF-8 string as a Rust string literal.
func rustStrLit(s string) string {
	var b strings.Builder
	b.WriteByte('"')
	for _, r := range s {
		switch {
		case r == '"' || r == '\\':
			b.WriteByte('\\')
			b.WriteRune(r)
		case r == '\n':
			b.WriteString(`\n`)
		case r == '\t':
			b.WriteString(`\t`)
		case r == '\r':
			b.WriteString(`\r`)
		case !unicode.IsPrint(r):
			fmt.Fprintf(&b, `\u{%x}`, r)
		default:
			b.WriteRune(r)
		}
	}
	b.WriteByte('"')
	return b.String()
}

// rawLines writes the text of a raw Go string of several lines as a raw
// Rust one, unless it has a character that a reader would not see.
func rawLines(s string) (string, bool) {
	if !utf8.ValidString(s) || strings.ContainsFunc(s, func(r rune) bool { return r != '\n' && r != '\t' && !unicode.IsPrint(r) }) {
		return "", false
	}
	hashes := ""
	for strings.Contains(s, `"`+hashes) {
		hashes += "#"
	}
	return "r" + hashes + `"` + s + `"` + hashes, true
}

// constLines is a raw string of several lines, a constant that Go's own
// source shows line by line.
func (e *Emitter) constLines(x ast.Expr, v constant.Value, t types.Type) (string, bool) {
	lit, ok := unparen(x).(*ast.BasicLit)
	if !ok || !strings.HasPrefix(lit.Value, "`") || !strings.Contains(lit.Value, "\n") || !isString(t) || isTypeParam(t) {
		return "", false
	}
	raw, ok := rawLines(constant.StringVal(v))
	return e.wrap("GoString::lit("+raw+")", t), ok
}

// intLit writes an integer constant with its type's suffix.
func intLit(v constant.Value, b *types.Basic) string {
	t := basicType(b)
	// An integer constant may be held as a float (1.0 in int context).
	v = constant.ToInt(v)
	if i, ok := constant.Int64Val(v); ok {
		if i < 0 {
			if i == math.MinInt64 {
				return t + "::MIN"
			}
			return fmt.Sprintf("(%d%s)", i, t)
		}
		return fmt.Sprintf("%d%s", i, t)
	}
	if u, ok := constant.Uint64Val(v); ok {
		return fmt.Sprintf("%d%s", u, t)
	}
	return unsupported("integer constant out of range", v)
}

// isNumber reports a number without a suffix.
func isNumber(v string) bool {
	return v != "" && strings.Trim(v, "0123456789.e+-") == ""
}

func plainText(v string) string {
	lit, marks := cutPlainMarks(v)
	text, ok := strings.CutPrefix(lit, "GoString::lit(")
	if text, end := strings.CutSuffix(text, ")"); ok && end && textLength(text) == len(text) {
		return text + marks
	}
	return v
}

func textLength(v string) int {
	if marks, _, raw := strings.Cut(strings.TrimPrefix(v, "r"), `"`); raw && strings.HasPrefix(v, "r") && strings.Trim(marks, "#") == "" {
		start := len("r") + len(marks) + len(`"`)
		end := strings.Index(v[start:], `"`+marks)
		if end < 0 {
			return 0
		}
		return start + end + len(`"`) + len(marks)
	}
	if !strings.HasPrefix(v, `"`) {
		return 0
	}
	for i := 1; i < len(v); i++ {
		switch v[i] {
		case '\\':
			i++
		case '"':
			return i + 1
		}
	}
	return 0
}

func inferredText(v string, t types.Type) string {
	made, marks := cutPlainMarks(v)
	before, inner, after := "", v, ""
	if i := strings.IndexByte(made, '('); isNewtype(t) && i > 0 && strings.HasSuffix(made, ")") {
		before, inner, after = made[:i+1], made[i+1:len(made)-1], ")"+marks
	}
	if text := plainText(inner); text != inner {
		text, inside := cutPlainMarks(text)
		return before + text + ".into()" + inside + after
	}
	return v
}

func besideOperator(v string, t types.Type) string {
	return boxedText(unsuffixed(v, t), t)
}

func boxedText(v string, t types.Type) string {
	if isNewtype(t) {
		return inferredText(v, t)
	}
	return plainText(v)
}

// unsuffixed is a number of type t where the Rust around it has the type,
// so that the number need not name it.
func unsuffixed(marked string, t types.Type) string {
	v, marks := cutPlainMarks(marked)
	return unsuffixedNumber(v, t) + marks
}

func unsuffixedNumber(v string, t types.Type) string {
	if t == nil {
		return v
	}
	b, ok := core(t).(*types.Basic)
	if !ok || isTypeParam(t) || b.Info()&(types.IsInteger|types.IsFloat) == 0 {
		return v
	}
	if m := firstNumber(v); b.Info()&types.IsInteger != 0 && isArithmetic(v) {
		if rest, ok := strings.CutPrefix(v[len(m):], basicType(b)+" "); ok && m != "" {
			return m + " " + rest
		}
		return v
	}
	n, ok := strings.CutSuffix(bare(v), basicType(b))
	if !ok || !isNumber(n) {
		return v
	}
	if strings.HasPrefix(n, "-") {
		return "(" + n + ")"
	}
	return n
}

// isCharLit reports a character as charLit writes it.
func isCharLit(v string) bool {
	v, _ = cutPlainMarks(v)
	if strings.HasPrefix(v, "b'") {
		return charLength(v[1:]) == len(v)-2
	}
	v = strings.TrimPrefix(v, "(")
	if !strings.HasPrefix(v, "'") || charLength(v) == 0 {
		return false
	}
	t, ok := strings.CutPrefix(v[charLength(v)+1:], " as ")
	return ok && isSimple(strings.TrimSuffix(t, ")"))
}

// charLit writes a character: b'x' as a byte, ('x' as i32) as a rune.
func charLit(v constant.Value, b *types.Basic) string {
	c, _ := constant.Int64Val(v)
	isByte := b.Kind() == types.Uint8
	var text string
	switch r := rune(c); {
	case r == '\'' || r == '\\':
		text = `\` + string(r)
	case r == '\n':
		text = `\n`
	case r == '\r':
		text = `\r`
	case r == '\t':
		text = `\t`
	case r == 0:
		text = `\0`
	case isByte && (r < ' ' || r > '~'):
		text = fmt.Sprintf(`\x%02x`, r)
	case !unicode.IsPrint(r) || unicode.IsMark(r):
		text = fmt.Sprintf(`\u{%x}`, r)
	default:
		text = string(r)
	}
	if isByte {
		return "b'" + text + "'"
	}
	return "('" + text + "' as " + basicType(b) + ")"
}

// floatLit writes a floating-point constant exactly.
func floatLit(v constant.Value, b *types.Basic) string {
	if b.Kind() == types.Float32 {
		f, _ := constant.Float32Val(v)
		return fmtFloat32(f)
	}
	f, _ := constant.Float64Val(v)
	return fmtFloat(f)
}

// fmtFloat writes a float64 so that it reads back to the same value.
func fmtFloat(f float64) string {
	if math.IsInf(f, 1) {
		return "f64::INFINITY"
	}
	if math.IsInf(f, -1) {
		return "f64::NEG_INFINITY"
	}
	s := strconv.FormatFloat(f, 'g', -1, 64)
	if !strings.ContainsAny(s, ".eEn") {
		s += ".0"
	}
	if strings.HasPrefix(s, "-") {
		return "(" + s + "f64)"
	}
	return s + "f64"
}

func fmtFloat32(f float32) string {
	if math.IsInf(float64(f), 1) {
		return "f32::INFINITY"
	}
	if math.IsInf(float64(f), -1) {
		return "f32::NEG_INFINITY"
	}
	s := strconv.FormatFloat(float64(f), 'g', -1, 32)
	if !strings.ContainsAny(s, ".eEn") {
		s += ".0"
	}
	if strings.HasPrefix(s, "-") {
		return "(" + s + "f32)"
	}
	return s + "f32"
}

// ---- Variables (translation_rules.md 1.2).

// readVar reads a variable's value: a copy, as Go's reads are.
func (e *Emitter) readVar(v *types.Var) string {
	name := e.varName(v)
	if e.isGlobal(v) {
		return name + ".load()"
	}
	if e.facts.ShapeOf(v) == facts.Shared {
		return name + ".load()"
	}
	return e.ownedVar(v)
}

func (e *Emitter) isBoxed(v *types.Var) bool {
	return e.facts.ShapeOf(v) == facts.Plain && facts.IsLargeLocal(v)
}

func (e *Emitter) isOnStack(v *types.Var) bool {
	return e.facts.ShapeOf(v) == facts.Plain && !facts.IsLargeLocal(v)
}

func (e *Emitter) ownedVar(v *types.Var) string {
	if e.isBoxed(v) {
		return "*" + e.varName(v)
	}
	return e.varName(v)
}

// borrowVar is a variable as a value to borrow, not copy: for a call
// that only reads it.
func (e *Emitter) borrowVar(v *types.Var) string {
	if e.isGlobal(v) || e.facts.ShapeOf(v) == facts.Shared {
		return "(" + e.readVar(v) + ")"
	}
	return e.varName(v)
}

// writeVar assigns an already-computed value to a variable.
func (e *Emitter) writeVar(v *types.Var, value string) string {
	if e.isGlobal(v) || e.facts.ShapeOf(v) == facts.Shared {
		return e.varName(v) + ".store(" + bare(value) + ")"
	}
	return e.ownedVar(v) + " = " + value
}

func (e *Emitter) varName(v *types.Var) string {
	if e.isGlobal(v) {
		return e.objName(v)
	}
	if e.isReceiver(v) && e.facts.ShapeOf(v) == facts.Plain {
		return "self"
	}
	return e.localName(v)
}

// isGlobal reports a package variable.
func (e *Emitter) isGlobal(v *types.Var) bool {
	return v.Pkg() != nil && v.Parent() == v.Pkg().Scope()
}

func (e *Emitter) isReceiver(v *types.Var) bool {
	return e.fn != nil && e.fn.Sig != nil && e.fn.Sig.Recv() == v
}

// declareVar declares a variable with its first value (3.1).
func (e *Emitter) declareVar(v *types.Var, value string) string {
	name := e.localName(v)
	if v.Name() == "_" && e.resultIndex(v) < 0 {
		return "let _ = " + value + ";\n"
	}
	if e.facts.ShapeOf(v) == facts.Shared {
		if plain := WithoutPlainMarks(value); plain == e.zeroValue(v.Type()) || plain == e.unset(v.Type()) {
			// A new variable of the zero value, made zeroed on the heap
			// when it can be (Ptr::new_zero), not on the stack first.
			return fmt.Sprintf("let %s: Ptr<%s> = Ptr::new_zero();\n", name, e.rustType(v.Type()))
		}
		return fmt.Sprintf("let %s: Ptr<%s> = Ptr::new(%s);\n", name, e.rustType(v.Type()), bare(value))
	}
	if e.isBoxed(v) {
		return fmt.Sprintf("let %s%s: Box<%s> = %s;\n", e.mut(v), name, e.rustType(v.Type()), e.boxed(v.Type(), value))
	}
	return fmt.Sprintf("let %s%s: %s = %s;\n", e.mut(v), name, e.rustType(v.Type()), bare(value))
}

// mut is what a plain variable's declaration needs to assign it again.
func (e *Emitter) mut(v *types.Var) string {
	if e.facts.Reassigned[v] || e.fn != nil && slices.Contains(e.fn.Results, v) && (e.fn.HasDefer || e.hasSharedResult(e.fn)) {
		return "mut "
	}
	return ""
}

func (e *Emitter) boxed(t types.Type, value string) string {
	if plain := WithoutPlainMarks(value); plain == e.zeroValue(t) || plain == e.unset(t) {
		return "Zero::zero()"
	}
	if owner, ok := strings.CutPrefix(value, "*"); ok && isSimple(owner) {
		return owner + ".clone()"
	}
	return "Box::new(" + value + ")"
}

func (e *Emitter) localName(v *types.Var) string {
	if i := e.resultIndex(v); i >= 0 && (v.Name() == "_" || v.Name() == "") {
		// A result without a usable name is a variable too: a bare
		// return and a deferred function read it.
		return fmt.Sprintf("result%d_", i)
	}
	if r := e.hiddenResult(v); r != nil {
		if name := hidingName(v.Name()); e.localName(r) != name {
			return name
		}
		return facts.Spelling(v.Name()) + "_inner_"
	}
	name := localIdent(v.Name())
	if e.pkg != nil && v.Name() != "_" {
		switch e.pkg.Scope().Lookup(v.Name()).(type) {
		case *types.Const, *types.Func, *types.Var:
			name = hidingName(v.Name())
		}
	}
	for s := v.Parent(); s != nil && s != types.Universe; s = s.Parent() {
		tn, ok := s.Lookup(v.Name()).(*types.TypeName)
		if !ok || tn.IsAlias() {
			continue
		}
		if n, ok := tn.Type().(*types.Named); ok {
			if _, record := n.Underlying().(*types.Struct); !record && name == e.objName(tn) {
				return hidingName(v.Name())
			}
		}
	}
	if v.Parent() == nil || v.Name() == "_" || !e.inGotoList(v) {
		return name
	}
	// Declared before the statements that may still name the variable it
	// hides.
	if _, outer := v.Parent().Parent().LookupParent(v.Name(), v.Pos()); outer != nil {
		if o, ok := outer.(*types.Var); ok {
			name = hidingName(v.Name())
			if !e.isGlobal(o) && e.localName(o) == name {
				name += "_"
			}
		}
	}
	return name
}

func (e *Emitter) hiddenResult(v *types.Var) *types.Var {
	if v.Parent() == nil || e.isGlobal(v) {
		return nil
	}
	// Each variable of that name in the scopes around v's, outward.
	for s := v.Parent().Parent(); s != nil; {
		scope, outer := s.LookupParent(v.Name(), v.Pos())
		o, ok := outer.(*types.Var)
		if !ok || e.isGlobal(o) {
			return nil
		}
		for _, f := range e.facts.Funcs {
			for _, r := range f.Results {
				if r == o {
					return o
				}
			}
		}
		s = scope.Parent()
	}
	return nil
}

// resultIndex is the position of v among the results of the function
// being written, or -1.
func (e *Emitter) resultIndex(v *types.Var) int {
	if e.fn == nil || e.fn.Sig == nil {
		return -1
	}
	rs := e.fn.Sig.Results()
	for i := 0; i < rs.Len(); i++ {
		if rs.At(i) == v {
			return i
		}
	}
	return -1
}
