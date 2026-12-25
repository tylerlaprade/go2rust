package main

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"

	"go2rust/facts"
	"go2rust/rules"
)

const (
	gcMaxOpenDefers            = 8
	gcMaxOpenDefersTimesReturn = 15
)

type deferLine int

const (
	deferLineReturn deferLine = iota
	deferLineBrace
	deferLineUnknown
)

func deferLineOf(info *types.Info, typ *ast.FuncType, body *ast.BlockStmt) deferLine {
	results := typ.Results.NumFields() > 0
	looping := map[string]bool{}
	labels := gcExits{info: info, passedLabels: map[string]bool{}, loopingLabels: looping}
	labels.stmts(body.List, false)
	c := gcExits{info: info, results: results, passedLabels: map[string]bool{}, loopingLabels: looping}
	c.stmts(body.List, false)
	switch {
	case c.deferRepeats, c.defers > gcMaxOpenDefers, c.defers*c.returns > gcMaxOpenDefersTimesReturn:
		return deferLineBrace
	case c.resultsLeaveInRange || !resultsStayOnStack(info, typ, body):
		return deferLineUnknown
	}
	return deferLineReturn
}

type gcExits struct {
	info                *types.Info
	results             bool
	passedLabels        map[string]bool
	loopingLabels       map[string]bool
	defers, returns     int
	deferRepeats        bool
	resultsLeaveInRange bool
}

func (c *gcExits) stmts(list []ast.Stmt, inLoop bool) {
	lastLabel := -1
	for i, s := range list {
		if _, ok := s.(*ast.LabeledStmt); ok {
			lastLabel = i
		}
	}
	dead := false
	for i, s := range list {
		label, labeled := s.(*ast.LabeledStmt)
		if dead && i > lastLabel && !labeled {
			continue
		}
		inLoop = inLoop || labeled && c.loopingLabels[label.Label.Name]
		c.stmt(s, inLoop)
		dead = c.terminates(s)
	}
}

func (c *gcExits) stmt(s ast.Stmt, inLoop bool) {
	switch s := s.(type) {
	case *ast.BlockStmt:
		c.stmts(s.List, inLoop)
	case *ast.LabeledStmt:
		c.passedLabels[s.Label.Name] = true
		c.stmt(s.Stmt, inLoop)
	case *ast.IfStmt:
		always, never := c.static(s.Cond)
		if !never {
			c.stmts(s.Body.List, inLoop)
		}
		if s.Else != nil && !always {
			c.stmt(s.Else, inLoop)
		}
	case *ast.ForStmt:
		if s.Cond != nil {
			if _, never := c.static(s.Cond); never {
				return
			}
		}
		c.stmts(s.Body.List, true)
	case *ast.RangeStmt:
		if rules.RangesOverFunc(c.info, s) {
			c.rangeOverFunc(s)
			return
		}
		c.stmts(s.Body.List, true)
	case *ast.SwitchStmt:
		c.stmts(c.clausesGcKeeps(s), inLoop)
	case *ast.TypeSwitchStmt:
		c.stmts(s.Body.List, inLoop)
	case *ast.SelectStmt:
		c.stmts(s.Body.List, inLoop)
	case *ast.CaseClause:
		c.stmts(s.Body, inLoop)
	case *ast.CommClause:
		c.stmts(s.Body, inLoop)
	case *ast.DeferStmt:
		c.defers++
		c.deferRepeats = c.deferRepeats || inLoop
	case *ast.ReturnStmt:
		c.returns++
	case *ast.BranchStmt:
		if s.Tok == token.GOTO && c.passedLabels[s.Label.Name] {
			c.loopingLabels[s.Label.Name] = true
		}
	case *ast.AssignStmt, *ast.BadStmt, *ast.DeclStmt, *ast.EmptyStmt, *ast.ExprStmt, *ast.GoStmt, *ast.IncDecStmt, *ast.SendStmt:
	default:
		panic("go2rust: a statement of an unknown kind")
	}
}

func (c *gcExits) clausesGcKeeps(s *ast.SwitchStmt) []ast.Stmt {
	tag := constant.MakeBool(true)
	if s.Tag != nil {
		tag = c.info.Types[s.Tag].Value
	}
	if tag == nil {
		return s.Body.List
	}
	var target *ast.CaseClause
clauses:
	for _, clause := range s.Body.List {
		clause := clause.(*ast.CaseClause)
		if clause.List == nil {
			target = clause
		}
		for _, x := range clause.List {
			value := c.info.Types[x].Value
			if value == nil {
				return s.Body.List
			}
			if constant.Compare(tag, token.EQL, value) {
				target = clause
				break clauses
			}
		}
	}
	switch {
	case target == nil:
		return nil
	case rules.FallsThrough(target.Body):
		return s.Body.List
	}
	return []ast.Stmt{target}
}

