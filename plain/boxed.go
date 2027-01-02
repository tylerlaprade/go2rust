package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"

	"go2rust/rules"
)

type boxPlan struct {
	functions map[*types.Func]bool
	checks    map[ast.Stmt]boxCheck
	dropped   map[ast.Stmt]*ast.CallExpr
	made      map[*ast.CallExpr]bool
	words     map[*ast.CallExpr]*ast.Ident
	errors    map[types.Object]bool
	held      map[types.Object]bool
	unread    map[ast.Node]bool
	tested    map[*ast.CallExpr]bool
	library   map[types.Object]bool
	atOnce    map[*ast.CallExpr]bool
	numbers   bool
	against   []Refusal
}

type boxCheck struct {
	call       *ast.CallExpr
	test       *ast.IfStmt
	value, err *types.Var
	fail, okay ast.Stmt
	failFirst  bool
	kept, told bool
	passes     bool
}

func newBoxPlan() boxPlan {
	return boxPlan{functions: map[*types.Func]bool{}, checks: map[ast.Stmt]boxCheck{}, dropped: map[ast.Stmt]*ast.CallExpr{}, made: map[*ast.CallExpr]bool{}, words: map[*ast.CallExpr]*ast.Ident{}, errors: map[types.Object]bool{}, held: map[types.Object]bool{}, unread: map[ast.Node]bool{}, tested: map[*ast.CallExpr]bool{}, library: map[types.Object]bool{}, atOnce: map[*ast.CallExpr]bool{}}
}

func planBoxes(judges []*judge) {
	plan := newBoxPlan()
	for _, j := range judges {
		j.boxes = &plan
		for _, d := range j.declaredFunctions() {
			fn := j.TypesInfo.Defs[d.Name].(*types.Func)
			if d.Body != nil && boxable(fn.Signature()) {
				plan.functions[fn] = true
			}
		}
		plan.numbers = plan.numbers || j.readsNumbers()
		j.boxLibraryErrors()
	}
	if len(plan.functions) == 0 && !plan.numbers {
		return
	}
	for _, j := range judges {
		j.boxCalls()
	}
	for _, j := range judges {
		j.boxReturns()
		j.boxRest()
	}
	if len(plan.against) > 0 {
		against := plan.against
		plan = newBoxPlan()
		for _, j := range judges {
			j.boxLibraryErrors()
		}
		plan.against = against
	}
}

func (p *boxPlan) holds(err types.Object) bool {
	return p.errors[err] || p.library[err]
}

func boxable(sig *types.Signature) bool {
	rs := sig.Results()
	return (rs.Len() == 1 || rs.Len() == 2) && rs.At(0).Name() == "" && failure(rs.At(rs.Len()-1).Type()) && (rs.Len() == 1 || !failure(rs.At(0).Type()))
}

func (j *judge) declaredFunctions() []*ast.FuncDecl {
	var all []*ast.FuncDecl
	for _, f := range j.Syntax {
		for _, d := range f.Decls {
			if d, ok := d.(*ast.FuncDecl); ok {
				all = append(all, d)
			}
		}
	}
	return all
}

func (j *judge) notBoxed(at ast.Node, why string) {
	j.boxes.against = append(j.boxes.against, Refusal{Position: j.Fset.PositionFor(at.Pos(), false), Reason: why})
}

func (j *judge) boxed(x ast.Expr) bool {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	return ok && (j.boxes.functions[j.callee(c)] || j.boxes.numbers && parsesNumber(j.functionName(c)))
}

func (j *judge) readsNumbers() bool {
	return slices.ContainsFunc(j.Syntax, func(f *ast.File) bool {
		for n := range ast.Preorder(f) {
			if c, ok := n.(*ast.CallExpr); ok && parsesNumber(j.functionName(c)) {
				return true
			}
		}
		return false
	})
}

func (j *judge) onlyTested(c *ast.CallExpr) bool {
	return j.parsed[c] || j.boxes.tested[c]
}

func (j *judge) boxCalls() {
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch n := n.(type) {
			case *ast.Ident:
				if fn, ok := j.TypesInfo.Uses[n].(*types.Func); ok && j.boxes.functions[fn] && !j.calledBy(n) {
					j.notBoxed(n, "a function that returns an error is kept as a value")
				}
			case *ast.CallExpr:
				if j.boxed(n) && !j.numberTestedWithMore(n) {
					if why := j.boxCall(n); why != "" {
						j.notBoxed(n, why)
					}
				}
			}
		}
	}
}

