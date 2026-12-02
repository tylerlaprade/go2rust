package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"os"
)

// A method expression called directly, R.Times(r, 3) or (*R).Add(&r, 5),
// is the method call r.Times(3) or (&r).Add(5): Go evaluates the receiver
// and the arguments in the same order either way, and copies a value
// receiver the same way. The main package's such calls are written as
// those method calls before anything else looks at them, so a pointer
// argument, a receiver held in a field and every other method-call path
// apply to them as they are (#593, review on #603).
//
// A call is left as it is, for the method expression's function to be
// called, when its receiver argument's type is not exactly the receiver
// type, as fmt.Stringer.String(n) for an n of another interface type; when
// one call's results are its arguments, R.Times(pair()); when it is the
// call of a defer or go statement, whose receiver Go reads when the call
// runs, defer (*R).Show(p); and when the type operand, which the rewrite
// drops, is needed: when it names something of another package,
// time.Time.IsZero(t), Time.IsZero(t) under a dot import or
// R[time.Duration].M(r), it can be the file's last use of the import; when
// it refers to a variable or a function, R[[len(dep)]byte].M(r), a
// package-level initializer that calls it waits for dep to be initialized
// first; and when the function dereferences a pointer receiver argument,
// (*R).M(p, 1/z) for a method of R, after an argument that can panic.

// rewriteMainMethodExpressionCalls rewrites the main package's direct
// method-expression calls and type-checks the package again. If the
// rewritten package does not type-check, it is left as it was.
func (pl *PackageLoader) rewriteMainMethodExpressionCalls() {
	pkg := pl.mainPkg
	if pkg == nil || pkg.Types == nil || pkg.TypesInfo == nil || len(pkg.Syntax) == 0 {
		return
	}
	undo, ok := rewriteMethodExpressionCalls(pkg.TypesInfo, pkg.Syntax)
	if !ok {
		return
	}
	fileSet := pkg.Fset
	if fileSet == nil {
		fileSet = pl.fileSet
	}
	ti, err := NewTypeInfoWithImporter(pkg.PkgPath, pkg.Syntax, fileSet, pl.projectImporter())
	if err != nil || ti == nil {
		reportMethodExpressionRewriteError(err)
		undo()
		return
	}
	pkg.Types = ti.pkg
	pkg.TypesInfo = ti.info
}

// rewriteMethodExpressionCalls writes the files' direct method-expression
// calls as method calls. It returns a function that puts them back, and
// whether it rewrote any; the caller type-checks the files again.
func rewriteMethodExpressionCalls(info *types.Info, files []*ast.File) (func(), bool) {
	pkg := packageOfDefs(info)
	if pkg == nil {
		return func() {}, false
	}
	type rewrite struct {
		call *ast.CallExpr
		fun  ast.Expr
		args []ast.Expr
	}
	var done []rewrite
	for _, file := range files {
		deferred := map[*ast.CallExpr]bool{}
		ast.Inspect(file, func(n ast.Node) bool {
			switch s := n.(type) {
			case *ast.DeferStmt:
				deferred[s.Call] = true
			case *ast.GoStmt:
				deferred[s.Call] = true
			}
			return true
		})
		ast.Inspect(file, func(n ast.Node) bool {
			call, ok := n.(*ast.CallExpr)
			if !ok || deferred[call] {
				return true
			}
			if fun, args, ok := methodExpressionCallAsMethodCall(info, pkg, call); ok {
				done = append(done, rewrite{call: call, fun: call.Fun, args: call.Args})
				call.Fun = fun
				call.Args = args
			}
			return true
		})
	}
	undo := func() {
		for i := len(done) - 1; i >= 0; i-- {
			done[i].call.Fun = done[i].fun
			done[i].call.Args = done[i].args
		}
	}
	return undo, len(done) > 0
}

