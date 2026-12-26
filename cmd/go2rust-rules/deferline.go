package main

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"

	"go2rust/facts"
	"go2rust/rules"
	"golang.org/x/tools/go/packages"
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

type gcLoop int

const (
	gcOutsideLoops gcLoop = iota
	gcMayBeInLoop
	gcInLoop
)

func deferLinesOf(p *packages.Package, open *loopsLeftOpen) map[token.Pos]deferLine {
	lines := map[token.Pos]deferLine{}
	seen := open.seenFrom(p)
	add := func(typ *ast.FuncType, body *ast.BlockStmt) {
		if body != nil && defers(body) {
			lines[body.Lbrace] = deferLineOf(p.TypesInfo, typ, body, seen)
		}
	}
	for _, file := range p.Syntax {
		ast.Inspect(file, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.FuncDecl:
				add(n.Type, n.Body)
			case *ast.FuncLit:
				add(n.Type, n.Body)
			}
			return true
		})
	}
	return lines
}

func defers(body *ast.BlockStmt) bool {
	found := false
	ast.Inspect(body, func(n ast.Node) bool {
		switch n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.DeferStmt:
			found = true
		}
		return !found
	})
	return found
}

func deferLineOf(info *types.Info, typ *ast.FuncType, body *ast.BlockStmt, open *loopsLeftOpen) deferLine {
	c, _ := exitsOf(info, typ, body, open)
	switch {
	case c.defersIn == gcInLoop, c.defers > gcMaxOpenDefers, c.defers*c.returns > gcMaxOpenDefersTimesReturn:
		return deferLineBrace
	case c.defersIn == gcMayBeInLoop, c.resultsLeaveInRange, !resultsStayOnStack(info, typ, body):
		return deferLineUnknown
	}
	return deferLineReturn
}

func exitsOf(info *types.Info, typ *ast.FuncType, body *ast.BlockStmt, open *loopsLeftOpen) (c gcExits, end gcLoop) {
	looping := map[string]bool{}
	labels := gcExits{info: info, open: open, passedLabels: map[string]bool{}, loopingLabels: looping}
	labels.stmts(body.List, gcOutsideLoops)
	c = gcExits{info: info, open: open, results: typ.Results.NumFields() > 0, passedLabels: map[string]bool{}, loopingLabels: looping}
	end = c.stmts(body.List, gcOutsideLoops)
	return c, end
}

type gcExits struct {
	info                *types.Info
	open                *loopsLeftOpen
	results             bool
	passedLabels        map[string]bool
	loopingLabels       map[string]bool
	defers, returns     int
	defersIn            gcLoop
	resultsLeaveInRange bool
}

func (c *gcExits) stmts(list []ast.Stmt, in gcLoop) gcLoop {
	lastLabel := -1
	for i, s := range list {
		if _, ok := s.(*ast.LabeledStmt); ok {
			lastLabel = i
		}
	}
	dead := false
	for i, s := range list {
		if _, labeled := s.(*ast.LabeledStmt); dead && i > lastLabel && !labeled {
			continue
		}
		in = c.stmt(s, in)
		dead = c.terminates(s)
	}
	return in
}

