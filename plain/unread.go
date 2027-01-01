package plain

import (
	"fmt"
	"go/ast"
	"go/types"
	"slices"
)

func (e *writer) nobodyReads(v *ast.ValueSpec) bool {
	d, ok := e.fn.Node.(*ast.FuncDecl)
	if !ok || len(v.Values) > 0 || !e.boxes.functions[e.TypesInfo.Defs[d.Name].(*types.Func)] {
		return false
	}
	named := 0
	for n := range ast.Preorder(d.Body) {
		id, ok := n.(*ast.Ident)
		if !ok || !slices.ContainsFunc(v.Names, func(name *ast.Ident) bool { return e.TypesInfo.Defs[name] == e.TypesInfo.Uses[id] && name.Name != "_" }) {
			continue
		}
		if !e.boxes.unread[id] {
			return false
		}
		named++
	}
	if named == 0 {
		return false
	}
	why := fmt.Sprintf("var %s is never read: it is only returned beside an error, and every caller checks the error first", identsText(v.Names))
	e.leftOut = append(e.leftOut, Refusal{Position: e.Fset.PositionFor(v.Pos(), false), Reason: why})
	return true
}

func identsText(names []*ast.Ident) string {
	text := names[0].Name
	for _, name := range names[1:] {
		text += ", " + name.Name
	}
	return text
}
