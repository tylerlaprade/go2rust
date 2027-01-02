package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

type goroutine struct {
	call    *ast.CallExpr
	body    *ast.BlockStmt
	first   bool
	crashes bool
}

type goroutinePlan struct {
	parallel      map[*ast.RangeStmt]parallelLoop
	goroutines    map[*ast.GoStmt]goroutine
	joins         map[ast.Stmt]bool
	vanishes      map[ast.Node]bool
	groups        map[types.Object]bool
	functionDecls map[types.Object]*ast.FuncDecl
}

func (j *judge) planGoroutines() {
	j.goroutinePlan = goroutinePlan{map[*ast.RangeStmt]parallelLoop{}, map[*ast.GoStmt]goroutine{}, map[ast.Stmt]bool{}, map[ast.Node]bool{}, map[types.Object]bool{}, map[types.Object]*ast.FuncDecl{}}
	for _, f := range j.Syntax {
		for _, d := range f.Decls {
			if d, ok := d.(*ast.FuncDecl); ok && d.Body != nil {
				j.functionDecls[j.TypesInfo.Defs[d.Name]] = d
			}
		}
	}
	for _, d := range j.functionDecls {
		for n := range ast.Preorder(d.Body) {
			block, ok := n.(*ast.BlockStmt)
			if !ok || j.enclosing(block) != d {
				continue
			}
			for i, s := range block.List {
				if group := j.declaresGroup(s); group != nil && !j.parallelGroup(block, i, group) && d.Type.Results == nil {
					j.planGroup(s, block.List[i+1:], group)
				}
			}
		}
	}
}

func isWaitGroup(t types.Type) bool {
	n, ok := types.Unalias(t).(*types.Named)
	return ok && n.Obj().Pkg() != nil && n.Obj().Pkg().Path() == "sync" && n.Obj().Name() == "WaitGroup"
}

func (j *judge) declaresGroup(s ast.Stmt) types.Object {
	var name *ast.Ident
	switch s := s.(type) {
	case *ast.DeclStmt:
		d, ok := s.Decl.(*ast.GenDecl)
		if !ok || d.Tok != token.VAR || len(d.Specs) != 1 {
			return nil
		}
		v := d.Specs[0].(*ast.ValueSpec)
		if len(v.Names) != 1 || len(v.Values) != 0 {
			return nil
		}
		name = v.Names[0]
	case *ast.AssignStmt:
		if s.Tok != token.DEFINE || len(s.Lhs) != 1 || len(s.Rhs) != 1 {
			return nil
		}
		made, ok := s.Rhs[0].(*ast.CompositeLit)
		if !ok || len(made.Elts) != 0 {
			return nil
		}
		name = s.Lhs[0].(*ast.Ident)
	default:
		return nil
	}
	if v := j.TypesInfo.Defs[name]; v != nil && isWaitGroup(v.Type()) {
		return v
	}
	return nil
}

func (j *judge) planGroup(declared ast.Stmt, list []ast.Stmt, group types.Object) {
	var plan, runs []ast.Stmt
	uses, added := 0, 0
	open := false
	for _, s := range list {
		mentions := j.mentions(s, group)
		method, count := j.groupCall(s, group)
		start, starts := s.(*ast.GoStmt)
		switch {
		case mentions == 0 && !open:
			continue
		case method == "Add" && count > 0:
			added += count
		case starts && mentions == 1 && added > 0 && j.goroutine(start, group):
			added--
			runs = append(runs, start)
		case method == "Wait" && added == 0 && open:
			if !j.runTogether(runs) {
				return
			}
			runs = nil
		default:
			j.no(s, "goroutines are started, added or waited for in an order no rule covers")
			return
		}
		open = method != "Wait"
		uses += mentions
		plan = append(plan, s)
	}
	total := 0
	for _, used := range j.TypesInfo.Uses {
		if used == group {
			total++
		}
	}
	if open || total != uses {
		j.no(declared, "a WaitGroup is used outside the block that starts its goroutines")
		return
	}
	j.vanishes[declared] = true
	first := true
	for _, s := range plan {
		start, ok := s.(*ast.GoStmt)
		if !ok {
			j.vanishes[s] = true
			if method, _ := j.groupCall(s, group); method == "Wait" {
				j.joins[s], first = true, true
			}
			continue
		}
		j.start(start, group, first)
		first = false
	}
}

func (j *judge) mentions(n ast.Node, obj types.Object) int {
	found := 0
	for n := range ast.Preorder(n) {
		if id, ok := n.(*ast.Ident); ok && j.TypesInfo.Uses[id] == obj {
			found++
		}
	}
	return found
}

func (j *judge) groupCall(s ast.Stmt, group types.Object) (method string, count int) {
	alone, ok := s.(*ast.ExprStmt)
	if !ok {
		return "", 0
	}
	c, ok := alone.X.(*ast.CallExpr)
	if !ok {
		return "", 0
	}
	sel, ok := c.Fun.(*ast.SelectorExpr)
	if !ok || j.object(sel.X) != group {
		return "", 0
	}
	if len(c.Args) == 1 {
		if k := j.TypesInfo.Types[c.Args[0]].Value; k != nil {
			n, _ := constant.Int64Val(k)
			count = int(min(n, 1000))
		}
	}
	return sel.Sel.Name, count
}

