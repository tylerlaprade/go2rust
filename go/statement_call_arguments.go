package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"
)

// statementCallArgumentCount numbers the temporaries
// hoistStatementCallArguments declares, so each has a name of its own.
var statementCallArgumentCount int

// hoistStatementCallArguments evaluates the arguments of the call a defer
// or go statement makes, as Go does at the statement: each argument that
// could read a different value later, a field, an element or a call, is
// declared as a variable of its type before the statement, as
// `__go_call_arg_N := arg` declares it, and the call that the deferred
// closure or the goroutine makes reads that variable. It returns the call
// with those arguments replaced, or call itself when no argument needs it.
func hoistStatementCallArguments(out *strings.Builder, call *ast.CallExpr, fnType *ast.FuncType, fileSet *token.FileSet) *ast.CallExpr {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil || call == nil {
		return call
	}
	if _, isFuncLit := unwrapParens(call.Fun).(*ast.FuncLit); isFuncLit {
		// defer func(x T) { ... }(y) captures its arguments already.
		return call
	}
	if typeInfo.IsTypeConversion(call) {
		return call
	}
	if len(call.Args) == 1 {
		// f(g()) with g returning several values passes them all.
		if _, isTuple := typeInfo.GetType(call.Args[0]).(*types.Tuple); isTuple {
			return call
		}
	}
	declare := func(arg ast.Expr) *ast.Ident {
		statementCallArgumentCount++
		name := fmt.Sprintf("__go_call_arg_%d", statementCallArgumentCount)
		obj := types.NewVar(arg.Pos(), typeInfo.pkg, name, typeInfo.GetType(arg))
		def := &ast.Ident{NamePos: arg.Pos(), Name: name}
		use := &ast.Ident{NamePos: arg.Pos(), Name: name}
		typeInfo.info.Defs[def] = obj
		typeInfo.info.Uses[use] = obj
		TranspileStatementSimple(out, &ast.AssignStmt{Lhs: []ast.Expr{def}, TokPos: arg.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{arg}}, fnType, fileSet)
		out.WriteString("\n    ")
		return use
	}
	var hoisted *ast.CallExpr
	copyCall := func() {
		if hoisted != nil {
			return
		}
		copied := *call
		copied.Args = append([]ast.Expr(nil), call.Args...)
		hoisted = &copied
		if tv, ok := typeInfo.info.Types[call]; ok {
			typeInfo.info.Types[hoisted] = tv
		}
	}
	// Go evaluates the function value first: defer trace("f")() calls
	// trace at the defer statement, and defer fns[0]() calls the func
	// fns[0] holds then.
	if statementCallFuncValueNeedsHoisting(call.Fun) {
		copyCall()
		hoisted.Fun = declare(call.Fun)
		for i, arg := range call.Args {
			if statementCallArgumentNeedsHoisting(arg, typeInfo.GetType(arg)) {
				hoisted.Args[i] = declare(arg)
			}
		}
		return hoisted
	}
	// Go evaluates the receiver first, then the arguments.
	if sel, ok := unwrapParens(call.Fun).(*ast.SelectorExpr); ok {
		if fun, ok := hoistStatementCallReceiver(sel, declare); ok {
			copyCall()
			hoisted.Fun = fun
		}
	}
	for i, arg := range call.Args {
		argType := typeInfo.GetType(arg)
		if !statementCallArgumentNeedsHoisting(arg, argType) {
			continue
		}
		use := declare(arg)
		copyCall()
		hoisted.Args[i] = use
	}
	if hoisted == nil {
		return call
	}
	return hoisted
}

// statementCallFuncValueNeedsHoisting reports whether fun, the function of
// a deferred or go call, is a func value computed by an expression that can
// give another value when the call runs: a call that returns a func, an
// element of a slice, array or map of funcs, or a func-typed field.
func statementCallFuncValueNeedsHoisting(fun ast.Expr) bool {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return false
	}
	if !isFunctionSignatureType(typeInfo.GetType(fun)) {
		return false
	}
	switch e := unwrapParens(fun).(type) {
	case *ast.CallExpr:
		return !typeInfo.IsTypeConversion(e)
	case *ast.IndexExpr:
		// f[int] instantiates a generic function.
		base := unwrapParens(e.X)
		if sel, ok := base.(*ast.SelectorExpr); ok {
			base = sel.Sel
		}
		if ident, ok := base.(*ast.Ident); ok {
			if _, isInstance := typeInfo.info.Instances[ident]; isInstance {
				return false
			}
		}
		return true
	case *ast.SelectorExpr:
		selection, ok := typeInfo.info.Selections[e]
		return ok && selection.Kind() == types.FieldVal
	}
	return false
}

// statementCallArgumentNeedsHoisting reports whether arg, an argument of a
// deferred or go call, can read a different value when the call runs than
// at the statement. A constant can't, and a variable is copied at the
// statement already; a function literal, a function value or a channel
// names what it would name then, and nil is nil.
func statementCallArgumentNeedsHoisting(arg ast.Expr, argType types.Type) bool {
	if argType == nil || isConstantExpression(arg) {
		return false
	}
	if ident, ok := unwrapParens(arg).(*ast.Ident); ok && isPackageGlobalIdent(ident) {
		// A package-level variable can be assigned before the call runs,
		// and a goroutine can't capture it as a local.
		return true
	}
	if _, isTuple := argType.(*types.Tuple); isTuple {
		return false
	}
	if basic, ok := types.Unalias(argType).(*types.Basic); ok && basic.Info()&types.IsUntyped != 0 {
		return false
	}
	if sel, ok := unwrapParens(arg).(*ast.SelectorExpr); ok && isTypedMethodValueSelector(sel) {
		// x.M binds its receiver when it is evaluated.
		return true
	}
	switch types.Unalias(argType).Underlying().(type) {
	case *types.Signature, *types.Chan:
		// A func value or a channel names the same function or channel
		// when the call runs, unless the place it came from is assigned
		// meanwhile; a channel variable is held bare, which a declared
		// temporary isn't.
		return false
	}
	switch e := unwrapParens(arg).(type) {
	case *ast.Ident, *ast.FuncLit, *ast.BasicLit:
		return false
	case *ast.UnaryExpr:
		// &x points at x whenever it is taken; &T{...} is a new value
		// either way.
		return e.Op != token.AND
	}
	return true
}
