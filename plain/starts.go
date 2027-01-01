package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

type startPlan struct {
	worked map[types.Object]bool
	first  []*types.Var
}

func (j *judge) kept(t types.Type) bool {
	if j.record(t) || failure(t) {
		return false
	}
	switch v := t.Underlying().(type) {
	case *types.Slice:
		return j.kept(v.Elem())
	case *types.Map:
		return j.simple(v.Key()) && j.kept(v.Elem())
	}
	return j.simple(t)
}

func (j *judge) startsWorked(x ast.Expr, t types.Type) bool {
	if !j.kept(t) {
		return false
	}
	var calls []*ast.CallExpr
	for n := range ast.Preorder(x) {
		switch n := n.(type) {
		case *ast.FuncLit, *ast.SliceExpr, *ast.StarExpr, *ast.TypeAssertExpr:
			return false
		case *ast.UnaryExpr:
			if n.Op == token.AND || n.Op == token.ARROW {
				return false
			}
		case *ast.CallExpr:
			if j.TypesInfo.Types[n].Value == nil && !j.TypesInfo.Types[n.Fun].IsType() {
				calls = append(calls, n)
			}
		}
	}
	if len(calls) == 0 {
		return true
	}
	return len(calls) == 1 && j.startsByCalling(calls[0]) && !j.readsBeside(x, calls[0])
}

func (j *judge) startsByCalling(c *ast.CallExpr) bool {
	if j.functionName(c) == "os.Getenv" {
		return true
	}
	fn := j.callee(c)
	return j.ownFunction(fn) && fn.Signature().Recv() == nil && fn.Signature().Results().Len() == 1
}

func (j *judge) readsBeside(x ast.Expr, call *ast.CallExpr) bool {
	found := false
	ast.Inspect(x, func(n ast.Node) bool {
		if n == call {
			return false
		}
		switch n := n.(type) {
		case *ast.IndexExpr:
			found = true
		case *ast.BinaryExpr:
			found = found || j.TypesInfo.Types[n].Value == nil && mayFail(n.Op)
		case *ast.Ident:
			_, variable := j.TypesInfo.Uses[n].(*types.Var)
			found = found || variable && !j.TypesInfo.Uses[n].(*types.Var).IsField()
		}
		return !found
	})
	return found
}

func mayFail(op token.Token) bool {
	return slices.Contains([]token.Token{token.QUO, token.REM, token.SHL, token.SHR}, op)
}

func (j *judge) startsBeforeMain(x ast.Expr) bool {
	for n := range ast.Preorder(x) {
		switch n := n.(type) {
		case *ast.IndexExpr:
			return true
		case *ast.BinaryExpr:
			if j.TypesInfo.Types[n].Value == nil && mayFail(n.Op) {
				return true
			}
		case *ast.CallExpr:
			if j.TypesInfo.Types[n].Value == nil && !j.TypesInfo.Types[n.Fun].IsType() {
				return true
			}
		}
	}
	return false
}

func reaches(from, to *types.Package, seen map[*types.Package]bool) bool {
	if seen[from] {
		return false
	}
	seen[from] = true
	return slices.ContainsFunc(from.Imports(), func(p *types.Package) bool {
		return p.Path() == to.Path() || reaches(p, to, seen)
	})
}

func planStarts(judges []*judge) startPlan {
	plan := startPlan{worked: map[types.Object]bool{}}
	logs := slices.ContainsFunc(judges, func(j *judge) bool {
		return slices.ContainsFunc(j.Types.Imports(), func(p *types.Package) bool { return p.Path() == "log" })
	})
	type early struct {
		in   *judge
		vars []*types.Var
		at   ast.Expr
	}
	var all []early
	for _, j := range judges {
		starts := early{in: j}
		for _, start := range j.TypesInfo.InitOrder {
			if len(start.Lhs) != 1 || !packageVariable(start.Lhs[0]) || start.Lhs[0].Name() == "_" || j.startsFixed(start.Rhs, start.Lhs[0].Type()) {
				continue
			}
			v := start.Lhs[0]
			plan.worked[v] = true
			if !j.startsBeforeMain(start.Rhs) {
				continue
			}
			if logs {
				j.no(start.Rhs, "a package variable starts before log is set")
			}
			starts.vars, starts.at = append(starts.vars, v), start.Rhs
		}
		if len(starts.vars) > 0 {
			all = append(all, starts)
		}
	}
	slices.SortFunc(all, func(a, b early) int {
		switch {
		case reaches(a.in.Types, b.in.Types, map[*types.Package]bool{}):
			return 1
		case reaches(b.in.Types, a.in.Types, map[*types.Package]bool{}):
			return -1
		}
		return strings.Compare(a.in.Types.Path(), b.in.Types.Path())
	})
	for i, starts := range all {
		if i > 0 && !reaches(starts.in.Types, all[i-1].in.Types, map[*types.Package]bool{}) {
			starts.in.no(starts.at, "two packages that don't import each other start variables before main")
		}
		plan.first = append(plan.first, starts.vars...)
	}
	return plan
}

func (e *writer) startFirst() string {
	var out strings.Builder
	for _, v := range e.startUp.first {
		e.late = true
		out.WriteString("LazyLock::force(&" + e.name(v) + ");\n")
	}
	return out.String()
}

func (e *writer) startsLate(v types.Object) bool {
	return e.startUp.worked[v] || startsLate(v.Type())
}

func (e *writer) readThrough(v types.Object) bool {
	return e.startUp.worked[v] && (plainText(v.Type()) || !needsClone(v.Type()))
}

func (e *writer) withoutStars(text string) string {
	for v := range e.startUp.worked {
		if name := e.name(v); e.readThrough(v) {
			for _, after := range []string{".", "["} {
				text = strings.ReplaceAll(text, "(*"+name+")"+after, name+after)
			}
			switch {
			case e.pathValues[v] != notPath || !is(v.Type(), types.IsNumeric|types.IsBoolean|types.IsString):
				text = strings.ReplaceAll(text, "&(*"+name+")", "&"+name)
			case plainText(v.Type()):
				text = strings.ReplaceAll(text, "&(*"+name+")", name+".as_str()")
			}
			for _, before := range []string{"&", "-", "!"} {
				text = strings.ReplaceAll(text, before+"(*"+name+")", before+"*"+name)
			}
		}
	}
	return text
}