func (j *judge) calledBy(id *ast.Ident) bool {
	var fun ast.Expr = id
	if s, ok := j.parents[id].(*ast.SelectorExpr); ok && s.Sel == id {
		fun = s
	}
	c, ok := j.parents[fun].(*ast.CallExpr)
	return ok && c.Fun == fun
}

func (j *judge) boxCall(c *ast.CallExpr) string {
	pair := j.callee(c).Signature().Results().Len() == 2
	switch p := j.parents[c].(type) {
	case *ast.ExprStmt:
		j.boxes.tested[c] = true
		return ""
	case *ast.ReturnStmt:
		return ""
	case *ast.BinaryExpr:
		if p.X == c && (p.Op == token.NEQ || p.Op == token.EQL) && j.TypesInfo.Types[p.Y].IsNil() {
			return ""
		}
	case *ast.AssignStmt:
		if !slices.ContainsFunc(p.Lhs, func(x ast.Expr) bool { return !isBlank(x) }) {
			j.boxes.dropped[p], j.boxes.tested[c] = c, true
			return ""
		}
		return j.boxSet(c, p, pair)
	}
	return "an error is returned and not checked right away"
}

func (j *judge) boxSet(c *ast.CallExpr, set *ast.AssignStmt, pair bool) string {
	const unchecked = "an error is returned and not checked right away"
	last := set.Lhs[len(set.Lhs)-1]
	if isBlank(last) {
		return "a value is read without checking the error beside it"
	}
	id, ok := last.(*ast.Ident)
	if !ok || set.Tok != token.DEFINE {
		return unchecked
	}
	err, _ := j.TypesInfo.Defs[id].(*types.Var)
	if err == nil {
		return unchecked
	}
	check := boxCheck{call: c, err: err}
	if pair && !isBlank(set.Lhs[0]) {
		check.value, _ = j.TypesInfo.Defs[set.Lhs[0].(*ast.Ident)].(*types.Var)
		if check.value == nil || j.owners[check.value] {
			return "the value beside an error goes into a variable that already exists or is shared"
		}
	}
	scope, next := j.parents[set], false
	switch at := scope.(type) {
	case *ast.IfStmt:
		if at.Init == set {
			check.test = at
		}
	case *ast.BlockStmt:
		check.test, next = testAfter(at.List, set), true
	case *ast.CaseClause:
		check.test, next = testAfter(at.Body, set), true
	}
	if check.test == nil || next && check.test.Init != nil || !j.testsError(check.test.Cond, err) {
		if !pair && j.onlyTests(set, err) {
			j.boxes.errors[err], j.boxes.held[err] = true, true
			return ""
		}
		return unchecked
	}
	cmp := check.test.Cond.(*ast.BinaryExpr)
	check.failFirst = cmp.Op == token.NEQ
	check.fail, check.okay = check.test.Body, check.test.Else
	if !check.failFirst {
		check.fail, check.okay = check.okay, check.fail
	}
	leaves := check.failFirst && check.okay == nil && j.endsPath(check.test.Body)
	for n := range ast.Preorder(scope) {
		id, ok := n.(*ast.Ident)
		if !ok || j.TypesInfo.Uses[id] == nil {
			continue
		}
		failed := check.fail != nil && check.fail.Pos() <= id.Pos() && id.Pos() < check.fail.End()
		switch j.TypesInfo.Uses[id] {
		case err:
			if id == ast.Unparen(cmp.X) {
				continue
			}
			if !failed {
				return "an error is read outside the branch that checks it"
			}
			if j.enclosing(id) != j.enclosing(check.test) || !j.boxUse(id) {
				return "an error is used for more than its text or returning it"
			}
			check.told = true
		case check.value:
			if !leaves && id.Pos() >= check.test.End() {
				return "the value beside an error is read after a check that doesn't leave"
			}
			if failed && !j.returnedBesideError(id) {
				return "a value returned with an error is read"
			}
			check.kept = check.kept || !failed
		}
	}
	check.passes = check.okay == nil && j.passesOn(check.test.Body, err)
	if j.functionName(c) == "strconv.Atoi" {
		j.boxes.library[err] = true
	}
	j.boxes.errors[err], j.boxes.tested[c] = true, !check.told
	if next {
		j.boxes.checks[set] = check
	} else {
		j.boxes.checks[check.test] = check
	}
	return ""
}

func (j *judge) testsError(x ast.Expr, err types.Object) bool {
	cmp, ok := x.(*ast.BinaryExpr)
	return ok && (cmp.Op == token.NEQ || cmp.Op == token.EQL) && j.object(cmp.X) == err && j.TypesInfo.Types[cmp.Y].IsNil()
}

