package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"

	"go2rust/facts"
)

func (e *Emitter) declareTyped(v *types.Var, value string) string {
	if v.Name() == "_" || e.isBoxed(v) {
		return e.declareVar(v, value)
	}
	if e.facts.ShapeOf(v) == facts.Shared {
		return fmt.Sprintf("let %s = Ptr::new(%s);\n", e.localName(v), bare(value))
	}
	return fmt.Sprintf("let %s%s = %s;\n", e.mut(v), e.localName(v), bare(value))
}

func (e *Emitter) declareUnset(v *types.Var) string {
	value := e.unset(v.Type())
	if e.facts.ShapeOf(v) == facts.Shared || value == "nil()" || value == "Zero::zero()" || isNumber(bare(value)) {
		return e.declareVar(v, value)
	}
	return e.declareTyped(v, value)
}

func (e *Emitter) namesType(x ast.Expr, target types.Type) bool {
	x = unparen(x)
	if isNilExpr(e, x) {
		return false
	}
	if isInterface(target) && !isInterface(e.typeOf(x)) {
		return true
	}
	if value := e.convert(x, target); e.facts.Types.Types[x].Value != nil {
		return e.given(x, target) == value || isNewtype(target)
	}
	switch x := x.(type) {
	case *ast.Ident:
		_, variable := e.facts.Types.ObjectOf(x).(*types.Var)
		return variable
	case *ast.SelectorExpr:
		return !e.namesFunc(x)
	case *ast.IndexExpr:
		return !e.isInstance(x)
	case *ast.CompositeLit:
		return e.literalNamesType(x)
	case *ast.UnaryExpr:
		if lit, ok := unparen(x.X).(*ast.CompositeLit); ok && x.Op == token.AND {
			return e.literalNamesType(lit)
		}
		return true
	case *ast.CallExpr:
		return !e.isInstance(x.Fun) && !e.isMake(x)
	case *ast.BinaryExpr, *ast.StarExpr, *ast.SliceExpr, *ast.TypeAssertExpr:
		return true
	case *ast.FuncLit, *ast.IndexListExpr:
		return false
	default:
		panic(fmt.Sprintf("rules: a value of an unknown kind of expression: %T", x))
	}
}

func (e *Emitter) namesFunc(x *ast.SelectorExpr) bool {
	_, ok := e.facts.Types.Uses[x.Sel].(*types.Func)
	return ok
}

func (e *Emitter) isMake(x *ast.CallExpr) bool {
	id, ok := unparen(x.Fun).(*ast.Ident)
	if !ok {
		return false
	}
	b, ok := e.facts.Types.Uses[id].(*types.Builtin)
	return ok && b.Name() == "make"
}

func (e *Emitter) literalNamesType(x *ast.CompositeLit) bool {
	t := e.typeOf(x)
	if n, ok := types.Unalias(t).(*types.Named); ok && n.TypeArgs().Len() > 0 {
		return false
	}
	_, record := core(t).(*types.Struct)
	return record && !strings.HasPrefix(e.rustType(t), "(")
}