func (c *gcExits) stmt(s ast.Stmt, in gcLoop) gcLoop {
	switch s := s.(type) {
	case nil:
	case *ast.BlockStmt:
		return c.stmts(s.List, in)
	case *ast.LabeledStmt:
		c.passedLabels[s.Label.Name] = true
		if c.loopingLabels[s.Label.Name] {
			in = gcInLoop
		}
		return c.stmt(s.Stmt, in)
	case *ast.IfStmt:
		in = c.exprs(c.stmt(s.Init, in), s.Cond)
		always, never := c.static(s.Cond)
		switch {
		case always:
			return c.stmts(s.Body.List, in)
		case never:
			return c.stmt(s.Else, in)
		}
		c.stmts(s.Body.List, in)
		c.stmt(s.Else, in)
	case *ast.ForStmt:
		in = c.stmt(s.Init, in)
		if s.Cond != nil {
			in = c.exprs(in, s.Cond)
			if _, never := c.static(s.Cond); never {
				return in
			}
		}
		in = c.stmt(s.Post, in)
		c.stmts(s.Body.List, gcInLoop)
	case *ast.RangeStmt:
		in = c.exprs(in, s.X)
		if rules.RangesOverFunc(c.info, s) {
			return c.rangeOverFunc(s, in)
		}
		c.stmts(s.Body.List, gcInLoop)
		return c.iterationVariables(s, in)
	case *ast.SwitchStmt:
		in = c.stmt(s.Init, in)
		if s.Tag != nil {
			in = c.exprs(in, s.Tag)
		}
		return c.clauses(c.clausesGcKeeps(s), in)
	case *ast.TypeSwitchStmt:
		return c.clauses(s.Body.List, c.stmt(s.Assign, c.stmt(s.Init, in)))
	case *ast.SelectStmt:
		return c.clauses(s.Body.List, in)
	case *ast.DeferStmt:
		in = c.callLater(s.Call, in)
		c.defers++
		c.defersIn = max(c.defersIn, in)
	case *ast.GoStmt:
		in = c.callLater(s.Call, in)
	case *ast.ReturnStmt:
		c.returns++
		in = c.exprs(in, s)
	case *ast.BranchStmt:
		if s.Tok == token.GOTO && c.passedLabels[s.Label.Name] {
			c.loopingLabels[s.Label.Name] = true
		}
	case *ast.AssignStmt, *ast.DeclStmt, *ast.ExprStmt, *ast.IncDecStmt, *ast.SendStmt:
		in = c.exprs(in, s)
	case *ast.BadStmt, *ast.EmptyStmt:
	default:
		panic("go2rust: a statement of an unknown kind")
	}
	return in
}

func (c *gcExits) clauses(list []ast.Stmt, in gcLoop) gcLoop {
	for _, clause := range list {
		switch clause := clause.(type) {
		case *ast.CaseClause:
			for _, x := range clause.List {
				in = c.exprs(in, x)
			}
			c.stmts(clause.Body, in)
		case *ast.CommClause:
			in = c.stmt(clause.Comm, in)
			c.stmts(clause.Body, in)
		default:
			panic("go2rust: a clause of an unknown kind")
		}
	}
	return in
}

func (c *gcExits) exprs(in gcLoop, n ast.Node) gcLoop {
	if c.open.mayBeLeftBy(c.info, n) {
		return max(in, gcMayBeInLoop)
	}
	return in
}

func (c *gcExits) callLater(call *ast.CallExpr, in gcLoop) gcLoop {
	switch fun := ast.Unparen(call.Fun).(type) {
	case *ast.FuncLit, *ast.Ident:
	case *ast.SelectorExpr:
		in = c.exprs(in, fun.X)
	default:
		in = c.exprs(in, fun)
	}
	for _, x := range call.Args {
		in = c.exprs(in, x)
	}
	return in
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

func (c *gcExits) iterationVariables(s *ast.RangeStmt, in gcLoop) gcLoop {
	for _, variable := range []ast.Expr{s.Key, s.Value} {
		if variable != nil {
			in = c.exprs(in, variable)
		}
	}
	return in
}

func (c *gcExits) rangeOverFunc(s *ast.RangeStmt, in gcLoop) gcLoop {
	written := c.exitsAsWritten(s.Body)
	inner := gcExits{info: c.info, open: c.open, results: c.results, passedLabels: c.passedLabels, loopingLabels: c.loopingLabels}
	if inner.stmts(s.Body.List, inner.iterationVariables(s, gcOutsideLoops)) != gcOutsideLoops {
		in = max(in, gcMayBeInLoop)
	}
	if written.defers > 0 {
		c.defersIn = gcInLoop
	}
	if written.returns > 0 {
		c.returns++
	}
	c.resultsLeaveInRange = c.resultsLeaveInRange || inner.returns > 0 && c.results
	c.resultsLeaveInRange = c.resultsLeaveInRange || inner.resultsLeaveInRange
	return in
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
