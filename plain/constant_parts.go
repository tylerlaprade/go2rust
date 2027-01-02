package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"

	"go2rust/rules"
)

type constantParts struct {
	e         *writer
	named     []*types.Const
	suffixing bool
}

func (e *writer) constantOperation(x ast.Expr, t types.Type, inContext bool) string {
	switch v := ast.Unparen(x).(type) {
	case *ast.BinaryExpr, *ast.CallExpr:
	case *ast.UnaryExpr:
		if _, ok := ast.Unparen(v.X).(*ast.BasicLit); ok {
			return ""
		}
	default:
		return ""
	}
	parts := constantParts{e: e}
	text, typed, ok := parts.part(x, t)
	if !ok {
		return ""
	}
	if !typed && !inContext {
		parts.suffixing = true
		text, _, _ = parts.part(x, t)
	}
	for _, c := range parts.named {
		e.constants[c] = true
	}
	return text
}

func (p *constantParts) part(x ast.Expr, t types.Type) (text string, typed, ok bool) {
	tv := p.e.TypesInfo.Types[x]
	if tv.Value == nil || !fits(tv.Value, t) || !is(tv.Type, types.IsInteger) || !untyped(tv.Type) && !types.Identical(tv.Type, t) {
		return "", false, false
	}
	switch x := x.(type) {
	case *ast.ParenExpr:
		text, typed, ok := p.part(x.X, t)
		return "(" + text + ")", typed, ok
	case *ast.BasicLit:
		switch x.Kind {
		case token.INT:
			if p.suffixing {
				p.suffixing = false
				return literal(tv.Value, t), true, true
			}
			return constant.ToInt(tv.Value).ExactString(), false, true
		case token.CHAR:
			text := p.e.characterAs(x, t)
			return text, true, text != ""
		}
	case *ast.Ident, *ast.SelectorExpr:
		if c := p.e.namedConstant(x); c != nil {
			p.named = append(p.named, c)
			return p.e.constantAs(x, c, t), true, is(c.Type(), types.IsInteger)
		}
	case *ast.CallExpr:
		if len(x.Args) != 1 || !p.e.TypesInfo.Types[x.Fun].IsType() {
			return "", false, false
		}
		from := p.e.typ(x.Args[0])
		if untyped(from) || types.Identical(from, t) {
			return p.part(x.Args[0], t)
		}
		if text, typed, ok := p.part(x.Args[0], from); ok && typed {
			return p.e.converted(x, text, from, t), true, true
		}
	case *ast.UnaryExpr:
		text, typed, ok := p.part(x.X, t)
		switch x.Op {
		case token.ADD:
			return text, typed, ok
		case token.SUB:
			return "(-" + text + ")", typed, ok && !is(t, types.IsUnsigned)
		case token.XOR:
			return "(!" + text + ")", typed, ok
		}
	case *ast.BinaryExpr:
		return p.operation(x, t)
	}
	return "", false, false
}

func (p *constantParts) operation(x *ast.BinaryExpr, t types.Type) (string, bool, bool) {
	left, typed, ok := p.part(x.X, t)
	if !ok {
		return "", false, false
	}
	count := x.Op == token.SHL || x.Op == token.SHR
	of := t
	if count {
		of = types.Default(p.e.typ(x.Y))
		n, exact := constant.Uint64Val(constant.ToInt(p.e.TypesInfo.Types[x.Y].Value))
		if !exact || n == 0 || n >= uint64(widthOf(t.Underlying().(*types.Basic))) {
			return "", false, false
		}
	}
	suffixing := p.suffixing
	if count {
		p.suffixing = false
	}
	right, rightTyped, ok := p.part(x.Y, of)
	p.suffixing = suffixing && p.suffixing
	if !ok {
		return "", false, false
	}
	switch x.Op {
	case token.SHL, token.SHR:
	case token.ADD, token.SUB, token.MUL, token.QUO, token.REM, token.AND, token.OR, token.XOR, token.AND_NOT:
		typed = typed || rightTyped
	default:
		return "", false, false
	}
	op := " " + x.Op.String() + " "
	if x.Op == token.AND_NOT {
		op = " & !"
	}
	return p.e.grouped(x, x.Op, left+op+right), typed, true
}

func untyped(t types.Type) bool {
	b, ok := t.(*types.Basic)
	return ok && b.Info()&types.IsUntyped != 0
}

func (e *writer) converted(x ast.Expr, text string, from, to types.Type) string {
	if rules.BasicType(from.Underlying().(*types.Basic)) == rules.BasicType(to.Underlying().(*types.Basic)) {
		return text
	}
	return e.grouped(x, token.TYPE, text+" as "+e.rust(to))
}

func (e *writer) constantAs(x ast.Expr, c *types.Const, t types.Type) string {
	return e.converted(x, e.name(c), types.Default(c.Type()), t)
}

func fits(v constant.Value, t types.Type) bool {
	b, ok := t.Underlying().(*types.Basic)
	if v = constant.ToInt(v); !ok || b.Info()&types.IsInteger == 0 || v.Kind() != constant.Int {
		return false
	}
	if b.Info()&types.IsUnsigned != 0 {
		return constant.Sign(v) >= 0 && constant.BitLen(v) <= widthOf(b)
	}
	if constant.Sign(v) < 0 {
		v = constant.UnaryOp(token.XOR, v, 0)
	}
	return constant.BitLen(v) < widthOf(b)
}

func widthOf(b *types.Basic) int {
	switch rules.BasicType(b) {
	case "i8", "u8":
		return 8
	case "i16", "u16":
		return 16
	case "i32", "u32":
		return 32
	}
	return 64
}

func (e *writer) namesAConstant(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		if part, ok := n.(ast.Expr); ok && e.namedConstant(part) != nil {
			return true
		}
	}
	return false
}

func (e *writer) keepsAName(x ast.Expr) bool {
	t := types.Default(e.typ(x))
	return e.constantNameAs(x, t) != "" || e.namesAConstant(x) && e.constantOperation(x, t, true) != ""
}

func (e *writer) declaredValue(c *types.Const, v *ast.ValueSpec) string {
	t := types.Default(c.Type())
	if e.durations && duration(t) {
		nanos, _ := constant.Int64Val(c.Val())
		return e.wait(nanos)
	}
	i := slices.IndexFunc(v.Names, func(id *ast.Ident) bool { return e.TypesInfo.Defs[id] == c })
	if c.Val().Kind() == constant.String && i < len(v.Values) && writtenOnLines(v.Values[i]) {
		return linesLiteral(constant.StringVal(c.Val()))
	}
	if e.textOf(t) != nil {
		return e.textLiteral(t, constant.StringVal(c.Val()))
	}
	if !is(t, types.IsInteger) {
		if is(t, types.IsFloat) {
			return bareNumber(c.Val(), t)
		}
		return literal(c.Val(), c.Type())
	}
	if i < len(v.Values) {
		x := ast.Unparen(v.Values[i])
		if lit, ok := x.(*ast.BasicLit); ok && lit.Kind == token.CHAR {
			if text := e.characterAs(lit, t); text != "" {
				return text
			}
		}
		if text := e.constantNameAs(x, t); text != "" {
			return text
		}
		if text := e.constantOperation(x, t, true); text != "" {
			return text
		}
	}
	return bareNumber(c.Val(), t)
}
