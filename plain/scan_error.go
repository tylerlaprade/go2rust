package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"go2rust/rules"
)

type scanFailure struct {
	test *ast.IfStmt
	err  *types.Var
}

func (j *judge) scanFailed(c *ast.CallExpr, scanner types.Object) {
	test, err := j.scanTest(c)
	loop := j.scanners[scanner]
	if test == nil || loop == nil {
		j.no(c, "a scanner's error is read outside a test right after its loop")
		return
	}
	var before ast.Stmt = loop
	if named, ok := j.parents[loop].(*ast.LabeledStmt); ok {
		before = named
	}
	block, ok := j.parents[test].(*ast.BlockStmt)
	if at := 0; ok {
		at = slices.Index(block.List, ast.Stmt(test))
		ok = at > 0 && block.List[at-1] == before
	}
	if !ok {
		j.no(c, "a scanner's error is read outside a test right after its loop")
		return
	}
	for n := range ast.Preorder(loop.Body) {
		if leave, ok := n.(*ast.BranchStmt); ok && leave.Tok == token.BREAK && j.left(leave) == loop {
			j.no(leave, "a scanner's error is read after its loop was left early")
		}
	}
	line := j.lineNames(loop, scanner)
	for n := range ast.Preorder(test.Body) {
		switch n := n.(type) {
		case *ast.BranchStmt:
			if to := j.left(n); to == nil || to.Pos() < test.Pos() {
				j.no(n, "a branch on a scanner's error leaves a loop around it")
			}
		case *ast.Ident:
			if err != nil && j.TypesInfo.Uses[n] == err {
				if call, ok := j.parents[n].(*ast.CallExpr); !ok || !j.printsText(call) {
					j.no(n, "a scanner's error is used for more than printing")
				}
			} else if used := j.TypesInfo.Uses[n]; used != nil && line[unmarked(j.rustName(used))] {
				j.no(n, "a branch on a scanner's error uses the name of a line")
			}
		}
	}
	j.fileMethod(c)
	j.scanFailures[scanner] = scanFailure{test, err}
	j.scanTests[test] = true
	if err != nil {
		j.pathErrors[err] = j.TypesInfo.Types[j.scannedPaths[scanner]].Value == nil
	}
}

func (j *judge) scanTest(c *ast.CallExpr) (*ast.IfStmt, *types.Var) {
	failed := func(test *ast.IfStmt, x ast.Expr) bool {
		cmp, ok := test.Cond.(*ast.BinaryExpr)
		return ok && test.Else == nil && cmp.Op == token.NEQ && cmp.X == x && j.TypesInfo.Types[cmp.Y].IsNil()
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

func (j *judge) left(leave *ast.BranchStmt) ast.Stmt {
	for at := j.parents[leave]; at != nil; at = j.parents[at] {
		switch at := at.(type) {
		case *ast.LabeledStmt:
			if leave.Label != nil && at.Label.Name == leave.Label.Name {
				return at.Stmt
			}
		case *ast.ForStmt:
			if leave.Label == nil {
				return at
			}
		case *ast.RangeStmt:
			if leave.Label == nil {
				return at
			}
		case *ast.SwitchStmt:
			if leave.Label == nil && leave.Tok == token.BREAK {
				return at
			}
		case *ast.FuncDecl:
			return nil
		}
	}
	return nil
}

func (j *judge) lineNames(loop *ast.ForStmt, scanner types.Object) map[string]bool {
	names := map[string]bool{"line": true}
	for n := range ast.Preorder(loop.Body) {
		if c, ok := n.(*ast.CallExpr); ok && j.functionName(c) == "bufio.Text" && j.object(c.Fun.(*ast.SelectorExpr).X) == scanner {
			if v := j.newLocal(c); v != nil {
				names[unmarked(j.rustName(v))] = true
			}
		}
	}
	return names
}

func (e *writer) scanFailure(scanner types.Object, line string, read bool) string {
	f, ok := e.scanFailures[scanner]
	if !ok {
		return ""
	}
	err := "_"
	if f.err != nil && slices.ContainsFunc(slices.Collect(ast.Preorder(f.test.Body)), func(n ast.Node) bool {
		id, ok := n.(*ast.Ident)
		return ok && e.TypesInfo.Uses[id] == f.err
	}) {
		err = e.name(f.err)
	}
	body := "{\n" + e.body(f.test.Body)
	if !e.stops(f.test.Body) {
		body += "break;\n"
	}
	body += "}\n"
	before, after := rules.CommentMark(f.test.Pos()), rules.TrailingMark(f.test.Pos(), f.test.End())
	if !read {
		failed := "let Err(" + err + ") = " + line
		if err == "_" {
			failed = line + ".is_err()"
		}
		return before + "if " + failed + " " + body + after
	}
	return "let " + line + " = match " + line + " {\nOk(" + line + ") => " + line + ",\n" + before + "Err(" + err + ") => " + body + "};\n" + after
}

func (j *judge) stops(s ast.Stmt) bool {
	switch s := s.(type) {
	case *ast.ReturnStmt:
		return true
	case *ast.ExprStmt:
		return j.functionName(s.X) == "os.Exit" || j.builtin(s.X) == "panic"
	case *ast.BlockStmt:
		return len(s.List) > 0 && j.stops(s.List[len(s.List)-1])
	case *ast.IfStmt:
		return s.Else != nil && j.stops(s.Body) && j.stops(s.Else)
	}
	return false
}
