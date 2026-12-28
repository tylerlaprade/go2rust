package rules

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"strings"
	"unicode"
)

func (e *Emitter) PlainProgram(f *ast.File) string {
	var b strings.Builder
	b.WriteString(packageMark(f.Package))
	for _, d := range f.Decls {
		e.tmp = 0
		if d, ok := d.(*ast.FuncDecl); ok {
			out := strings.Replace(e.funcDecl(d), "pub fn main_go()", "pub fn main()", 1)
			b.WriteString(strings.Replace(out, "pub fn ", "fn ", 1))
		}
	}
	return b.String()
}

func (e *Emitter) println(x *ast.CallExpr) string {
	var text strings.Builder
	var values string
	for i, arg := range x.Args {
		if i > 0 {
			text.WriteString(" ")
		}
		if shown, ok := e.shownText(arg); ok {
			text.WriteString(strings.NewReplacer("{", "{{", "}", "}}").Replace(shown))
			continue
		}
		value := bare(e.expr(arg))
		if isOneName(value) {
			text.WriteString("{" + value + "}")
			continue
		}
		text.WriteString("{}")
		values += ", " + value
	}
	if text.Len() == 0 {
		return "println!()"
	}
	return fmt.Sprintf("println!(%s%s)", rustStrLit(text.String()), values)
}

func (e *Emitter) shownText(x ast.Expr) (string, bool) {
	v := e.facts.Types.Types[x].Value
	if v == nil {
		return "", false
	}
	switch v.Kind() {
	case constant.String:
		return constant.StringVal(v), true
	case constant.Bool:
		return v.String(), true
	}
	digits := unparen(x)
	if negative, ok := digits.(*ast.UnaryExpr); ok && negative.Op == token.SUB {
		digits = unparen(negative.X)
	}
	if _, ok := digits.(*ast.BasicLit); ok {
		return constant.ToInt(v).ExactString(), true
	}
	return "", false
}

func isOneName(rust string) bool {
	return !strings.ContainsFunc(rust, func(r rune) bool { return r != '_' && !isLetterOrDigit(r) }) && !unicode.IsDigit(rune(rust[0]))
}
