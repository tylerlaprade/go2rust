package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
)

type looks struct {
	lent  map[*types.Var]bool
	fixed map[*types.Func]bool
}

func planLooks(judges []*judge) looks {
	plan := looks{map[*types.Var]bool{}, map[*types.Func]bool{}}
	each := func(do func(*judge, *ast.FuncDecl, *types.Func)) {
		for _, j := range judges {
			for _, f := range j.Syntax {
				for _, d := range f.Decls {
					if d, ok := d.(*ast.FuncDecl); ok && d.Body != nil {
						do(j, d, j.TypesInfo.Defs[d.Name].(*types.Func))
					}
				}
			}
		}
	}
	each(func(j *judge, d *ast.FuncDecl, fn *types.Func) {
		sig := fn.Signature()
		if recv := sig.Recv(); recv != nil && j.mayLend(recv) && !j.hiddenWhenLent(fn) {
			plan.lent[recv] = true
		}
		for v := range sig.Params().Variables() {
			if j.mayLend(v) {
				plan.lent[v] = true
			}
		}
		if results := sig.Results(); results.Len() == 1 && results.At(0).Name() == "" && plainText(results.At(0).Type()) {
			plan.fixed[fn] = true
		}
	})
	for changed := true; changed; {
		changed = false
		each(func(j *judge, d *ast.FuncDecl, fn *types.Func) {
			for n := range ast.Preorder(d.Body) {
				if id, ok := n.(*ast.Ident); ok {
					if v, ok := j.TypesInfo.Uses[id].(*types.Var); ok && plan.lent[v] && !j.onlyLooks(plan, id) {
						delete(plan.lent, v)
						changed = true
					}
				}
			}
			if plan.fixed[fn] && !j.returnsFixedText(plan, d) {
				delete(plan.fixed, fn)
				changed = true
			}
		})
	}
	return plan
}

var hiddenMethods = []string{"into", "try_into"}

func (j *judge) hiddenWhenLent(fn *types.Func) bool {
	return slices.Contains(hiddenMethods, unmarked(j.rustName(fn)))
}

func plainText(t types.Type) bool {
	basic, ok := types.Unalias(t).(*types.Basic)
	return ok && basic.Info()&types.IsString != 0
}

func (j *judge) mayLend(v *types.Var) bool {
	if j.byteText[v] || j.data[v] || j.raw[v] {
		return false
	}
	switch v.Type().Underlying().(type) {
	case *types.Basic:
		return plainText(v.Type())
	case *types.Struct, *types.Array:
		return needsClone(v.Type()) && !j.record(v.Type()) && sharesNothing(v.Type())
	}
	return false
}

func sharesNothing(t types.Type) bool {
	switch t := t.Underlying().(type) {
	case *types.Basic:
		return true
	case *types.Array:
		return sharesNothing(t.Elem())
	case *types.Struct:
		for f := range t.Fields() {
			if !sharesNothing(f.Type()) {
				return false
			}
		}
		return true
	}
	return false
}

func (j *judge) onlyLooks(plan looks, id *ast.Ident) bool {
	x, part := ast.Expr(id), false
	for {
		switch p := j.parents[x].(type) {
		case *ast.ParenExpr:
			x = p
			continue
		case *ast.SelectorExpr:
			sel := j.TypesInfo.Selections[p]
			if sel == nil {
				return false
			}
			if sel.Kind() == types.FieldVal {
				x, part = p, true
				continue
			}
			recv := sel.Obj().(*types.Func).Signature().Recv()
			_, pointer := recv.Type().Underlying().(*types.Pointer)
			return sel.Kind() == types.MethodVal && !pointer && (part || plan.lent[recv])
		case *ast.IndexExpr:
			if p.X == x && !j.isMap(x) {
				x, part = p, true
				continue
			}
		}
		break
	}
	whole := !part && !plainText(j.TypesInfo.TypeOf(x))
	switch p := j.parents[x].(type) {
	case *ast.AssignStmt:
		return !slices.Contains(p.Lhs, x) && (part || p.Tok == token.ADD_ASSIGN)
	case *ast.IncDecStmt, *ast.SliceExpr:
		return false
	case *ast.UnaryExpr:
		return p.Op != token.AND
	case *ast.BinaryExpr, *ast.SwitchStmt, *ast.CaseClause, *ast.RangeStmt:
		return !whole
	case *ast.IndexExpr:
		return part || !j.written(p)
	case *ast.CallExpr:
		if part {
			return true
		}
		if name := j.builtin(p); name != "" {
			return name == "len" || name == "delete"
		}
		if v := j.parameter(p, x); v != nil {
			return plan.lent[v]
		}
		return !whole && j.logs(p) || !whole && slices.Contains([]string{"fmt.Print", "fmt.Println", "fmt.Printf", "fmt.Sprintf", "fmt.Errorf", "errors.New", "strings.Contains", "strings.HasPrefix", "strings.HasSuffix", "strings.TrimSpace", "strings.ToUpper", "strings.Split", "strings.Join", "strings.Repeat", "strings.Replace", "strings.ReplaceAll", "strings.ToLower", "strings.TrimPrefix", "strings.TrimSuffix", "strconv.Atoi", "strconv.ParseInt", pathDir, pathJoin}, j.functionName(p)) || !whole && (takesPath[j.functionName(p)] || slices.Contains(writesText, j.functionName(p)))
	}
	return part
}