func (j *judge) onlyTests(set *ast.AssignStmt, err types.Object) bool {
	fn := j.enclosing(set)
	for n := range ast.Preorder(fn) {
		id, ok := n.(*ast.Ident)
		if !ok || j.TypesInfo.Uses[id] != err {
			continue
		}
		if test, ok := j.parents[id].(ast.Expr); !ok || !j.testsError(test, err) || j.enclosing(id) != fn {
			return false
		}
	}
	return true
}

func (j *judge) returnedBesideError(id *ast.Ident) bool {
	r, ok := j.parents[id].(*ast.ReturnStmt)
	if !ok || len(r.Results) != 2 || r.Results[0] != ast.Expr(id) || j.TypesInfo.Types[r.Results[1]].IsNil() {
		return false
	}
	d, ok := j.enclosing(r).(*ast.FuncDecl)
	return ok && j.boxes.functions[j.TypesInfo.Defs[d.Name].(*types.Func)]
}

func testAfter(list []ast.Stmt, s ast.Stmt) *ast.IfStmt {
	i := slices.Index(list, s)
	if i < 0 || i+1 == len(list) {
		return nil
	}
	test, _ := list[i+1].(*ast.IfStmt)
	return test
}

func (j *judge) endsPath(body *ast.BlockStmt) bool {
	if j.endsIn(body) {
		return true
	}
	if len(body.List) == 0 {
		return false
	}
	last, ok := body.List[len(body.List)-1].(*ast.BranchStmt)
	return ok && (last.Tok == token.CONTINUE || last.Tok == token.BREAK)
}

func (j *judge) boxUse(id *ast.Ident) bool {
	switch p := j.parents[id].(type) {
	case *ast.CallExpr:
		return j.printsText(p) || slices.Contains([]string{"fmt.Sprintf", "fmt.Errorf"}, j.functionName(p))
	case *ast.ReturnStmt:
		d, ok := j.enclosing(p).(*ast.FuncDecl)
		return ok && p.Results[len(p.Results)-1] == ast.Expr(id) && j.boxes.functions[j.TypesInfo.Defs[d.Name].(*types.Func)]
	case *ast.SelectorExpr:
		c, ok := j.parents[p].(*ast.CallExpr)
		if ok && c.Fun == p && p.Sel.Name == "Error" {
			j.boxes.words[c] = id
			return true
		}
	}
	return false
}

func (j *judge) passesOn(body *ast.BlockStmt, err *types.Var) bool {
	if len(body.List) != 1 || j.hasComment(body) {
		return false
	}
	r, ok := body.List[0].(*ast.ReturnStmt)
	return ok && len(r.Results) > 0 && j.object(r.Results[len(r.Results)-1]) == err
}

func (j *judge) hasComment(n ast.Node) bool {
	for _, f := range j.Syntax {
		for _, group := range f.Comments {
			if n.Pos() < group.Pos() && group.Pos() < n.End() {
				return true
			}
		}
	}
	return false
}

func (j *judge) boxReturns() {
	for _, d := range j.declaredFunctions() {
		fn := j.TypesInfo.Defs[d.Name].(*types.Func)
		if !j.boxes.functions[fn] {
			continue
		}
		for n := range ast.Preorder(d.Body) {
			if r, ok := n.(*ast.ReturnStmt); ok && j.enclosing(r) == d {
				if why := j.boxReturn(d, r, fn.Signature().Results()); why != "" {
					j.notBoxed(r, why)
				}
			}
		}
	}
}

func (j *judge) boxReturn(d *ast.FuncDecl, r *ast.ReturnStmt, results *types.Tuple) string {
	const other = "an error is returned that no rule covers"
	last := ast.Unparen(r.Results[len(r.Results)-1])
	c, called := last.(*ast.CallExpr)
	if called && j.boxed(last) {
		if len(r.Results) == 1 && types.Identical(j.callee(c).Signature().Results(), results) {
			return ""
		}
		return "a returned error goes on beside a value or as another type"
	}
	if j.TypesInfo.Types[last].IsNil() {
		return ""
	}
	if called && len(r.Results) == 1 && saysWhy[j.functionName(c)] && j.callee(c).Signature().Results().Len() == 1 {
		j.boxes.atOnce[c] = true
		return ""
	}
	switch {
	case j.singleError(j.TypesInfo.TypeOf(last)):
	case called && j.functionName(c) == "errors.New":
		j.boxes.made[c] = true
	case called && j.functionName(c) == "fmt.Errorf":
		for _, x := range c.Args[1:] {
			if failure(j.TypesInfo.TypeOf(x)) && !j.boxes.holds(j.object(x)) {
				return "an error that may be nil goes into another error's text"
			}
		}
		j.boxes.made[c] = true
	case !j.boxes.holds(j.object(last)):
		return other
	}
	if len(r.Results) == 2 {
		if !j.neverRead(d, r.Results[0]) {
			return "the value returned with an error is worked out"
		}
		for n := range ast.Preorder(r.Results[0]) {
			j.boxes.unread[n] = true
		}
	}
	return ""
}