func (c *gcExits) rangeOverFunc(s *ast.RangeStmt) {
	written := c.exitsAsWritten(s.Body)
	inner := gcExits{info: c.info, results: c.results, passedLabels: c.passedLabels, loopingLabels: c.loopingLabels}
	inner.stmts(s.Body.List, false)
	c.deferRepeats = c.deferRepeats || written.defers > 0
	if written.returns > 0 {
		c.returns++
	}
	c.resultsLeaveInRange = c.resultsLeaveInRange || inner.returns > 0 && c.results
	c.resultsLeaveInRange = c.resultsLeaveInRange || inner.resultsLeaveInRange
}

func (c *gcExits) exitsAsWritten(body *ast.BlockStmt) gcExits {
	var written gcExits
	ast.Inspect(body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.DeferStmt:
			written.defers++
		case *ast.ReturnStmt:
			written.returns++
		case *ast.BranchStmt:
			if n.Tok == token.GOTO && c.passedLabels[n.Label.Name] {
				c.loopingLabels[n.Label.Name] = true
			}
		}
		return true
	})
	return written
}

func (c *gcExits) terminates(s ast.Stmt) bool {
	switch s := s.(type) {
	case *ast.BranchStmt:
		return s.Tok == token.GOTO
	case *ast.ReturnStmt:
		return true
	case *ast.ExprStmt:
		call, ok := ast.Unparen(s.X).(*ast.CallExpr)
		if !ok {
			return false
		}
		id, ok := ast.Unparen(call.Fun).(*ast.Ident)
		if !ok {
			return false
		}
		b, ok := c.info.Uses[id].(*types.Builtin)
		return ok && b.Name() == "panic"
	case *ast.IfStmt:
		always, never := c.static(s.Cond)
		return (never || c.terminates(s.Body)) && (always || s.Else != nil && c.terminates(s.Else))
	case *ast.BlockStmt:
		for i := len(s.List) - 1; i >= 0; i-- {
			if _, empty := s.List[i].(*ast.EmptyStmt); !empty {
				return c.terminates(s.List[i])
			}
		}
	}
	return false
}

func (c *gcExits) static(x ast.Expr) (always, never bool) {
	x = ast.Unparen(x)
	if v := c.info.Types[x].Value; v != nil {
		return constant.BoolVal(v), !constant.BoolVal(v)
	}
	switch x := x.(type) {
	case *ast.UnaryExpr:
		if x.Op == token.NOT {
			always, never = c.static(x.X)
			return never, always
		}
	case *ast.BinaryExpr:
		if x.Op != token.LAND && x.Op != token.LOR {
			break
		}
		leftAlways, leftNever := c.static(x.X)
		rightAlways, rightNever := c.static(x.Y)
		if x.Op == token.LAND {
			return leftAlways && rightAlways, leftNever || rightNever
		}
		return leftAlways || rightAlways, leftNever && rightNever
	}
	return false, false
}

func resultsStayOnStack(info *types.Info, typ *ast.FuncType, body *ast.BlockStmt) bool {
	named := map[types.Object]bool{}
	if typ.Results != nil {
		for _, field := range typ.Results.List {
			for _, name := range field.Names {
				named[info.Defs[name]] = name.Name != "_"
			}
		}
	}
	stay := true
	calledInPlace := map[*ast.FuncLit]bool{}
	mentions := func(n ast.Node) bool {
		found := false
		ast.Inspect(n, func(n ast.Node) bool {
			id, ok := n.(*ast.Ident)
			found = found || ok && named[info.Uses[id]]
			return !found
		})
		return found
	}
	addressed := func(x ast.Expr) bool {
		for {
			switch y := ast.Unparen(x).(type) {
			case *ast.Ident:
				return named[info.Uses[y]]
			case *ast.SelectorExpr:
				if isPointer(info.TypeOf(y.X)) {
					return false
				}
				x = y.X
			case *ast.IndexExpr:
				if !facts.MayBeArray(info.TypeOf(y.X)) {
					return false
				}
				x = y.X
			default:
				return false
			}
		}
	}
	ast.Inspect(body, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.GoStmt:
			if lit, ok := ast.Unparen(n.Call.Fun).(*ast.FuncLit); ok && mentions(lit) {
				stay = false
			}
		case *ast.CallExpr:
			if lit, ok := ast.Unparen(n.Fun).(*ast.FuncLit); ok {
				calledInPlace[lit] = true
			}
		case *ast.FuncLit:
			if !calledInPlace[n] && mentions(n) {
				stay = false
			}
		case *ast.RangeStmt:
			if rules.RangesOverFunc(info, n) && mentions(n) {
				stay = false
			}
		case *ast.UnaryExpr:
			if n.Op == token.AND && addressed(n.X) {
				stay = false
			}
		case *ast.SliceExpr:
			if facts.MayBeArray(info.TypeOf(n.X)) && addressed(n.X) {
				stay = false
			}
		case *ast.SelectorExpr:
			sel := info.Selections[n]
			if sel == nil || sel.Kind() != types.MethodVal || !addressed(n.X) {
				break
			}
			if recv := sel.Obj().(*types.Func).Signature().Recv(); recv != nil && isPointer(recv.Type()) && !isPointer(sel.Recv()) {
				stay = false
			}
		}
		return stay
	})
	return stay
}

func isPointer(t types.Type) bool {
	_, ok := t.Underlying().(*types.Pointer)
	return ok
}