func (j *judge) written(place ast.Expr) bool {
	switch p := j.parents[place].(type) {
	case *ast.ParenExpr:
		return j.written(p)
	case *ast.AssignStmt:
		return slices.Contains(p.Lhs, place)
	case *ast.IncDecStmt:
		return true
	}
	return false
}

func (j *judge) parameter(c *ast.CallExpr, x ast.Expr) *types.Var {
	fn := j.callee(c)
	if !j.ownFunction(fn) {
		return nil
	}
	i := slices.Index(c.Args, x)
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok {
		if sel := j.TypesInfo.Selections[s]; sel != nil && sel.Kind() == types.MethodExpr {
			if i--; i < 0 {
				return fn.Signature().Recv()
			}
		}
	}
	if i < 0 || i >= fn.Signature().Params().Len() {
		return nil
	}
	return fn.Signature().Params().At(i)
}

func (j *judge) returnsFixedText(plan looks, d *ast.FuncDecl) bool {
	found := false
	for n := range ast.Preorder(d.Body) {
		if r, ok := n.(*ast.ReturnStmt); ok && j.enclosing(r) == d {
			if x := r.Results[0]; j.TypesInfo.Types[x].Value == nil && !j.givesFixedText(plan, x) {
				return false
			}
			found = true
		}
	}
	return found
}

func (j *judge) givesFixedText(plan looks, x ast.Expr) bool {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	return ok && plan.fixed[j.callee(c)]
}

func (e *writer) lentAs(v *types.Var) borrow {
	if plainText(v.Type()) {
		return textLiteral
	}
	return byRef
}

func (e *writer) lentType(v *types.Var) string {
	if plainText(v.Type()) {
		return "&str"
	}
	return "&" + e.rust(v.Type())
}

func (e *writer) lend(c *ast.CallExpr, x ast.Expr) string {
	if e.changesDuring(c, x) {
		return "&" + e.value(x)
	}
	if v := e.variable(x); e.startUp.late[v] && !plainText(v.Type()) {
		return "&" + e.name(v)
	}
	return e.ref(x)
}

func (e *writer) changesDuring(c *ast.CallExpr, x ast.Expr) bool {
	if e.TypesInfo.Types[x].Value != nil {
		return false
	}
	others := c.Args
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && e.TypesInfo.Selections[s] != nil {
		others = append([]ast.Expr{s.X}, others...)
	}
	for _, other := range others {
		if other == x {
			continue
		}
		for n := range ast.Preorder(other) {
			if call, ok := n.(*ast.CallExpr); ok && e.callsFunction(call) && e.mayChange(call) {
				return true
			}
		}
	}
	return false
}

func (e *writer) mayChange(c *ast.CallExpr) bool {
	given := c.Args
	if s, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && e.TypesInfo.Selections[s] != nil {
		given = append([]ast.Expr{s.X}, given...)
	}
	return slices.ContainsFunc(given, func(x ast.Expr) bool {
		if e.TypesInfo.Types[x].IsType() || sharesNothing(e.typ(x)) {
			return false
		}
		v := e.parameter(c, x)
		return v == nil || !e.loans[v]
	})
}

func (e *writer) receiverOf(c *ast.CallExpr, x ast.Expr) string {
	if recv := e.callee(c).Signature().Recv(); e.lent[recv] && !e.changesDuring(c, x) {
		return e.expr(x)
	}
	return e.value(x)
}
