package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

type scanTest struct {
	scanner types.Object
	err     *types.Var
}

func (j *judge) scanFailed(c *ast.CallExpr, scanner types.Object) {
	test, err := j.scanTested(c)
	loop := j.scanners[scanner]
	if test == nil || loop == nil {
		j.no(c, "a scanner's error is read outside a test after its loop")
		return
	}
	if c.Pos() < loop.End() {
		j.no(c, "a scanner's error is read inside its loop")
		return
	}
	for n := range ast.Preorder(test) {
		if id, ok := n.(*ast.Ident); ok && err != nil && j.TypesInfo.Uses[id] == err && id.Pos() > test.Cond.End() {
			if call, ok := j.parents[id].(*ast.CallExpr); id.Pos() > test.Body.End() || !j.passesUp(id) && (!ok || !j.printsText(call)) {
				j.no(id, "a scanner's error is used for more than printing it or passing it on")
			}
		}
	}
	j.fileMethod(c)
	j.keepsError[scanner] = true
	j.scanTests[test] = scanTest{scanner, err}
	if err != nil {
		path := j.scannedPaths[scanner]
		j.pathErrors[err] = !j.isStandardInput(path) && j.TypesInfo.Types[path].Value == nil
	}
}

func (j *judge) scannersError(err types.Object) bool {
	for _, test := range j.scanTests {
		if test.err != nil && test.err == err {
			return true
		}
	}
	return false
}

func (j *judge) scanTested(c *ast.CallExpr) (*ast.IfStmt, *types.Var) {
	failed := func(test *ast.IfStmt, x ast.Expr) bool {
		cmp, ok := test.Cond.(*ast.BinaryExpr)
		return ok && cmp.Op == token.NEQ && cmp.X == x && j.TypesInfo.Types[cmp.Y].IsNil()
	}
	if err := j.newLocal(c); err != nil {
		if test, ok := j.parents[j.parents[c]].(*ast.IfStmt); ok && test.Init == j.parents[c] {
			if cmp, ok := test.Cond.(*ast.BinaryExpr); ok && j.object(cmp.X) == err && failed(test, cmp.X) {
				return test, err
			}
		}
		return nil, nil
	}
	if cmp, ok := j.parents[c].(*ast.BinaryExpr); ok {
		if test, ok := j.parents[cmp].(*ast.IfStmt); ok && test.Init == nil && failed(test, c) {
			return test, nil
		}
	}
	return nil, nil
}

func (e *writer) scanFailure(test *ast.IfStmt) string {
	t := e.scanTests[test]
	failed := e.name(t.scanner) + ".error"
	cond := failed + ".is_some()"
	if t.err != nil && slices.ContainsFunc(slices.Collect(ast.Preorder(test.Body)), func(n ast.Node) bool {
		id, ok := n.(*ast.Ident)
		return ok && e.TypesInfo.Uses[id] == t.err
	}) {
		cond = "let Some(" + e.name(t.err) + ") = &" + failed
	}
	return "if " + cond + " " + e.stmt(test.Body)
}
