package main

import (
	"go/ast"
	"go/token"
	"go/types"
)

// desugarDereferencedPointerReceivers writes (*p).M, a method with a
// pointer receiver selected through a dereferenced pointer, as p.M. Go calls
// such a method on &(*p), which is p itself, so (*p).Set(v) changes what p
// points at. The translation read *p as a copy of the struct and called the
// method on the copy, holding p's cell while the arguments were read:
// (*c).Set(c.Value + 1) panicked with "already borrowed", and a method that
// assigned to *c changed the copy only. A selector whose operand has a
// function literal, which is not type-checked twice, is left as written.
func desugarDereferencedPointerReceivers(info *types.Info, files []*ast.File) {
	if info == nil || len(info.Selections) == 0 {
		return
	}
	pkg := packageOfDefs(info)
	if pkg == nil {
		return
	}
	for _, file := range files {
		ast.Inspect(file, func(n ast.Node) bool {
			if sel, ok := n.(*ast.SelectorExpr); ok {
				desugarDereferencedPointerReceiver(info, pkg, sel)
			}
			return true
		})
	}
}

func desugarDereferencedPointerReceiver(info *types.Info, pkg *types.Package, sel *ast.SelectorExpr) {
	selection := info.Selections[sel]
	if selection == nil || selection.Kind() != types.MethodVal || len(selection.Index()) != 1 || selection.Indirect() {
		return
	}
	star, ok := ast.Unparen(sel.X).(*ast.StarExpr)
	if !ok || containsFuncLit(star.X) {
		return
	}
	pointer := ast.Unparen(star.X)
	method, ok := selection.Obj().(*types.Func)
	if !ok {
		return
	}
	sig, ok := method.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return
	}
	if _, pointerReceiver := types.Unalias(sig.Recv().Type()).(*types.Pointer); !pointerReceiver {
		return
	}
	if _, isPointer := types.Unalias(info.TypeOf(pointer)).Underlying().(*types.Pointer); !isPointer {
		return
	}
	direct := &ast.SelectorExpr{X: pointer, Sel: &ast.Ident{NamePos: sel.Sel.Pos(), Name: sel.Sel.Name}}
	if err := types.CheckExpr(token.NewFileSet(), pkg, sel.Pos(), direct, info); err != nil {
		return
	}
	if got := info.Selections[direct]; got == nil || got.Obj() != method || len(got.Index()) != 1 {
		return
	}
	sel.X = pointer
	sel.Sel = direct.Sel
	info.Selections[sel] = info.Selections[direct]
	if tv, ok := info.Types[direct]; ok {
		info.Types[sel] = tv
	}
}
