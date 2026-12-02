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
// runs, defer (*R).Show(p); and when the method's type is another
// package's, time.Time.IsZero(t), whose package the rewrite could leave
// unused.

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
			if fun, args, ok := methodExpressionCallAsMethodCall(info, call); ok {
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
func methodExpressionCallAsMethodCall(info *types.Info, call *ast.CallExpr) (ast.Expr, []ast.Expr, bool) {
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
	typeOperand := unwrapParens(sel.X)
	if star, ok := typeOperand.(*ast.StarExpr); ok {
		typeOperand = unwrapParens(star.X)
	}
	if _, qualified := typeOperand.(*ast.SelectorExpr); qualified {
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
	var x ast.Expr = recv
	switch recv.(type) {
	case *ast.Ident, *ast.SelectorExpr, *ast.CallExpr, *ast.IndexExpr, *ast.IndexListExpr, *ast.ParenExpr:
	default:
		x = &ast.ParenExpr{Lparen: recv.Pos(), X: recv, Rparen: recv.End()}
	}
	fun := &ast.SelectorExpr{X: x, Sel: &ast.Ident{NamePos: sel.Sel.NamePos, Name: sel.Sel.Name}}
	return fun, call.Args[1:], true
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