func (j *judge) goroutine(g *ast.GoStmt, group types.Object) bool {
	if lit, ok := g.Call.Fun.(*ast.FuncLit); ok {
		return lit.Type.Params.NumFields()+lit.Type.Results.NumFields() == 0 && j.doneFirst(lit.Body, group)
	}
	d := j.functionDecls[j.callee(g.Call)]
	if d == nil || d.Recv != nil || d.Type.Results != nil || d.Type.TypeParams != nil {
		return false
	}
	given := j.givenGroup(g.Call, group)
	if given < 0 || j.callee(g.Call).Signature().Variadic() {
		return false
	}
	for i, x := range g.Call.Args {
		if i == given || j.TypesInfo.Types[x].Value != nil {
			continue
		}
		if v, ok := j.object(x).(*types.Var); !ok || !j.plainLocal(v) {
			return false
		}
	}
	param := j.callee(g.Call).Signature().Params().At(given)
	for id, used := range j.TypesInfo.Uses {
		if used == j.TypesInfo.Defs[d.Name] {
			c, called := j.parents[id].(*ast.CallExpr)
			if !called {
				return false
			}
			if _, started := j.parents[c].(*ast.GoStmt); !started {
				return false
			}
		}
	}
	return j.doneFirst(d.Body, param)
}

func (j *judge) givenGroup(c *ast.CallExpr, group types.Object) int {
	return slices.IndexFunc(c.Args, func(x ast.Expr) bool {
		at, ok := x.(*ast.UnaryExpr)
		return ok && at.Op == token.AND && j.object(at.X) == group
	})
}

func (j *judge) doneFirst(body *ast.BlockStmt, group types.Object) bool {
	if len(body.List) == 0 || j.mentions(body, group) != 1 {
		return false
	}
	d, ok := body.List[0].(*ast.DeferStmt)
	if !ok {
		return false
	}
	sel, ok := d.Call.Fun.(*ast.SelectorExpr)
	return ok && j.object(sel.X) == group && sel.Sel.Name == "Done"
}

func (j *judge) plainLocal(v *types.Var) bool {
	return v.Parent() != j.Types.Scope() && !v.IsField() && is(v.Type(), types.IsString|types.IsNumeric|types.IsBoolean)
}

func (j *judge) runTogether(runs []ast.Stmt) bool {
	prints, reads := 0, 0
	for i, s := range runs {
		bodies := j.reached(s)
		prints += j.touches(bodies, "fmt.Print", "fmt.Printf", "fmt.Println", "os.Stdout")
		reads += j.touches(bodies, "fmt.Scan", "fmt.Scanln", "os.Stdin")
		if prints > 1 {
			j.no(s, "two goroutines can print to standard output at the same time")
			return false
		}
		if reads > 1 {
			j.no(s, "two goroutines can read standard input at the same time")
			return false
		}
		lit, ok := s.(*ast.GoStmt).Call.Fun.(*ast.FuncLit)
		if !ok {
			continue
		}
		for n := range ast.Preorder(lit.Body) {
			id, ok := n.(*ast.Ident)
			if !ok {
				continue
			}
			v, ok := j.TypesInfo.Uses[id].(*types.Var)
			if !ok || v.IsField() || lit.Pos() <= v.Pos() && v.Pos() < lit.End() || isWaitGroup(v.Type()) {
				continue
			}
			if !j.plainLocal(v) {
				j.no(id, "a goroutine shares something other than text, a number or a boolean")
				return false
			}
			for k, other := range runs {
				if k != i && j.changesVariable(lit.Body, v) && j.mentions(other, v) > 0 {
					j.no(id, "two goroutines share a variable that one of them changes")
					return false
				}
			}
		}
	}
	return true
}

func (j *judge) changesVariable(body ast.Node, v types.Object) bool {
	if j.assigns(body, v) {
		return true
	}
	for n := range ast.Preorder(body) {
		if at, ok := n.(*ast.UnaryExpr); ok && at.Op == token.AND && j.object(at.X) == v {
			return true
		}
	}
	return false
}

func (j *judge) reached(start ast.Node) []ast.Node {
	bodies := []ast.Node{start}
	seen := map[types.Object]bool{}
	for i := 0; i < len(bodies); i++ {
		for n := range ast.Preorder(bodies[i]) {
			id, ok := n.(*ast.Ident)
			if !ok {
				continue
			}
			used := j.TypesInfo.Uses[id]
			if d := j.functionDecls[used]; d != nil && !seen[used] {
				seen[used] = true
				bodies = append(bodies, d.Body)
			}
		}
	}
	return bodies
}

