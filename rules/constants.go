package rules

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

// constOperation is a constant of the integer type t as x computes it,
// 3 * time::Hour.0, from numbers, characters and the package's or another's
// constants of that type (4.1). Rust computes it in the type, where Go
// computes it exactly, so every part has to fit the type.
func (e *Emitter) constOperation(x ast.Expr, t types.Type) (string, bool) {
	b, ok := core(t).(*types.Basic)
	if !ok || isTypeParam(t) || b.Info()&types.IsInteger == 0 {
		return "", false
	}
	switch unparen(x).(type) {
	case *ast.BinaryExpr, *ast.CallExpr:
	case *ast.UnaryExpr:
		if _, number := unparen(unparen(x).(*ast.UnaryExpr).X).(*ast.BasicLit); number {
			return "", false
		}
	default:
		return "", false
	}
	v, ok := e.constPart(unparen(x), t)
	if !ok {
		return "", false
	}
	if isNewtype(t) {
		return e.wrap(v, t), true
	}
	return "(" + suffixed(v, b) + ")", true
}

func (e *Emitter) constPart(x ast.Expr, t types.Type) (string, bool) {
	tv, b := e.facts.Types.Types[x], core(t).(*types.Basic)
	if tv.Value == nil || !isIntegerConst(tv) || !fits(tv.Value, b) {
		return "", false
	}
	if of, ok := tv.Type.(*types.Basic); !types.Identical(tv.Type, t) && (!ok || of.Info()&types.IsUntyped == 0) {
		return "", false
	}
	switch x := x.(type) {
	case *ast.ParenExpr:
		v, ok := e.constPart(x.X, t)
		return "(" + v + ")", ok
	case *ast.BasicLit:
		if x.Kind == token.CHAR && !isNewtype(t) {
			return charLit(tv.Value, b), true
		}
		return strings.TrimSuffix(intLit(tv.Value, b), basicType(b)), x.Kind == token.INT
	case *ast.Ident, *ast.SelectorExpr:
		name, ok := e.constName(x, t)
		if isNewtype(t) {
			name += ".0"
		}
		return name, ok
	case *ast.CallExpr:
		if len(x.Args) != 1 || !e.facts.Types.Types[x.Fun].IsType() {
			return "", false
		}
		v, ok := e.constPart(x.Args[0], t)
		if bindingOf(x.Args[0]) > 0 {
			v = "(" + v + ")"
		}
		return v, ok
	case *ast.UnaryExpr:
		v, ok := e.constPart(x.X, t)
		switch x.Op {
		case token.SUB:
			return "-" + v, ok && b.Info()&types.IsUnsigned == 0
		case token.XOR:
			return "!" + v, ok
		case token.ADD:
			return v, ok
		}
	case *ast.BinaryExpr:
		return e.constBinary(x, t)
	}
	return "", false
}

func (e *Emitter) constBinary(x *ast.BinaryExpr, t types.Type) (string, bool) {
	l, ok := e.constPart(x.X, t)
	if !ok {
		return "", false
	}
	of := t
	if x.Op == token.SHL || x.Op == token.SHR {
		// Rust refuses a count of the type's width or more.
		count, exact := constant.Int64Val(constant.ToInt(e.facts.Types.Types[x.Y].Value))
		if !exact || count >= int64(bitsOf(core(t).(*types.Basic))) {
			return "", false
		}
		of = e.constType(x.Y)
	}
	r, ok := e.constPart(x.Y, of)
	if !ok {
		return "", false
	}
	if (x.Op == token.SHL || x.Op == token.SHR) && isArithmetic(r) && !isSmallSum(r) {
		r = suffixed(r, core(of).(*types.Basic))
	}
	if bindingOf(x.X) > 0 {
		l = "(" + l + ")"
	}
	if bindingOf(x.Y) > 0 {
		r = "(" + r + ")"
	}
	switch x.Op {
	case token.ADD, token.SUB, token.MUL, token.QUO, token.REM, token.AND, token.OR, token.XOR, token.SHL, token.SHR:
		return bare(e.operation(x, l, r)), true
	case token.AND_NOT:
		return leftOperand(x, l) + " & !" + r, true
	}
	return "", false
}

// constType is the type of a shift's count: the one its constant was
// declared with, which go/types makes uint where it has none.
func (e *Emitter) constType(x ast.Expr) types.Type {
	t := e.typeOf(x)
	if b, ok := t.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
		return types.Default(t)
	}
	return t
}

func isIntegerConst(tv types.TypeAndValue) bool {
	b, ok := core(tv.Type).(*types.Basic)
	return ok && b.Info()&types.IsInteger != 0
}

func bitsOf(b *types.Basic) int {
	switch b.Kind() {
	case types.Int8, types.Uint8:
		return 8
	case types.Int16, types.Uint16:
		return 16
	case types.Int32, types.Uint32:
		return 32
	}
	return 64
}

func fits(v constant.Value, b *types.Basic) bool {
	v = constant.ToInt(v)
	if b.Info()&types.IsUnsigned != 0 {
		return constant.Sign(v) >= 0 && constant.BitLen(v) <= bitsOf(b)
	}
	if constant.Sign(v) < 0 {
		v = constant.UnaryOp(token.XOR, v, 0)
	}
	return constant.BitLen(v) < bitsOf(b)
}

// arithmetic is the operands, bare of their signs and parentheses, and
// the operators of operations on numbers and names alone.
func arithmetic(v string) (operands, operators []string) {
	for i, word := range strings.Split(v, " ") {
		if i%2 == 1 {
			switch word {
			case "+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>":
				operators = append(operators, word)
				continue
			}
			return nil, nil
		}
		word = strings.TrimRight(strings.TrimLeft(word, "-!("), ")")
		if word == "" || strings.ContainsFunc(word, func(r rune) bool { return !isWord(r) }) {
			return nil, nil
		}
		operands = append(operands, word)
	}
	return operands, operators
}

func isWord(r rune) bool {
	return r == '_' || r == ':' || r == '.' || isDigit(r) || r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z'
}

func isDigit(r rune) bool { return r >= '0' && r <= '9' }

// isArithmetic reports operations whose operands all have the type of the
// whole, but for a shift's count.
func isArithmetic(v string) bool {
	operands, operators := arithmetic(v)
	return len(operators) > 0 && len(operands) > len(operators)
}

// isSmallSum reports a count that i32, what Rust takes one without a type
// to be, computes as well.
func isSmallSum(v string) bool {
	operands, operators := arithmetic(v)
	return !slices.ContainsFunc(operands, func(n string) bool { return len(n) > 4 || len(firstNumber(n)) < len(n) }) &&
		!slices.ContainsFunc(operators, func(op string) bool { return op != "+" && op != "-" })
}

// firstNumber is v up to the end of the number it starts with, or "".
func firstNumber(v string) string {
	signs := len(v) - len(strings.TrimLeft(v, "-!("))
	digits := len(v) - signs - len(strings.TrimLeftFunc(v[signs:], isDigit))
	if digits == 0 {
		return ""
	}
	return v[:signs+digits]
}

// suffixed gives the first number of an operation its type where nothing
// else in it does.
func suffixed(v string, b *types.Basic) string {
	operands, operators := arithmetic(v)
	named := slices.ContainsFunc(operands, func(n string) bool { return firstNumber(n) != n })
	shifts := slices.Contains(operators, "<<") || slices.Contains(operators, ">>")
	m := firstNumber(v)
	if m == "" || named && !shifts {
		return v
	}
	return m + basicType(b) + v[len(m):]
}
