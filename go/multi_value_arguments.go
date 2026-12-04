package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
)

var multiValueArgumentCounter int

// multiValueArgumentStatement rewrites a statement whose call passes a
// multi-value call as all its arguments, g(f()), such as
// fmt.Println(divmod(7, 3)) or a.add(pair()), into the statements that
// bind f's results, `__go_mv_N_0, __go_mv_N_1 := f()`, and the original
// with g(__go_mv_N_0, __go_mv_N_1). Go evaluates f() before g's call, so binding its results
// first keeps the order. The statement is an expression statement, a
// return, or an assignment to plain names whose right side is that call;
// anything else is left alone, since moving f() ahead of other operands
// would change the order.
func multiValueArgumentStatement(stmt ast.Stmt) ([]ast.Stmt, ast.Stmt, bool) {
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return nil, nil, false
	}
	var outer *ast.CallExpr
	var rebuild func(*ast.CallExpr) ast.Stmt
	switch s := stmt.(type) {
	case *ast.ExprStmt:
		call, ok := s.X.(*ast.CallExpr)
		if !ok {
			return nil, nil, false
		}
		outer = call
		rebuild = func(c *ast.CallExpr) ast.Stmt { return &ast.ExprStmt{X: c} }
	case *ast.ReturnStmt:
		if len(s.Results) != 1 {
			return nil, nil, false
		}
		call, ok := s.Results[0].(*ast.CallExpr)
		if !ok {
			return nil, nil, false
		}
		outer = call
		rebuild = func(c *ast.CallExpr) ast.Stmt { return &ast.ReturnStmt{Return: s.Return, Results: []ast.Expr{c}} }
	case *ast.AssignStmt:
		if len(s.Rhs) != 1 || (s.Tok != token.ASSIGN && s.Tok != token.DEFINE) {
			return nil, nil, false
		}
		for _, lhs := range s.Lhs {
			if _, ok := lhs.(*ast.Ident); !ok {
				return nil, nil, false
			}
		}
		call, ok := s.Rhs[0].(*ast.CallExpr)
		if !ok {
			return nil, nil, false
		}
		outer = call
		rebuild = func(c *ast.CallExpr) ast.Stmt {
			return &ast.AssignStmt{Lhs: s.Lhs, TokPos: s.TokPos, Tok: s.Tok, Rhs: []ast.Expr{c}}
		}
	default:
		return nil, nil, false
	}
	if len(outer.Args) != 1 || outer.Ellipsis.IsValid() {
		return nil, nil, false
	}
	inner, ok := outer.Args[0].(*ast.CallExpr)
	if !ok {
		return nil, nil, false
	}
	tuple, ok := typeInfo.info.TypeOf(inner).(*types.Tuple)
	if !ok || tuple.Len() < 2 {
		return nil, nil, false
	}
	if tv, ok := typeInfo.info.Types[outer.Fun]; ok && (tv.IsType() || tv.IsBuiltin()) {
		return nil, nil, false
	}
	// A plain function call whose parameters match the results one for one
	// is expanded where its arguments are written
	// (writeIdentFunctionCallWithExpandedMultiResultArg), and so is
	// time.Unix. This covers the rest: methods, other packages' functions
	// and variadic callees such as fmt.Println.
	if _, _, _, expanded := singleMultiResultCallArgument(outer); expanded {
		if ident, ok := outer.Fun.(*ast.Ident); ok && typeInfo.IsFunction(ident) {
			return nil, nil, false
		}
		if sel, ok := outer.Fun.(*ast.SelectorExpr); ok && sel.Sel.Name == "Unix" {
			if pkg, ok := sel.X.(*ast.Ident); ok && pkg.Name == "time" {
				return nil, nil, false
			}
		}
	}
	call := *outer
	var prelude []ast.Stmt
	multiValueArgumentCounter++
	n := multiValueArgumentCounter
	// recv().m(f()): Go evaluates the receiver before f's call, so a
	// receiver that is a call is bound first. Any other operand of the
	// callee holding a call would also run after f; that is left alone.
	if sel, ok := outer.Fun.(*ast.SelectorExpr); ok && containsCallExpr(sel.X) {
		selection := typeInfo.info.Selections[sel]
		recvCall, isCall := sel.X.(*ast.CallExpr)
		if selection == nil || selection.Kind() != types.MethodVal || !isCall {
			return nil, nil, false
		}
		recvType := typeInfo.info.TypeOf(recvCall)
		if recvType == nil {
			return nil, nil, false
		}
		def, use := multiValueTemp(typeInfo, outer.Pos(), n, "r", recvType)
		prelude = append(prelude, &ast.AssignStmt{Lhs: []ast.Expr{def}, TokPos: outer.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{recvCall}})
		newSel := &ast.SelectorExpr{X: use, Sel: sel.Sel}
		typeInfo.info.Selections[newSel] = selection
		if tv, ok := typeInfo.info.Types[sel]; ok {
			typeInfo.info.Types[newSel] = tv
		}
		call.Fun = newSel
	} else if containsCallExpr(outer.Fun) {
		return nil, nil, false
	}
	defs := make([]ast.Expr, tuple.Len())
	uses := make([]ast.Expr, tuple.Len())
	for i := 0; i < tuple.Len(); i++ {
		defs[i], uses[i] = multiValueTemp(typeInfo, outer.Pos(), n, fmt.Sprint(i), tuple.At(i).Type())
	}
	prelude = append(prelude, &ast.AssignStmt{Lhs: defs, TokPos: outer.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{inner}})
	call.Args = uses
	if tv, ok := typeInfo.info.Types[outer]; ok {
		typeInfo.info.Types[&call] = tv
	}
	return prelude, rebuild(&call), true
}

