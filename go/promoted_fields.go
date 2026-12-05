package main

import (
	"go/ast"
	"go/token"
	"go/types"
)

// desugarPromotedFields writes each field that a struct embedded by value
// promotes, x.Tags, as the path to it, x.Base.Tags. The translation reads
// a path's cells with shared borrows and takes a mutable one only where it
// writes, but it read a promoted field as written through mutable borrows,
// which a cell read earlier in the same expression still held:
// x.ID + len(x.Tags) panicked with "already borrowed". A path through an
// embedded pointer, which may be nil, through an embedded generic instance,
// or one the package cannot name is left as written, as is one whose
// operand has a function literal, which is not type-checked twice.
func desugarPromotedFields(info *types.Info, files []*ast.File) {
	if info == nil || len(info.Selections) == 0 {
		return
	}
	pkg := packageOfDefs(info)
	if pkg == nil {
		return
	}
	for _, file := range files {
		var sels []*ast.SelectorExpr
		ast.Inspect(file, func(n ast.Node) bool {
			if sel, ok := n.(*ast.SelectorExpr); ok {
				sels = append(sels, sel)
			}
			return true
		})
		// An operand's selectors come after the selector they are in, so
		// the innermost path is written first.
		for i := len(sels) - 1; i >= 0; i-- {
			desugarPromotedField(info, pkg, sels[i])
		}
	}
}

func desugarPromotedField(info *types.Info, pkg *types.Package, sel *ast.SelectorExpr) {
	selection := info.Selections[sel]
	if selection == nil || selection.Kind() != types.FieldVal || len(selection.Index()) < 2 || containsFuncLit(sel.X) {
		return
	}
	x := sel.X
	typ := selection.Recv()
	if ptr, ok := types.Unalias(typ).(*types.Pointer); ok {
		typ = ptr.Elem()
	}
	for _, index := range selection.Index()[:len(selection.Index())-1] {
		st, ok := types.Unalias(typ).Underlying().(*types.Struct)
		if !ok || index < 0 || index >= st.NumFields() {
			return
		}
		field := st.Field(index)
		if _, isPointer := types.Unalias(field.Type()).Underlying().(*types.Pointer); isPointer {
			return
		}
		if named, ok := types.Unalias(field.Type()).(*types.Named); ok && named.TypeArgs().Len() > 0 {
			// An embedded instance such as Cache[string] is written as a
			// type of its own for its promoted fields, which naming it
			// would not be.
			return
		}
		x = &ast.SelectorExpr{X: x, Sel: &ast.Ident{NamePos: sel.Sel.Pos(), Name: field.Name()}}
		typ = field.Type()
	}
	explicit := &ast.SelectorExpr{X: x, Sel: &ast.Ident{NamePos: sel.Sel.Pos(), Name: sel.Sel.Name}}
	if err := types.CheckExpr(token.NewFileSet(), pkg, sel.Pos(), explicit, info); err != nil {
		return
	}
	direct := info.Selections[explicit]
	if direct == nil || direct.Obj() != selection.Obj() || len(direct.Index()) != 1 {
		return
	}
	sel.X = x
	info.Selections[sel] = direct
	if tv, ok := info.Types[explicit]; ok {
		info.Types[sel] = tv
	}
	delete(info.Selections, explicit)
	delete(info.Types, explicit)
}
