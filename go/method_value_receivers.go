package main

import (
	"go/ast"
	"go/token"
	"go/types"
)

// valueMethodReceivers caches valueMethodReceiverSelector's selectors, so
// a method value written twice is type-checked once. Reset per file.
var valueMethodReceivers = map[*ast.SelectorExpr]*ast.SelectorExpr{}

// valueMethodReceiverDerefs are the dereferences those selectors end their
// receivers with. They read Go's copy of the pointee, as `v := *p` does,
// although a selector reads through them (isStorageDeref).
var valueMethodReceiverDerefs = map[ast.Expr]bool{}

// valueMethodReceiverSelector returns x.M, whose method M has a value
// receiver, as r.M, with r the value Go copies into the receiver: x with
// the embedded fields M is promoted through followed, and the pointer the
// path ends at dereferenced. Go copies that value when the method value is
// made, or when a defer or go statement runs (the spec's "the receiver is
// evaluated and saved"); reading x and following its pointers when the
// method runs saw the writes made in between. The new selector is
// type-checked in sel's scope, so every expression in it has its types.
//
// It reports false for a method with a pointer receiver, which shares the
// pointee, for an interface method, and for a method of a type declared in
// another package, whose embedded fields can be unexported. A receiver with
// a function literal in it is left alone: type-checking it again would give
// the literal's parameters new objects.
func valueMethodReceiverSelector(sel *ast.SelectorExpr) (*ast.SelectorExpr, bool) {
	if cached, ok := valueMethodReceivers[sel]; ok {
		return cached, cached != nil
	}
	rewritten := buildValueMethodReceiverSelector(sel)
	valueMethodReceivers[sel] = rewritten
	return rewritten, rewritten != nil
}

func buildValueMethodReceiverSelector(sel *ast.SelectorExpr) *ast.SelectorExpr {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || typeInfo.pkg == nil || sel == nil {
		return nil
	}
	selection, ok := typeInfo.info.Selections[sel]
	if !ok || selection.Kind() != types.MethodVal {
		return nil
	}
	if !methodHasLocalValueReceiver(selection, typeInfo.pkg) || containsFuncLit(sel.X) {
		return nil
	}
	path := selection.Index()
	recv := sel.X
	typ := selection.Recv()
	for _, index := range path[:len(path)-1] {
		if ptr, ok := types.Unalias(typ).(*types.Pointer); ok {
			typ = ptr.Elem()
		}
		st, ok := types.Unalias(typ).Underlying().(*types.Struct)
		if !ok || index < 0 || index >= st.NumFields() {
			return nil
		}
		field := st.Field(index)
		recv = &ast.SelectorExpr{X: recv, Sel: &ast.Ident{NamePos: sel.Sel.Pos(), Name: field.Name()}}
		typ = field.Type()
	}
	if _, ok := types.Unalias(typ).(*types.Pointer); ok {
		star := &ast.StarExpr{Star: sel.Sel.Pos(), X: recv}
		valueMethodReceiverDerefs[star] = true
		recv = star
	}
	if recv == sel.X {
		if star, ok := unwrapParens(recv).(*ast.StarExpr); ok {
			// (*p).M as written copies the pointee too.
			valueMethodReceiverDerefs[star] = true
		}
		return sel
	}
	rewritten := &ast.SelectorExpr{X: recv, Sel: &ast.Ident{NamePos: sel.Sel.Pos(), Name: sel.Sel.Name}}
	if err := types.CheckExpr(token.NewFileSet(), typeInfo.pkg, sel.Pos(), rewritten, typeInfo.info); err != nil {
		return nil
	}
	if s, ok := typeInfo.info.Selections[rewritten]; !ok || s.Kind() != types.MethodVal || s.Obj() != selection.Obj() {
		return nil
	}
	return rewritten
}

