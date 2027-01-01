package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

type testedError struct {
	set  *ast.AssignStmt
	name *ast.Ident
	test *ast.IfStmt
}

type neverTrue struct {
	list  *[]ast.Stmt
	test  *ast.IfStmt
	after *ast.AssignStmt
}

func (j *judge) separateErrors() {
	tested, uses := map[*types.Var][]testedError{}, map[*types.Var]int{}
	spare, captured := map[*types.Var][]neverTrue{}, map[*types.Var]bool{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch n := n.(type) {
			case *ast.Ident:
				if v := j.localError(n); v != nil {
					uses[v]++
				}
			case *ast.FuncLit:
				for inner := range ast.Preorder(n) {
					if id, ok := inner.(*ast.Ident); ok {
						if v := j.localError(id); v != nil && (v.Pos() < n.Pos() || v.Pos() >= n.End()) {
							captured[v] = true
						}
					}
				}
			case *ast.BlockStmt:
				j.testedIn(&n.List, tested, spare)
			case *ast.CaseClause:
				j.testedIn(&n.Body, tested, spare)
			}
		}
	}
	for v, pairs := range tested {
		for _, pair := range pairs {
			uses[v] -= 1 + j.usesIn(pair.test, v)
		}
		if captured[v] {
			delete(spare, v)
		}
		for _, never := range spare[v] {
			uses[v] -= j.usesIn(never.test, v)
		}
		assigned := func(pair testedError) bool {
			return slices.ContainsFunc(pairs, func(other testedError) bool {
				return pair.test.Pos() < other.set.Pos() && other.set.Pos() < pair.test.End()
			})
		}
		if len(pairs)+len(spare[v]) < 2 || uses[v] != 0 || slices.ContainsFunc(pairs, assigned) {
			continue
		}
		for _, never := range spare[v] {
			j.leavesOut(never, v)
		}
		for _, pair := range pairs {
			if pair.set.Tok == token.ASSIGN {
				j.declaresAgain(pair, v)
			}
		}
		for _, pair := range pairs {
			if pair.set.Pos() > v.Pos() {
				j.separateError(pair, v)
			}
		}
	}
}

func (j *judge) localError(id *ast.Ident) *types.Var {
	v, ok := j.TypesInfo.ObjectOf(id).(*types.Var)
	if !ok || v.Kind() != types.LocalVar || !failure(v.Type()) {
		return nil
	}
	return v
}

func (j *judge) usesIn(n ast.Node, v *types.Var) int {
	count := 0
	for n := range ast.Preorder(n) {
		if id, ok := n.(*ast.Ident); ok && j.TypesInfo.ObjectOf(id) == v {
			count++
		}
	}
	return count
}

func (j *judge) testedIn(at *[]ast.Stmt, tested map[*types.Var][]testedError, spare map[*types.Var][]neverTrue) {
	list := *at
	for i, s := range list {
		set, ok := s.(*ast.AssignStmt)
		if !ok || i+1 == len(list) || set.Tok != token.DEFINE && set.Tok != token.ASSIGN {
			continue
		}
		id, ok := set.Lhs[len(set.Lhs)-1].(*ast.Ident)
		if !ok || set.Tok == token.ASSIGN && slices.ContainsFunc(set.Lhs[:len(set.Lhs)-1], func(x ast.Expr) bool { return !isBlank(x) }) {
			continue
		}
		v := j.localError(id)
		if v == nil || j.usesIn(set, v) != 1 {
			continue
		}
		test := j.errorTest(list[i+1], v)
		if test == nil {
			continue
		}
		tested[v] = append(tested[v], testedError{set, id, test})
		if test.Else != nil || !j.endsIn(test.Body) {
			continue
		}
		for _, later := range list[i+2:] {
			if again := j.errorTest(later, v); again != nil && again.Else == nil && !j.assigns(again, v) {
				spare[v] = append(spare[v], neverTrue{at, again, set})
			} else if _, label := later.(*ast.LabeledStmt); label || j.usesIn(later, v) != 0 {
				break
			}
		}
	}
}

func (j *judge) errorTest(s ast.Stmt, v *types.Var) *ast.IfStmt {
	test, ok := s.(*ast.IfStmt)
	if !ok || test.Init != nil {
		return nil
	}
	cmp, ok := test.Cond.(*ast.BinaryExpr)
	if !ok || cmp.Op != token.NEQ || j.object(cmp.X) != v || !j.TypesInfo.Types[cmp.Y].IsNil() {
		return nil
	}
	return test
}

func (j *judge) endsIn(body *ast.BlockStmt) bool {
	if len(body.List) == 0 {
		return false
	}
	switch last := body.List[len(body.List)-1].(type) {
	case *ast.ReturnStmt:
		return true
	case *ast.ExprStmt:
		return j.neverReturns(last.X)
	}
	return false
}

func (j *judge) leavesOut(never neverTrue, v *types.Var) {
	list := *never.list
	at := slices.Index(list, ast.Stmt(never.test))
	*never.list = slices.Delete(slices.Clone(list), at, at+1)
	j.restores = append(j.restores, func() { *never.list = list })
	line := j.Fset.PositionFor(never.after.Pos(), false).Line
	j.leftOut = append(j.leftOut, Refusal{Position: j.Fset.PositionFor(never.test.Pos(), false), Reason: fmt.Sprintf("if %s != nil is never true here, because %[1]s was last set on line %d and tested right after", v.Name(), line)})
}

func (j *judge) declaresAgain(pair testedError, v *types.Var) {
	pair.set.Tok = token.DEFINE
	j.restores = append(j.restores, func() { pair.set.Tok = token.ASSIGN })
}

func (j *judge) separateError(pair testedError, v *types.Var) {
	own := types.NewVar(pair.name.Pos(), v.Pkg(), v.Name(), v.Type())
	own.SetKind(types.LocalVar)
	types.NewScope(v.Parent(), token.NoPos, token.NoPos, "error").Insert(own)
	j.underscores[own] = j.underscores[v]
	for n := range ast.Preorder(pair.test) {
		if id, ok := n.(*ast.Ident); ok && j.TypesInfo.Uses[id] == v {
			j.TypesInfo.Uses[id] = own
			j.restores = append(j.restores, func() { j.TypesInfo.Uses[id] = v })
		}
	}
	delete(j.TypesInfo.Uses, pair.name)
	j.TypesInfo.Defs[pair.name] = own
	j.restores = append(j.restores, func() {
		delete(j.TypesInfo.Defs, pair.name)
		j.TypesInfo.Uses[pair.name] = v
	})
}