func (j *judge) touches(bodies []ast.Node, names ...string) int {
	for _, body := range bodies {
		for n := range ast.Preorder(body) {
			id, ok := n.(*ast.Ident)
			if !ok {
				continue
			}
			used := j.TypesInfo.Uses[id]
			if used == nil || used.Pkg() == nil {
				continue
			}
			if _, ok := used.(*types.Func); ok && used.Pkg() != j.Types && j.local[used.Pkg().Path()] != "" {
				return 1
			}
			if slices.Contains(names, used.Pkg().Path()+"."+used.Name()) {
				return 1
			}
		}
	}
	return 0
}

func (j *judge) start(g *ast.GoStmt, group types.Object, first bool) {
	run := goroutine{call: g.Call, first: first, crashes: j.canCrash(j.reached(g))}
	if lit, ok := g.Call.Fun.(*ast.FuncLit); ok {
		run.body = lit.Body
		j.vanishes[lit.Body.List[0]] = true
	} else {
		d := j.functionDecls[j.callee(g.Call)]
		given := j.givenGroup(g.Call, group)
		param := j.callee(g.Call).Signature().Params().At(given)
		j.groups[param] = true
		j.vanishes[g.Call.Args[given]] = true
		j.vanishes[d.Body.List[0]] = true
		for _, field := range d.Type.Params.List {
			if slices.ContainsFunc(field.Names, func(id *ast.Ident) bool { return j.TypesInfo.Defs[id] == param }) {
				j.vanishes[field] = true
			}
		}
	}
	j.goroutines[g] = run
}

func (j *judge) canCrash(bodies []ast.Node) bool {
	for _, body := range bodies {
		for n := range ast.Preorder(body) {
			switch n := n.(type) {
			case *ast.IndexExpr:
				if !j.isMap(n.X) {
					return true
				}
			case *ast.SliceExpr, *ast.StarExpr, *ast.TypeAssertExpr:
				return true
			case *ast.BinaryExpr:
				if (n.Op == token.QUO || n.Op == token.REM) && j.TypesInfo.Types[n.Y].Value == nil && is(j.TypesInfo.TypeOf(n), types.IsInteger) {
					return true
				}
			case *ast.AssignStmt:
				if (n.Tok == token.QUO_ASSIGN || n.Tok == token.REM_ASSIGN) && j.TypesInfo.Types[n.Rhs[0]].Value == nil && is(j.TypesInfo.TypeOf(n.Lhs[0]), types.IsInteger) {
					return true
				}
			case *ast.CallExpr:
				if !j.cannotCrash(n) {
					return true
				}
			}
		}
	}
	return false
}

func (j *judge) cannotCrash(c *ast.CallExpr) bool {
	if j.TypesInfo.Types[c.Fun].IsType() {
		_, basic := j.TypesInfo.TypeOf(c).Underlying().(*types.Basic)
		return basic
	}
	if j.functionDecls[j.callee(c)] != nil {
		return true
	}
	if _, ok := c.Fun.(*ast.FuncLit); ok {
		return true
	}
	switch name := j.builtin(c); name {
	case "":
	case "len", "cap", "append", "delete":
		return true
	default:
		return false
	}
	switch name := j.functionName(c); name {
	case "sync.WaitGroup.Done", "time.Sleep", "strconv.Itoa":
		return true
	case "strings.Repeat", "strings.NewReplacer":
		return false
	default:
		return (strings.HasPrefix(name, "math.") || strings.HasPrefix(name, "strings.")) && j.callee(c).Signature().Recv() == nil
	}
}

func (j *judge) startedHere(lit *ast.FuncLit) bool {
	c, ok := j.parents[lit].(*ast.CallExpr)
	if !ok {
		return false
	}
	g, ok := j.parents[c].(*ast.GoStmt)
	return ok && j.goroutines[g].body == lit.Body
}

func (e *writer) scopeName() string {
	if e.scope == "" {
		e.scope = e.temp("scope", "group", "workers")
	}
	return e.scope
}

func (e *writer) starts(g *ast.GoStmt) string {
	run := e.goroutines[g]
	scope := e.scopeName()
	code := ""
	if run.first {
		code = e.library("thread") + "::scope(|" + scope + "| {\n"
	}
	task := ""
	switch {
	case run.body != nil:
		task = "|| {\n" + e.body(run.body) + "}"
	case len(run.call.Args) == 1:
		task = e.expr(run.call.Fun).code
	default:
		task = "|| " + e.expr(run.call).code
	}
	if !run.crashes {
		return code + scope + ".spawn(" + task + ");\n"
	}
	e.helpers["go"] = startGoroutine
	return code + "go(" + scope + ", " + task + ");\n"
}

const startGoroutine = `
pub(super) fn go<'s>(
    scope: &'s std::thread::Scope<'s, '_>,
    run: impl FnOnce() + Send + 's,
) {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    scope.spawn(|| {
        if catch_unwind(AssertUnwindSafe(run)).is_err() {
            std::process::exit(101);
        }
    });
}
`
