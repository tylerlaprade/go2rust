package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"
	"unicode/utf8"

	"go2rust/rules"
)

func (j *judge) character(x ast.Expr) (rune, bool) {
	lit, ok := ast.Unparen(x).(*ast.BasicLit)
	if !ok || lit.Kind != token.CHAR {
		return 0, false
	}
	v, _ := constant.Int64Val(constant.ToInt(j.TypesInfo.Types[lit].Value))
	return rune(v), utf8.ValidRune(rune(v))
}

func characterText(r rune) string {
	text := rules.TextLiteral(string(r))
	text = text[1 : len(text)-1]
	switch text {
	case `\"`:
		text = `"`
	case "'":
		text = `\'`
	}
	return "'" + text + "'"
}

func (e *writer) characterValue(x *ast.BasicLit) rustExpr {
	if r, ok := e.character(x); ok && e.besideACharacter(x) {
		return atom(characterText(r))
	}
	return e.characterAs(x, types.Default(e.typ(x)))
}

func (e *writer) characterAs(x *ast.BasicLit, to types.Type) rustExpr {
	r, ok := e.character(x)
	t, basic := to.Underlying().(*types.Basic)
	switch {
	case !ok || !basic || t.Info()&types.IsInteger == 0:
		return atom("")
	case t.Kind() == types.Uint8:
		if r >= utf8.RuneSelf {
			return atom("")
		}
		if text := characterText(r); !strings.Contains(text, `\u`) {
			return atom("b" + text)
		}
		return atom(fmt.Sprintf(`b'\x%02x'`, r))
	}
	return atom(characterText(r)).cast(rules.BasicType(t))
}

func (e *writer) besideACharacter(x ast.Expr) bool {
	switch at := e.parents[x].(type) {
	case *ast.ParenExpr:
		return e.besideACharacter(at)
	case *ast.BinaryExpr:
		return isComparison(at.Op.String()) && (e.characters[e.object(at.X)] || e.characters[e.object(at.Y)])
	case *ast.CaseClause:
		choice, ok := e.parents[e.parents[at]].(*ast.SwitchStmt)
		return ok && choice.Tag != nil && e.characters[e.object(choice.Tag)]
	}
	return false
}

func (e *writer) planCharacters() {
	e.characters = map[types.Object]bool{}
	for _, f := range e.Syntax {
		for n := range ast.Preorder(f) {
			loop, ok := n.(*ast.RangeStmt)
			if !ok || loop.Tok != token.DEFINE || loop.Value == nil || !is(e.typ(loop.X), types.IsString) {
				continue
			}
			if obj := e.TypesInfo.Defs[loop.Value.(*ast.Ident)]; obj != nil && e.onlyComparedWithCharacters(obj) {
				e.characters[obj] = true
			}
		}
	}
}

func (e *writer) onlyComparedWithCharacters(obj types.Object) bool {
	used := false
	for id, use := range e.TypesInfo.Uses {
		if use != obj {
			continue
		}
		used = true
		if !e.comparedWithACharacter(id) {
			return false
		}
	}
	return used
}

func (e *writer) comparedWithACharacter(x ast.Expr) bool {
	isCharacter := func(x ast.Expr) bool {
		_, ok := e.character(x)
		return ok
	}
	switch at := e.parents[x].(type) {
	case *ast.ParenExpr:
		return e.comparedWithACharacter(at)
	case *ast.BinaryExpr:
		return isComparison(at.Op.String()) && (isCharacter(at.X) || isCharacter(at.Y))
	case *ast.SwitchStmt:
		if at.Tag != x {
			return false
		}
		for _, s := range at.Body.List {
			for _, c := range s.(*ast.CaseClause).List {
				if !isCharacter(c) {
					return false
				}
			}
		}
		return true
	}
	return false
}