func (j *judge) neverRead(d *ast.FuncDecl, x ast.Expr) bool {
	x = ast.Unparen(x)
	if tv := j.TypesInfo.Types[x]; tv.Value != nil || tv.IsNil() {
		return true
	}
	if list, ok := x.(*ast.CompositeLit); ok {
		return len(list.Elts) == 0
	}
	if address, ok := x.(*ast.UnaryExpr); ok && address.Op == token.AND {
		if v, ok := j.object(address.X).(*types.Var); ok && v.Parent() != j.Types.Scope() {
			return true
		}
		_, made := ast.Unparen(address.X).(*ast.CompositeLit)
		return made && j.neverRead(d, address.X)
	}
	v, ok := j.object(x).(*types.Var)
	if !ok || v.Parent() == j.Types.Scope() {
		return false
	}
	for n := range ast.Preorder(d.Body) {
		switch n := n.(type) {
		case *ast.FuncLit:
			if j.usesIn(n, v) > 0 {
				return false
			}
		case *ast.UnaryExpr:
			if n.Op == token.AND && j.usesIn(n, v) > 0 {
				return false
			}
		}
	}
	return true
}

func (j *judge) boxRest() {
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			if _, open := n.(*ast.InterfaceType); open {
				j.notBoxed(n, "an interface may hold an error")
			}
			if j.failure != nil {
				continue
			}
			switch n := n.(type) {
			case *ast.FuncType:
				j.boxType(n)
			case *ast.Ident:
				v, ok := j.TypesInfo.Defs[n].(*types.Var)
				if ok && failure(v.Type()) && n.Name != "_" && !j.boxes.errors[v] && !j.libraryError(n) {
					j.notBoxed(n, "an error is kept in a variable")
				}
			case *ast.BinaryExpr:
				x, y := j.TypesInfo.Types[n.X], j.TypesInfo.Types[n.Y]
				if (failure(x.Type) || failure(y.Type)) && !x.IsNil() && !y.IsNil() {
					j.notBoxed(n, "errors are compared by identity")
				}
			case *ast.CallExpr:
				switch name := j.functionName(n); name {
				case "errors.New", "fmt.Errorf":
					if !j.boxes.made[n] {
						j.notBoxed(n, "an error is made and not returned")
					}
				case "errors.Is", "errors.As", "errors.Unwrap", "errors.Join":
					j.notBoxed(n, "it uses "+name)
				}
			}
		}
	}
}

func (j *judge) boxType(t *ast.FuncType) {
	d, ok := j.parents[t].(*ast.FuncDecl)
	if ok && j.boxes.functions[j.TypesInfo.Defs[d.Name].(*types.Func)] {
		if takesError(t.Params, j.TypesInfo) {
			j.notBoxed(t, "a function takes an error")
		}
		return
	}
	if takesError(t.Params, j.TypesInfo) || takesError(t.Results, j.TypesInfo) {
		j.notBoxed(t, "a function takes an error, or returns one in a way no rule covers")
	}
}

func takesError(fields *ast.FieldList, info *types.Info) bool {
	return fields != nil && slices.ContainsFunc(fields.List, func(f *ast.Field) bool { return failure(info.TypeOf(f.Type)) })
}

func (j *judge) libraryError(id *ast.Ident) bool {
	set, ok := j.parents[id].(*ast.AssignStmt)
	if !ok || len(set.Rhs) != 1 {
		return false
	}
	c, ok := ast.Unparen(set.Rhs[0]).(*ast.CallExpr)
	if !ok {
		return false
	}
	fn := j.callee(c)
	return fn != nil && fn.Pkg() != nil && fn.Pkg() != j.Types && j.local[fn.Pkg().Path()] == ""
}

func (e *writer) boxedType(results []string) string {
	if e.failure != nil {
		return "Result<" + tuple(results) + ", " + e.name(e.failure.Obj()) + ">"
	}
	e.helpers["error"] = "use std::error::Error;"
	return "Result<" + tuple(results) + ", Box<dyn Error>>"
}

