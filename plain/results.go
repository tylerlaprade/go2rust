package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"maps"
	"slices"

	"go2rust/rules"
)

type errorBranch struct {
	test       *ast.IfStmt
	used       bool
	value, err *types.Var
}

type results struct {
	functions map[*types.Signature]bool
	calls     map[*ast.AssignStmt]errorBranch
	bound     map[types.Object]bool
}

func (e *writer) proveResults() {
	e.results = results{functions: map[*types.Signature]bool{}, calls: map[*ast.AssignStmt]errorBranch{}, bound: maps.Clone(e.boxes.errors)}
	calls := map[*types.Func][]*ast.CallExpr{}
	for _, f := range e.Syntax {
		for n := range ast.Preorder(f) {
			if c, ok := n.(*ast.CallExpr); ok {
				fn := e.callee(c)
				if fn != nil && fn.Pkg() == e.Package.Types {
					calls[fn] = append(calls[fn], c)
				}
			}
		}
	}
	for _, file := range e.Syntax {
		for _, d := range file.Decls {
			f, ok := d.(*ast.FuncDecl)
			if !ok {
				continue
			}
			fn := e.TypesInfo.Defs[f.Name].(*types.Func)
			sites := calls[fn]
			if len(sites) == 0 || e.visible[fn] || e.boxes.functions[fn] || !e.exclusiveReturns(f, fn.Signature()) {
				continue
			}
			branches := map[*ast.AssignStmt]errorBranch{}
			for _, site := range sites {
				if s, b := e.checkedFirst(site); s != nil && b.used {
					branches[s] = b
				}
			}
			if len(branches) != len(sites) {
				continue
			}
			e.results.functions[fn.Signature()] = true
			for s, b := range branches {
				e.results.calls[s] = b
				e.results.bound[b.err] = true
			}
		}
	}
}

func (e *writer) exclusiveReturns(f *ast.FuncDecl, sig *types.Signature) bool {
	rs := sig.Results()
	if rs.Len() != 2 || !is(rs.At(0).Type(), types.IsInteger) || !failure(rs.At(1).Type()) || rs.At(0).Name() != "" || rs.At(1).Name() != "" {
		return false
	}
	for n := range ast.Preorder(f.Body) {
		s, ok := n.(*ast.ReturnStmt)
		if !ok {
			continue
		}
		if len(s.Results) != 2 {
			return false
		}
		if e.TypesInfo.Types[s.Results[1]].IsNil() {
			continue
		}
		c, ok := s.Results[1].(*ast.CallExpr)
		if !ok {
			return false
		}
		fn := e.callee(c)
		k := e.TypesInfo.Types[s.Results[0]].Value
		if fn == nil || fn.Pkg() == nil || fn.Pkg().Path() != "errors" || fn.Name() != "New" || k == nil || constant.Sign(k) != 0 {
			return false
		}
	}
	return true
}

func (e *judge) checkedFirst(c *ast.CallExpr) (*ast.AssignStmt, errorBranch) {
	var none errorBranch
	s, ok := e.parents[c].(*ast.AssignStmt)
	if !ok || s.Tok != token.DEFINE || len(s.Rhs) != 1 {
		return nil, none
	}
	left := s.Lhs
	if len(left) == 3 && isBlank(left[0]) {
		left = left[1:]
	}
	if len(left) != 2 {
		return nil, none
	}
	v, _ := e.TypesInfo.Defs[left[0].(*ast.Ident)].(*types.Var)
	err, _ := e.TypesInfo.Defs[left[1].(*ast.Ident)].(*types.Var)
	if v == nil || err == nil || v.Name() == "_" || err.Name() == "_" {
		return nil, none
	}
	block, ok := e.parents[s].(*ast.BlockStmt)
	if !ok {
		return nil, none
	}
	i := slices.Index(block.List, ast.Stmt(s))
	if i < 0 || i+1 >= len(block.List) {
		return nil, none
	}
	test, ok := block.List[i+1].(*ast.IfStmt)
	if !ok || test.Init != nil || test.Else != nil || len(test.Body.List) == 0 {
		return nil, none
	}
	cmp, ok := test.Cond.(*ast.BinaryExpr)
	if !ok || cmp.Op != token.NEQ || !e.TypesInfo.Types[cmp.Y].IsNil() {
		return nil, none
	}
	id, ok := cmp.X.(*ast.Ident)
	if !ok || e.TypesInfo.Uses[id] != err {
		return nil, none
	}
	switch last := test.Body.List[len(test.Body.List)-1].(type) {
	case *ast.ReturnStmt:
	case *ast.ExprStmt:
		if !e.neverReturns(last.X) {
			return nil, none
		}
	case *ast.BranchStmt:
		if last.Tok != token.CONTINUE && last.Tok != token.BREAK {
			return nil, none
		}
	default:
		return nil, none
	}
	used := false
	for node := range ast.Preorder(block) {
		name, ok := node.(*ast.Ident)
		if !ok || name == id {
			continue
		}
		inside := test.Body.Pos() < name.Pos() && name.Pos() < test.Body.End()
		switch e.TypesInfo.Uses[name] {
		case v:
			if inside {
				return nil, none
			}
		case err:
			if !inside {
				return nil, none
			}
			call, ok := e.parents[name].(*ast.CallExpr)
			if !e.passesUp(name) && (!ok || !e.printsText(call)) {
				return nil, none
			}
			used = true
		}
	}
	return s, errorBranch{test: test, used: used, value: v, err: err}
}

func (e *writer) resultBranch(s *ast.AssignStmt, b errorBranch) string {
	if e.passesAlone(b.test, b.err) {
		return rules.CommentMark(b.test.Pos()) + "let mut " + e.name(b.value) + " = " + e.expr(s.Rhs[0]) + "?;\n" + rules.TrailingMark(s.Pos(), s.End()) + rules.TrailingMark(b.test.Pos(), b.test.End())
	}
	return "let mut " + e.name(b.value) + " = match " + e.expr(s.Rhs[0]) + " {\nOk(value) => value,\n" + rules.CommentMark(b.test.Pos()) + "Err(" + e.name(b.err) + ") => " + e.stmt(b.test.Body) + "};\n" + rules.TrailingMark(b.test.Pos(), b.test.End())
}