// methodHasLocalValueReceiver reports whether the method selection selects
// has a value receiver of a concrete type declared in pkg.
func methodHasLocalValueReceiver(selection *types.Selection, pkg *types.Package) bool {
	fn, ok := selection.Obj().(*types.Func)
	if !ok || fn.Pkg() != pkg {
		return false
	}
	sig, ok := fn.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return false
	}
	recvType := sig.Recv().Type()
	if _, ok := types.Unalias(recvType).(*types.Pointer); ok {
		return false
	}
	if _, ok := types.Unalias(recvType).(*types.TypeParam); ok {
		return false
	}
	return !types.IsInterface(recvType)
}

// methodValueReadsThroughPointer reports whether x.M reaches its receiver
// through a pointer: x is one, an embedded field on the way is, or x is
// written *p.
func methodValueReadsThroughPointer(sel *ast.SelectorExpr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	selection, ok := typeInfo.info.Selections[sel]
	if !ok || selection.Kind() != types.MethodVal {
		return false
	}
	_, star := unwrapParens(sel.X).(*ast.StarExpr)
	return star || selection.Indirect()
}

func containsFuncLit(expr ast.Expr) bool {
	found := false
	ast.Inspect(expr, func(n ast.Node) bool {
		if _, ok := n.(*ast.FuncLit); ok {
			found = true
		}
		return !found
	})
	return found
}

// hoistStatementCallReceiver evaluates the receiver of x.M(...), the call
// of a defer or go statement, at the statement, as Go evaluates the method
// value there: `__go_call_arg_N := r` declares it, and the call returned
// calls M on that. r is the value valueMethodReceiverSelector finds for a
// method with a value receiver, and x itself, the interface value or the
// pointer, for a method of an interface or with a pointer receiver. A
// variable receiver needs none of it: the statement copies the variable
// already.
func hoistStatementCallReceiver(sel *ast.SelectorExpr, declare func(arg ast.Expr) *ast.Ident) (*ast.SelectorExpr, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return nil, false
	}
	selection, ok := typeInfo.info.Selections[sel]
	if !ok || selection.Kind() != types.MethodVal {
		return nil, false
	}
	_, isIdent := unwrapParens(sel.X).(*ast.Ident)
	if isIdent && len(selection.Index()) == 1 && !selection.Indirect() {
		return nil, false
	}
	rewritten, ok := valueMethodReceiverSelector(sel)
	if !ok {
		rewritten, ok = sharedReceiverSelector(sel, selection, isIdent)
		if !ok {
			return nil, false
		}
	}
	use := declare(rewritten.X)
	call := &ast.SelectorExpr{X: use, Sel: rewritten.Sel}
	typeInfo.info.Selections[call] = typeInfo.info.Selections[rewritten]
	if tv, ok := typeInfo.info.Types[rewritten]; ok {
		typeInfo.info.Types[call] = tv
	}
	return call, true
}

// sharedReceiverSelector returns sel when the receiver its method gets is
// x's own value, which the statement evaluates as it is: an interface
// value, for a method of one of the package's interfaces, or a pointer, for
// a method of the package with a pointer receiver that x, a pointer,
// selects directly. A variable x is copied by the statement already.
func sharedReceiverSelector(sel *ast.SelectorExpr, selection *types.Selection, isIdent bool) (*ast.SelectorExpr, bool) {
	typeInfo := GetTypeInfo()
	if isIdent || len(selection.Index()) != 1 || typeInfo == nil {
		return nil, false
	}
	fn, ok := selection.Obj().(*types.Func)
	if !ok || fn.Pkg() != typeInfo.pkg {
		return nil, false
	}
	sig, ok := fn.Type().(*types.Signature)
	if !ok || sig.Recv() == nil {
		return nil, false
	}
	recvType := selection.Recv()
	if types.IsInterface(sig.Recv().Type()) {
		if _, isTypeParam := types.Unalias(recvType).(*types.TypeParam); isTypeParam || !types.IsInterface(recvType) {
			return nil, false
		}
		return sel, true
	}
	if _, ok := types.Unalias(sig.Recv().Type()).(*types.Pointer); !ok {
		return nil, false
	}
	if _, ok := types.Unalias(recvType).(*types.Pointer); !ok {
		return nil, false
	}
	return sel, true
}
