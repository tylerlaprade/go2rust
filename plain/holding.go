package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/types"
	"strings"
)

type form int

const (
	itself form = iota
	fixed
	reference
	counted
	lentCounted
	guarded
)

type holding struct {
	form     form
	optional bool
	passing  bool
}

func (e *writer) keep(x ast.Expr, name string) (forget func()) {
	x = ast.Unparen(x)
	e.early[x] = name
	return func() { delete(e.early, x) }
}

func (e *writer) kept(x ast.Expr) string {
	if x == nil {
		return ""
	}
	return e.early[ast.Unparen(x)]
}

func (e *writer) holding(x ast.Expr) holding {
	if e.kept(x) != "" {
		switch {
		case e.refers(x):
			return holding{form: reference, optional: e.optional(x)}
		case e.sharedPointer(e.typ(x)):
			return holding{form: counted, optional: e.optional(x)}
		}
		return holding{}
	}
	x = ast.Unparen(x)
	if e.locked(x) {
		return holding{form: guarded}
	}
	switch tv := e.TypesInfo.Types[x]; {
	case e.sharedPointer(tv.Type):
		return e.pointerHolding(x)
	case tv.Value != nil && tv.Value.Kind() == constant.String && e.textOf(tv.Type) == nil:
		return holding{form: fixed}
	case tv.Value != nil || tv.IsNil():
		return holding{}
	}
	switch v := x.(type) {
	case *ast.Ident:
		obj, _ := e.TypesInfo.ObjectOf(v).(*types.Var)
		switch mode := e.borrows[obj]; {
		case obj == nil:
			return holding{}
		case mode == textLiteral:
			return holding{form: fixed}
		case mode == byRef || e.borrowing[obj]:
			return holding{form: reference}
		case mode == owned:
			return holding{}
		}
	case *ast.IndexExpr:
		if e.items[v] != "" && e.needsClone(e.typ(v)) {
			return holding{form: reference}
		}
		return holding{}
	case *ast.CallExpr:
		if e.functionName(v) == "strings.TrimSpace" || e.givesFixedText(v) {
			return holding{form: fixed}
		}
		return holding{passing: true}
	case *ast.StarExpr:
		if e.lentWhole(v) {
			return holding{form: e.holding(pointee(v)).form}
		}
		return holding{}
	case *ast.SelectorExpr:
		return holding{}
	case *ast.BasicLit, *ast.CompositeLit, *ast.BinaryExpr, *ast.UnaryExpr, *ast.SliceExpr:
		return holding{passing: true}
	}
	e.no(x, fmt.Sprintf("no rule says how Rust holds the value of a %T", x))
	return holding{}
}

func (e *writer) pointerHolding(x ast.Expr) holding {
	h := holding{form: counted, optional: e.optional(x)}
	if e.refers(x) {
		h.form = reference
		return h
	}
	if at := e.boundAt(x); at != nil {
		if !at.owned {
			h.form = lentCounted
		}
		return h
	}
	switch v := x.(type) {
	case *ast.Ident:
		if e.borrows[e.TypesInfo.ObjectOf(v)] == byRef {
			h.form = lentCounted
		}
	case *ast.IndexExpr:
		if e.items[v] != "" {
			h.form = lentCounted
		}
	case *ast.SelectorExpr, *ast.StarExpr:
	case *ast.CallExpr, *ast.UnaryExpr, *ast.CompositeLit:
		h.passing = true
	default:
		e.no(x, fmt.Sprintf("no rule says how Rust holds the pointer of a %T", x))
	}
	return h
}

func (h holding) lent() bool { return h.form != itself && h.form != counted }

func (h holding) stars() string {
	switch h.form {
	case itself, fixed:
		return ""
	case reference, counted, guarded:
		return "*"
	case lentCounted:
		return "**"
	}
	panic(fmt.Sprintf("plain: unchecked form %d", h.form))
}

func (e *writer) proven(x ast.Expr, text string) (string, holding) {
	h := e.holding(x)
	switch {
	case !h.optional:
		return text, h
	case h.form == counted && !h.passing:
		text, h.form = text+".as_ref()", lentCounted
	case h.form == lentCounted:
		text += ".as_ref()"
	}
	h.optional = false
	return text + ".unwrap()", h
}

func (e *writer) certain(x ast.Expr, text string) string {
	text, _ = e.proven(x, text)
	return text
}

func (e *writer) bare(x ast.Expr) string {
	if h := e.holding(x); h.form == guarded || h.form == reference && !e.sharedPointer(e.typ(x)) {
		return "*" + e.expr(x)
	}
	return e.expr(x)
}

func (e *writer) level(x ast.Expr) string {
	if text := e.bare(x); strings.HasPrefix(text, "*") {
		return "(" + text + ")"
	}
	return e.expr(x)
}