func (e *writer) boxedReturn(r *ast.ReturnStmt) string {
	last := ast.Unparen(r.Results[len(r.Results)-1])
	switch {
	case e.boxed(last):
		value := e.expr(last).code
		if e.functionName(last) == "strconv.Atoi" {
			value += ".map_err(|err| err.into())"
		}
		return e.give(r, value)
	case e.TypesInfo.Types[last].IsNil() && len(r.Results) == 1:
		return e.give(r, "Ok(())")
	case e.TypesInfo.Types[last].IsNil():
		if e.byteResults[e.fn.Sig.Results().At(0)] {
			return e.give(r, "Ok("+e.lastLine(r.Results[0])+")")
		}
		return e.give(r, "Ok("+e.returned(r, r.Results[0], nil)+")")
	}
	if e.singleError(e.typ(last)) {
		return e.give(r, "Err("+e.plainValue(last).code+")")
	}
	if c, ok := last.(*ast.CallExpr); ok {
		if e.boxes.atOnce[c] {
			return e.expr(c).code + "?;\n" + e.give(r, "Ok(())")
		}
		return e.give(r, "Err("+e.boxedText(c)+".into())")
	}
	if e.boxes.library[e.object(last)] {
		return e.passedError(r, last)
	}
	return e.give(r, "Err("+e.expr(last).code+")")
}

func (e *writer) ownText(x ast.Expr) bool {
	v, ok := e.object(x).(*types.Var)
	return ok && is(v.Type(), types.IsString) && e.textOf(v.Type()) == nil && v.Parent() != e.Package.Types.Scope() && e.holding(x).form == itself
}

func (e *writer) boxedText(c *ast.CallExpr) string {
	if e.functionName(c) == "fmt.Errorf" {
		d := e.pattern(c.Args)
		if text, fixed := d.fixed(); fixed {
			return rules.TextLiteral(text)
		}
		return d.write("format")
	}
	x := ast.Unparen(c.Args[0])
	if k := e.TypesInfo.Types[x].Value; k != nil {
		if constant.StringVal(k) == "" {
			return `""`
		}
		return e.expr(x).code
	}
	if v, ok := e.object(x).(*types.Var); ok && (e.ownText(x) || e.lent[v]) {
		return e.expr(x).code
	}
	if parts := e.parts(x); len(parts) > 1 {
		return e.format(parts)
	}
	return e.value(x).code
}

func (e *writer) boxCheck(c boxCheck) string {
	call, err, value := e.expr(c.call).code, "_", "_"
	if c.told {
		err = e.name(c.err)
	}
	if c.kept {
		value = e.changeable(c.value) + e.name(c.value)
		e.ownedBytes[c.value] = e.byteText[c.value]
	} else if c.call != nil && e.callee(c.call).Signature().Results().Len() == 1 {
		value = "()"
	}
	if c.passes {
		if c.kept {
			return "let " + value + " = " + call + "?;\n"
		}
		return call + "?;\n"
	}
	if c.kept && c.okay == nil {
		if !c.told {
			return "let Ok(" + value + ") = " + call + " else " + e.stmt(c.fail) + ";\n"
		}
		return "let " + value + " = match " + call + " {\nOk(value) => value,\nErr(" + err + ") => " + e.stmt(c.fail) + "};\n"
	}
	other := func(s ast.Stmt) string {
		if s == nil {
			return ""
		}
		return "else " + e.stmt(s)
	}
	fails, goes := "Err("+err+")", "Ok("+value+")"
	switch {
	case c.failFirst && !c.kept && c.told:
		return "if let " + fails + " = " + call + " " + e.stmt(c.fail) + other(c.okay)
	case c.failFirst && !c.kept:
		return "if " + call + ".is_err() " + e.stmt(c.fail) + other(c.okay)
	case !c.failFirst && !c.told && c.kept:
		return "if let " + goes + " = " + call + " " + e.stmt(c.okay) + other(c.fail)
	case !c.failFirst && !c.told:
		return "if " + call + ".is_ok() " + e.stmt(c.okay) + other(c.fail)
	}
	arms := []string{goes + " => " + e.arm(c.okay), fails + " => " + e.arm(c.fail)}
	if c.failFirst {
		slices.Reverse(arms)
	}
	return "match " + call + " {\n" + arms[0] + arms[1] + "}\n"
}

func (e *writer) arm(s ast.Stmt) string {
	if _, ok := s.(*ast.BlockStmt); ok {
		return e.stmt(s)
	}
	return "{\n" + e.stmt(s) + "}\n"
}