// methodExpressionCallAsMethodCall returns the function and the arguments
// of the method call that call, a call of a method expression, is.
func methodExpressionCallAsMethodCall(info *types.Info, pkg *types.Package, call *ast.CallExpr) (ast.Expr, []ast.Expr, bool) {
	if info == nil || call == nil || len(call.Args) == 0 {
		return nil, nil, false
	}
	sel, ok := unwrapParens(call.Fun).(*ast.SelectorExpr)
	if !ok {
		return nil, nil, false
	}
	selection := info.Selections[sel]
	if selection == nil || selection.Kind() != types.MethodExpr {
		return nil, nil, false
	}
	if typeOperandIsNeeded(info, pkg, sel.X) {
		return nil, nil, false
	}
	sig, ok := selection.Type().(*types.Signature)
	if !ok || sig.Params().Len() == 0 {
		return nil, nil, false
	}
	recv := call.Args[0]
	recvType := info.TypeOf(recv)
	if recvType == nil || !types.Identical(recvType, sig.Params().At(0).Type()) {
		return nil, nil, false
	}
	// R.Times(pair()) passes two results; its one argument's type is a
	// tuple, which the check above already turns away.
	// An argument that calls or receives can reach the receiver, through a
	// closure or a pointer, and change it. The function's lowering
	// evaluates every argument before it reads the receiver; a method
	// call's still reads the receiver first (docs/core_model.md).
	for _, arg := range call.Args[1:] {
		if argumentCallsOrReceives(info, arg) {
			return nil, nil, false
		}
	}
	// (*R).M(p, 1/z) for a method M of R dereferences p only once 1/z has
	// been evaluated; the method call p.M(1/z) dereferences it first, so a
	// nil p would panic instead of the division.
	if methodExpressionDereferencesReceiver(selection, sig) {
		for _, arg := range call.Args[1:] {
			if argumentCanPanic(info, arg) {
				return nil, nil, false
			}
		}
	}
	var x ast.Expr = recv
	switch recv.(type) {
	case *ast.Ident, *ast.SelectorExpr, *ast.CallExpr, *ast.IndexExpr, *ast.IndexListExpr, *ast.ParenExpr:
	default:
		x = &ast.ParenExpr{Lparen: recv.Pos(), X: recv, Rparen: recv.End()}
	}
	fun := &ast.SelectorExpr{X: x, Sel: &ast.Ident{NamePos: sel.Sel.NamePos, Name: sel.Sel.Name}}
	return fun, call.Args[1:], true
}

// methodExpressionDereferencesReceiver reports whether a method expression
// takes a pointer receiver argument for a method declared on the value,
// which its function dereferences.
func methodExpressionDereferencesReceiver(selection *types.Selection, sig *types.Signature) bool {
	method, ok := selection.Obj().(*types.Func)
	if !ok {
		return false
	}
	methodSig, ok := method.Type().(*types.Signature)
	if !ok || methodSig.Recv() == nil {
		return false
	}
	_, argIsPointer := types.Unalias(sig.Params().At(0).Type()).(*types.Pointer)
	_, recvIsPointer := types.Unalias(methodSig.Recv().Type()).(*types.Pointer)
	return argIsPointer && !recvIsPointer
}

// argumentCanPanic reports whether evaluating arg can panic: it divides by
// a value that is not a constant, indexes, slices, dereferences a pointer
// explicitly or through a field selector, or asserts a type.
func argumentCanPanic(info *types.Info, arg ast.Expr) bool {
	found := false
	ast.Inspect(arg, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.BinaryExpr:
			if n.Op == token.QUO || n.Op == token.REM {
				if tv, ok := info.Types[n.Y]; !ok || tv.Value == nil {
					found = true
				}
			}
		case *ast.IndexExpr, *ast.IndexListExpr:
			if tv, ok := info.Types[n.(ast.Expr)]; !ok || !tv.IsType() {
				found = true
			}
		case *ast.SliceExpr, *ast.StarExpr, *ast.TypeAssertExpr:
			found = true
		case *ast.SelectorExpr:
			if selection := info.Selections[n]; selection != nil && selection.Indirect() {
				found = true
			}
		}
		return !found
	})
	return found
}

// argumentCallsOrReceives reports whether evaluating arg calls a function or
// receives from a channel. A conversion calls nothing, and a function
// literal runs nothing until it is called.
func argumentCallsOrReceives(info *types.Info, arg ast.Expr) bool {
	found := false
	ast.Inspect(arg, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.CallExpr:
			if tv, ok := info.Types[unwrapParens(n.Fun)]; ok && tv.IsType() {
				return true
			}
			found = true
		case *ast.UnaryExpr:
			if n.Op == token.ARROW {
				found = true
			}
		}
		return !found
	})
	return found
}

// reportMethodExpressionRewriteError says why the rewritten package did not
// type-check, so the method expressions are left as they were.
func reportMethodExpressionRewriteError(err error) {
	if err != nil {
		fmt.Fprintf(os.Stderr, "Warning: method expression calls kept as written; the rewrite did not type-check: %v\n", err)
	}
}

// typeOperandIsNeeded reports whether a method expression's type operand
// names something of a package other than pkg, a package name included, or
// refers to a variable or a function. Dropping such an operand can leave an
// import unused or take away an initialization dependency.
func typeOperandIsNeeded(info *types.Info, pkg *types.Package, operand ast.Expr) bool {
	needed := false
	ast.Inspect(operand, func(n ast.Node) bool {
		if needed {
			return false
		}
		ident, ok := n.(*ast.Ident)
		if !ok {
			return true
		}
		switch obj := info.Uses[ident].(type) {
		case nil:
		case *types.PkgName, *types.Var, *types.Func:
			// A function, as a variable, orders the package's
			// initialization when the operand refers to it.
			needed = true
		default:
			needed = obj.Pkg() != nil && obj.Pkg() != pkg
		}
		return !needed
	})
	return needed
}

// packageOfDefs returns the package the objects info defines belong to.
func packageOfDefs(info *types.Info) *types.Package {
	if info == nil {
		return nil
	}
	for _, obj := range info.Defs {
		if obj != nil && obj.Pkg() != nil {
			return obj.Pkg()
		}
	}
	return nil
}