// multiValueTemp declares the temporary __go_mv_N_<suffix>, renamed if a
// binding in scope at pos has that name, so it cannot shadow one the
// program reads later.
func multiValueTemp(typeInfo *TypeInfo, pos token.Pos, n int, suffix string, typ types.Type) (*ast.Ident, *ast.Ident) {
	name := fmt.Sprintf("__go_mv_%d_%s", n, suffix)
	if typeInfo.pkg != nil {
		if scope := typeInfo.pkg.Scope().Innermost(pos); scope != nil {
			for {
				if _, obj := scope.LookupParent(name, pos); obj == nil {
					break
				}
				name += "_"
			}
		}
	}
	v := types.NewVar(pos, typeInfo.pkg, name, typ)
	def := &ast.Ident{NamePos: pos, Name: name}
	use := &ast.Ident{NamePos: pos, Name: name}
	typeInfo.info.Defs[def] = v
	typeInfo.info.Uses[use] = v
	typeInfo.info.Types[use] = types.TypeAndValue{Type: typ}
	return def, use
}

// containsCallExpr reports whether expr holds a call, whose side effects
// Go orders by position.
func containsCallExpr(expr ast.Expr) bool {
	found := false
	ast.Inspect(expr, func(node ast.Node) bool {
		if found {
			return false
		}
		if _, ok := node.(*ast.CallExpr); ok {
			found = true
			return false
		}
		if _, ok := node.(*ast.FuncLit); ok {
			return false
		}
		return true
	})
	return found
}

// multiResultReturnStatement rewrites `return f()`, f returning several
// results, when one of f's results goes into an interface result of another
// type that no slot conversion covers (multiResultReturnSlotPlans), such as
// a map[string]any returned as any: f's results are declared first,
// `__go_mv_N_0, __go_mv_N_1 := f()`, and `return __go_mv_N_0, __go_mv_N_1`
// converts each into its result as a return of a variable does. Returning
// f's tuple as it was gave Rust a tuple of the wrong types.
func multiResultReturnStatement(stmt ast.Stmt, fnType *ast.FuncType) ([]ast.Stmt, ast.Stmt, bool) {
	s, ok := stmt.(*ast.ReturnStmt)
	if !ok || len(s.Results) != 1 || fnType == nil {
		return nil, nil, false
	}
	call, ok := unwrapParens(s.Results[0]).(*ast.CallExpr)
	if !ok {
		return nil, nil, false
	}
	typeInfo := GetTypeInfo()
	if typeInfo == nil || typeInfo.info == nil {
		return nil, nil, false
	}
	tuple, ok := typeInfo.info.TypeOf(call).(*types.Tuple)
	if !ok || tuple.Len() < 2 {
		return nil, nil, false
	}
	plans, _ := multiResultReturnSlotPlans(call, fnType)
	if len(plans) != tuple.Len() {
		return nil, nil, false
	}
	needed := false
	for i := 0; i < tuple.Len(); i++ {
		resultExpr := returnResultTypeExpr(fnType, i)
		if resultExpr == nil {
			return nil, nil, false
		}
		declared := typeInfo.GetType(resultExpr)
		if declared == nil {
			return nil, nil, false
		}
		if types.IsInterface(declared) && !types.Identical(declared, tuple.At(i).Type()) && plans[i].conversion == multiResultReturnSlotNoConversion {
			needed = true
		}
	}
	if !needed {
		return nil, nil, false
	}
	multiValueArgumentCounter++
	n := multiValueArgumentCounter
	defs := make([]ast.Expr, tuple.Len())
	uses := make([]ast.Expr, tuple.Len())
	for i := 0; i < tuple.Len(); i++ {
		defs[i], uses[i] = multiValueTemp(typeInfo, call.Pos(), n, fmt.Sprint(i), tuple.At(i).Type())
	}
	define := &ast.AssignStmt{Lhs: defs, TokPos: call.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{call}}
	return []ast.Stmt{define}, &ast.ReturnStmt{Return: s.Return, Results: uses}, true
}
