package rules

import (
	"encoding/hex"
	"go/ast"
	"go/constant"
	"go/types"
	"strings"
)

const (
	plainMark = "/*\x01="
	markEnd   = "*/"
	valueMark = plainMark + "value:"
	kindMark  = plainMark + "type:"

	CopyMark   = plainMark + "copy*/"
	TextMark   = plainMark + "text*/"
	MapMark    = plainMark + "map*/"
	DivideMark = plainMark + "divide*/"
	FieldMark  = plainMark + "field*/"
)

func ValueMark(v constant.Value) string {
	return valueMark + hex.EncodeToString([]byte(v.ExactString())) + markEnd
}

func MarkedValue(mark string) (string, bool) {
	value, found := strings.CutPrefix(strings.TrimSuffix(mark, markEnd), valueMark)
	if !found {
		return "", false
	}
	text, err := hex.DecodeString(value)
	return string(text), err == nil
}

func RawText(rust string) string {
	if !strings.HasPrefix(rust, `r"`) && !strings.HasPrefix(rust, "r#") {
		return ""
	}
	return rust[:textLength(rust)]
}

func TextLiteral(s string) string { return rustStrLit(s) }

func constMark(v constant.Value, t types.Type) string {
	b, ok := core(t).(*types.Basic)
	switch {
	case !ok:
		return ""
	case b.Info()&types.IsString != 0:
		return ValueMark(v)
	case b.Info()&types.IsInteger != 0 && constant.Sign(constant.ToInt(v)) >= 0:
		return ValueMark(constant.ToInt(v))
	}
	return ""
}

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
	} else if ok {
		return TypeMark(basicType(b))
	}
	return ""
}

func TypeMark(rust string) string { return kindMark + rust + markEnd }

func MarkedType(mark string) (string, bool) {
	return strings.CutPrefix(strings.TrimSuffix(mark, markEnd), kindMark)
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

func cutPlainMarks(rust string) (text, marks string) {
	text = rust
	for strings.HasSuffix(text, markEnd) {
		at := strings.LastIndex(text, "/*\x01")
		if !strings.HasPrefix(text[at:], plainMark) {
			break
		}
		text = text[:at]
	}
	return text, rust[len(text):]
}

func WithoutPlainMarks(rust string) string {
	var b strings.Builder
	for {
		before, rest, found := strings.Cut(rust, plainMark)
		if !found && b.Len() == 0 {
			return rust
		}
		b.WriteString(before)
		if !found {
			return b.String()
		}
		_, rust, _ = strings.Cut(rest, markEnd)
	}
}
