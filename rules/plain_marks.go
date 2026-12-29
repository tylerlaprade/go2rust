package rules

import (
	"go/ast"
	"go/types"
	"strings"
)

const (
	plainMark = "/*\x01="

	CopyMark   = plainMark + "copy*/"
	TextMark   = plainMark + "text*/"
	MapMark    = plainMark + "map*/"
	DivideMark = plainMark + "divide*/"
)

func (e *Emitter) copyMark(x ast.Expr) string {
	if e.facts.Types.Types[x].Type != nil && holdsText(e.typeOf(x)) {
		return CopyMark
	}
	return ""
}

func typeMark(t types.Type) string {
	if holdsText(t) {
		return CopyMark
	}
	return ""
}

func (e *Emitter) textMark(t types.Type) string {
	if isString(t) {
		return TextMark
	}
	return ""
}

func (e *Emitter) divisionMark(t types.Type) string {
	if b, ok := core(t).(*types.Basic); ok && b.Info()&(types.IsFloat|types.IsUnsigned) != 0 {
		return DivideMark
	}
	return ""
}

func holdsText(t types.Type) bool {
	switch t := t.Underlying().(type) {
	case *types.Basic:
		return t.Info()&types.IsString != 0
	case *types.Array:
		return holdsText(t.Elem())
	case *types.Struct:
		for f := range t.Fields() {
			if holdsText(f.Type()) {
				return true
			}
		}
	}
	return false
}

func WithoutPlainMarks(rust string) string {
	if !strings.Contains(rust, plainMark) {
		return rust
	}
	return strings.NewReplacer(CopyMark, "", TextMark, "", MapMark, "", DivideMark, "").Replace(rust)
}
