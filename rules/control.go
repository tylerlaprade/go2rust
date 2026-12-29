package rules

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"sort"
	"strings"

	"go2rust/facts"
)

// ---- for (3.5).

func (e *Emitter) forStmt(s *ast.ForStmt) string {
	var b strings.Builder
	scoped := len(e.loopVars(s.Init)) > 0
	if scoped {
		b.WriteString("{\n")
	}
	if s.Init != nil {
		b.WriteString(e.stmt(s.Init))
	}
	// for { … } is Rust's loop; for cond { … } its while.
	loop := "loop"
	if s.Cond != nil {
		loop = "while " + e.condition(s.Cond)
	}
	// Each iteration has its own copy of the variables the init
	// declares (Go 1.22): before the post statement, each shared one is
	// rebound to a new variable holding its current value, so a closure
	// from this iteration keeps this iteration's variable.
	var renew strings.Builder
	renews := facts.EachPassHasItsOwnVariables(e.facts.Types, s)
	for _, v := range e.loopVars(s.Init) {
		if !renews || e.facts.ShapeOf(v) != facts.Shared {
			continue
		}
		n := e.localName(v)
		fmt.Fprintf(&b, "let mut %s = %s;\n", n, n)
		fmt.Fprintf(&renew, "%s = Ptr::new(%s);\n", n, readPointer(n))
	}
	body := e.blockBody(s.Body)
	post := ""
	if s.Post != nil {
		post = e.stmt(s.Post)
	}
	if t := e.facts.Targets[s]; t != nil && t.BodyLabel != "" {
		body = t.BodyLabel + ": {\n" + body + "}\n"
	} else if bodyRedeclares(e.facts.Types.Scopes[s.Body], s) {
		// The body is a block of its own: a variable it declares, i :=
		// i, is not the one the post statement and the next iteration
		// use.
		body = "{\n" + body + "}\n"
	}
	fmt.Fprintf(&b, "%s%s {\n%s%s%s}\n", e.label(s), loop, body, renew.String(), post)
	if scoped {
		b.WriteString("}\n")
	}
	return b.String()
}

// bodyRedeclares reports a for statement whose body declares a name
// that hides a local variable around it: one its init declares or its
// post statement may use.
func bodyRedeclares(body *types.Scope, s *ast.ForStmt) bool {
	if body == nil || (s.Init == nil && s.Post == nil) {
		return false
	}
	for _, name := range body.Names() {
		if _, obj := body.Parent().LookupParent(name, token.NoPos); obj != nil {
			if v, ok := obj.(*types.Var); ok && v.Pkg() != nil && v.Parent() != v.Pkg().Scope() {
				return true
			}
		}
	}
	return false
}

// loopVars are the variables a for statement's init declares.
func (e *Emitter) loopVars(init ast.Stmt) []*types.Var {
	as, ok := init.(*ast.AssignStmt)
	if !ok || as.Tok != token.DEFINE {
		return nil
	}
	var vs []*types.Var
	for _, l := range as.Lhs {
		if v, ok := e.facts.Types.Defs[l.(*ast.Ident)].(*types.Var); ok {
			vs = append(vs, v)
		}
	}
	return vs
}

// ---- range (3.6).

func (e *Emitter) rangeStmt(s *ast.RangeStmt) string {
	shared := e.sharedByPasses(s)
	if len(shared) == 0 {
		return e.rangeOver(s, "")
	}
	var b strings.Builder
	b.WriteString("{\n")
	x := e.fresh("x")
	fmt.Fprintf(&b, "let %s = %s;\n", x, arrayValue(e.under(e.expr(s.X), e.typeOf(s.X)), e.typeOf(s.X)))
	for _, v := range shared {
		b.WriteString(e.declareUnset(v))
	}
	b.WriteString(e.rangeOver(s, x))
	b.WriteString("}\n")
	return b.String()
}

func (e *Emitter) sharedByPasses(s *ast.RangeStmt) []*types.Var {
	if s.Tok != token.DEFINE || facts.EachPassHasItsOwnVariables(e.facts.Types, s) {
		return nil
	}
	var shared []*types.Var
	for _, x := range []ast.Expr{s.Key, s.Value} {
		if x == nil || isBlank(x) {
			continue
		}
		if v, ok := e.facts.Types.Defs[x.(*ast.Ident)].(*types.Var); ok && e.facts.ShapeOf(v) == facts.Shared {
			shared = append(shared, v)
		}
	}
	return shared
}

func arrayValue(x string, t types.Type) string {
	if owner, ok := strings.CutPrefix(x, "*"); ok {
		if _, array := core(t).(*types.Array); array {
			return owner + ".clone()"
		}
	}
	return x
}

func (e *Emitter) rangeOver(s *ast.RangeStmt, x string) string {
	xt := e.typeOf(s.X)
	shared := e.sharedByPasses(s)
	var key, val ast.Expr = s.Key, s.Value
	k, v := e.fresh("k"), e.fresh("v")
	bind := func(x ast.Expr, tmp string, t types.Type) string {
		if x == nil || isBlank(x) {
			return ""
		}
		if s.Tok == token.DEFINE {
			vr, _ := e.facts.Types.Defs[x.(*ast.Ident)].(*types.Var)
			if vr == nil {
				return ""
			}
			if slices.Contains(shared, vr) {
				return fmt.Sprintf("%s.store(%s);\n", e.localName(vr), tmp)
			}
			return e.declareTyped(vr, tmp)
		}
		return e.store(x, e.convertValue(tmp, t, e.typeOf(x)))
	}
	if _, ok := core(xt).(*types.Signature); ok {
		return e.rangeFunc(s, e.under(e.expr(s.X), xt), core(xt).(*types.Signature))
	}
	body := e.blockBody(s.Body)
	if x == "" {
		x = e.guarded(s.X, e.under(e.expr(s.X), xt))
	}
	head := ""
	var kt, vt types.Type
	if ek, ev := rangeElems(core(xt)); ek != nil && s.Tok == token.DEFINE {
		k, key = e.loopVar(key, k, ek)
		v, val = e.loopVar(val, v, ev)
	}
	switch u := core(xt).(type) {
	case *types.Basic:
		if isString(u) {
			head = fmt.Sprintf("for (%s, %s) in %s.runes()", k, v, x)
			kt, vt = types.Typ[types.Int], types.Typ[types.Rune]
		} else {
			// range over an integer: the keys are of its type.
			head = fmt.Sprintf("for %s in 0..%s", k, x)
			return e.rangeLoop(s, head, bind(key, e.wrap(k, xt), xt), body)
		}
	case *types.Slice:
		head = fmt.Sprintf("for (%s, %s) in %s.range()", k, v, x)
		kt, vt = types.Typ[types.Int], u.Elem()
	case *types.Array:
		head = fmt.Sprintf("for (%s, %s) in %s.into_iter().enumerate()", k, v, arrayValue(x, xt))
		kt, vt = types.Typ[types.Int], u.Elem()
		return e.rangeLoop(s, head, bind(key, "("+k+" as isize)", kt)+bind(val, v, vt), body)
	case *types.Pointer:
		// The pointer is evaluated once, before the loop.
		arr := core(u.Elem()).(*types.Array)
		p := e.fresh("p")
		head = fmt.Sprintf("for %s in 0..%disize", k, arr.Len())
		kt = types.Typ[types.Int]
		vbind := ""
		if val != nil && !isBlank(val) {
			vbind = bind(val, readPointer(fmt.Sprintf("%s.elem(%s)", e.arrayPtr(p, u.Elem()), k)), arr.Elem())
		}
		return fmt.Sprintf("let %s = %s;\n%s", p, x, e.rangeLoop(s, head, bind(key, k, kt)+vbind, body))
	case *types.Map:
		head = fmt.Sprintf("for (%s, %s) in %s.range()", k, v, x)
		kt, vt = u.Key(), u.Elem()
	case *types.Chan:
		// The channel is evaluated once, before the loop.
		ch := e.fresh("ch")
		head = fmt.Sprintf("while let Some(%s) = %s.recv_until_closed()", k, ch)
		return fmt.Sprintf("let %s = %s;\n%s", ch, x, e.rangeLoop(s, head, bind(key, k, u.Elem()), body))
	case *types.Signature:
		return e.rangeFunc(s, x, u)
	default:
		return unsupported("range", s) + ";\n"
	}
	return e.rangeLoop(s, head, bind(key, k, kt)+bind(val, v, vt), body)
}

func (e *Emitter) loopVar(x ast.Expr, tmp string, t types.Type) (string, ast.Expr) {
	if x == nil || isBlank(x) {
		return "_", nil
	}
	v, ok := e.facts.Types.Defs[x.(*ast.Ident)].(*types.Var)
	if !ok || !e.isOnStack(v) || !types.Identical(v.Type(), t) {
		return tmp, x
	}
	return e.mut(v) + e.localName(v), nil
}

func rangeElems(t types.Type) (types.Type, types.Type) {
	switch u := t.(type) {
	case *types.Basic:
		switch {
		case u.Info()&types.IsString != 0:
			return types.Typ[types.Int], types.Typ[types.Rune]
		case u.Kind() == types.Uintptr:
			return nil, nil
		default:
			return t, t
		}
	case *types.Slice:
		return types.Typ[types.Int], u.Elem()
	case *types.Map:
		return u.Key(), u.Elem()
	}
	return nil, nil
}

func (e *Emitter) rangeLoop(s *ast.RangeStmt, head, binds, body string) string {
	return fmt.Sprintf("%s%s {\n%s%s}\n", e.label(s), head, binds, body)
}

// rangeFunc ranges over an iterator function: the body becomes the yield
// function, which returns false to stop (3.6). The loop's range_state is
// what Go checks an iterator by: whether it may call the body again, and
// may return. What the body does to the code around the loop, a return or
// a break or continue of an outer loop, it leaves in range_exit, which the
// loop acts on after the iterator returns: "return" (the values in the
// function's result variables), or the branch as Rust writes it. A loop in
// another one's body shares its range_exit, and hands on what it does not
// act on.
func (e *Emitter) rangeFunc(s *ast.RangeStmt, x string, sig *types.Signature) string {
	outer := e.fn
	_, nested := outer.Node.(*ast.RangeStmt)
	results := outer.Sig.Results()
	// The body is a function of its own (facts.Funcs), which captures
	// the variables it uses as a closure does.
	fn := e.facts.Funcs[s]
	// The captured variables, bound where the loop is.
	var captures []string
	for _, v := range fn.Captures {
		if c := e.captured(v); c != "" {
			captures = append(captures, c)
		}
	}
	e.fn = fn
	assigns, rest := rangeAssigns(s)
	body := e.blockBody(rest)
	// The closure copies range_exit and the result variables, Ptrs, as it
	// moves them in.
	caps := []string{fmt.Sprintf("let %s = gort::RangeState::new();", rangeState)}
	if fn.HasDefer {
		caps = append(caps, fmt.Sprintf("let %s = body_defers;", rangeDefers))
	}
	caps = append(caps, captures...)
	yieldType := sig.Params().At(0).Type()
	yield := core(yieldType).(*types.Signature)
	var ps []string
	var binds string
	for i := 0; i < yield.Params().Len(); i++ {
		p := e.fresh("y")
		ps = append(ps, p+": "+e.rustType(yield.Params().At(i).Type()))
		var target ast.Expr
		if i == 0 {
			target = s.Key
		} else {
			target = s.Value
		}
		if target == nil || isBlank(target) {
			continue
		}
		if s.Tok == token.DEFINE {
			if vr, ok := e.facts.Types.Defs[target.(*ast.Ident)].(*types.Var); ok {
				binds += e.declareTyped(vr, p)
			}
		} else {
			binds += e.store(target, p)
		}
	}
	var assigned string
	if assigns != nil {
		assigned = e.stmt(assigns)
	}
	e.fn = outer
	var b strings.Builder
	b.WriteString("{\n")
	if !nested {
		if e.usesRangeExit(s) {
			fmt.Fprintf(&b, "let %s = Ptr::new(\"\");\n", rangeExit)
		}
		if fn.HasReturn && outer.Results == nil && !outer.HasDefer {
			b.WriteString(e.declareUnnamedResults(outer))
		}
	}
	if fn.HasDefer {
		// The calls the body defers are the function's: they move to its
		// list when the range ends (3.12).
		b.WriteString("let body_defers = gort::RangeDefers::new();\n")
		if nested {
			fmt.Fprintf(&b, "let _flush = body_defers.flush_on_drop_to(&%s);\n", rangeDefers)
		} else {
			b.WriteString("let _flush = body_defers.flush_on_drop(defers);\n")
		}
	}
	enter := posMark(s.Pos()) + rangeState + ".enter();\n"
	switch {
	case s.Tok == token.ASSIGN:
		enter = binds + enter
	case assigns != nil:
		enter = binds + assigned + enter
	default:
		enter += binds
	}
	loop := fmt.Sprintf("%s::from(move |%s| -> bool {\n%s%s%s\n%s.next()\n%s})", e.runtimeType("Func"),
		strings.Join(ps, ", "), entryMark(s.Body), enter, body, rangeState, posMark(s.Pos()))
	call := fmt.Sprintf("%s::get(&%s)(%s);\n%s.end();", e.runtimeType("Func"), x, e.wrap(loop, yieldType), rangeState)
	b.WriteString(inOrder(caps, call) + "\n")
	if fn.HasReturn || slices.ContainsFunc(e.branchesIn(s), func(bs *ast.BranchStmt) bool { return e.leavesRange(bs, s) }) {
		exits := e.rangeExitMatch(s, results)
		if nested {
			// After the braces, where range_state is the outer loop's.
			b.WriteString("}\n" + exits)
			return b.String()
		}
		b.WriteString(exits)
	}
	b.WriteString("}\n")
	return b.String()
}

// rangeAssigns is the block that assigns the key and value of a range over
// a function to the places the range names, or nil, and the rest of the
// body.
func rangeAssigns(s *ast.RangeStmt) (assigns *ast.BlockStmt, body *ast.BlockStmt) {
	if len(s.Body.List) > 0 {
		if b, ok := s.Body.List[0].(*ast.BlockStmt); ok && b.Lbrace == s.For {
			return b, &ast.BlockStmt{Lbrace: s.Body.Lbrace, List: s.Body.List[1:], Rbrace: s.Body.Rbrace}
		}
	}
	return nil, s.Body
}

// The state a range over a function shares with its body.
const (
	rangeState  = "range_state"
	rangeExit   = "range_exit"
	rangeDefers = "range_defers"
)

// usesRangeExit reports whether the body of a range over a function, or
// of one inside it, leaves anything in range_exit.
func (e *Emitter) usesRangeExit(s *ast.RangeStmt) bool {
	return e.facts.Funcs[s].HasReturn || slices.ContainsFunc(e.branchesIn(s), func(bs *ast.BranchStmt) bool {
		return e.leavesRange(bs, e.rangeAround(bs))
	})
}

// leavesRange reports whether a branch in the body of a range over a
// function, or of one inside it, goes further than the loop's own yield
// function can: neither to a loop in the body, nor by a break or continue
// of the range written in its own body.
func (e *Emitter) leavesRange(bs *ast.BranchStmt, s *ast.RangeStmt) bool {
	target := e.facts.Branches[bs].Target
	return !within(target, s.Body) && (target != s || e.rangeAround(bs) != s)
}

// branchesIn are the breaks, continues and gotos in the body of a range
// over a function that belong to the function the range is in.
func (e *Emitter) branchesIn(s *ast.RangeStmt) []*ast.BranchStmt {
	var in []*ast.BranchStmt
	for bs := range e.facts.Branches {
		if bs.Tok != token.FALLTHROUGH && within(bs, s.Body) && !e.inLiteral(bs, s) {
			in = append(in, bs)
		}
	}
	return in
}

// inLiteral reports whether a function literal in the range's body holds
// the branch.
func (e *Emitter) inLiteral(bs *ast.BranchStmt, s *ast.RangeStmt) bool {
	for n := range e.facts.Funcs {
		if lit, ok := n.(*ast.FuncLit); ok && within(lit, s.Body) && within(bs, lit) {
			return true
		}
	}
	return false
}

// rangeAround is the innermost range over a function whose body holds the
// branch.
func (e *Emitter) rangeAround(bs *ast.BranchStmt) *ast.RangeStmt {
	var around *ast.RangeStmt
	for n := range e.facts.Funcs {
		if rs, ok := n.(*ast.RangeStmt); ok && within(bs, rs.Body) && (around == nil || within(rs, around)) {
			around = rs
		}
	}
	return around
}

// rangeExitMatch acts, after a range over a function, on what its body
// left in range_exit: the branches out of the body to a loop or label of
// the function around it, by facts.Branches, and in a function's own body a
// return; anything else is for the range around this one.
func (e *Emitter) rangeExitMatch(s *ast.RangeStmt, results *types.Tuple) string {
	var b strings.Builder
	fmt.Fprintf(&b, "match %s {\n\"\" => {}\n", readPointer(rangeExit))
	var arms []string
	seen := map[string]bool{}
	for bs, br := range e.facts.Branches {
		if bs.Tok == token.FALLTHROUGH || !within(bs, s.Body) || br.Target == s || within(br.Target, s.Body) {
			continue
		}
		jump := branchExit(bs, br)
		var arm string
		switch {
		case bs.Tok == token.GOTO && within(br.Target, e.fnBody()):
			arm = fmt.Sprintf("%q => { %s.store(\"\"); %s }\n", jump, rangeExit, strings.TrimSpace(e.gotoJump(br)))
		case within(br.Target, e.fnBody()):
			arm = fmt.Sprintf("%q => { %s.store(\"\"); %s; }\n", jump, rangeExit, jump)
		case br.Target == e.fn.Node && bs.Tok == token.CONTINUE:
			// A continue of the range over a function whose body this
			// is: its yield function returns true.
			arm = fmt.Sprintf("%q => { %s.store(\"\"); return %s.next(); }\n", jump, rangeExit, rangeState)
		case br.Target == e.fn.Node:
			arm = fmt.Sprintf("%q => { %s.store(\"\"); return %s.stop(); }\n", jump, rangeExit, rangeState)
		default:
			continue
		}
		if !seen[jump] {
			seen[jump] = true
			arms = append(arms, arm)
		}
	}
	sort.Strings(arms)
	b.WriteString(strings.Join(arms, ""))
	if _, nested := e.fn.Node.(*ast.RangeStmt); nested {
		fmt.Fprintf(&b, "_ => return %s.stop(),\n}\n", rangeState)
		return b.String()
	}
	if !e.facts.Funcs[s].HasReturn {
		// Nothing in the body returns.
		b.WriteString("x_ => unreachable!(\"go2rust: range over a function left {x_}\"),\n}\n")
		return b.String()
	}
	b.WriteString("\"return\" => ")
	switch {
	case e.fn.HasDefer, results.Len() == 0:
		b.WriteString("return,\n")
	default:
		fmt.Fprintf(&b, "return %s,\n", e.resultsValue(e.fn))
	}
	b.WriteString("x_ => unreachable!(\"go2rust: range over a function left {x_}\"),\n}\n")
	return b.String()
}

// branchExit is what a branch out of the body of a range over a function
// leaves in range_exit.
func branchExit(bs *ast.BranchStmt, br *facts.Branch) string {
	switch {
	case bs.Tok == token.GOTO:
		return "goto " + bs.Label.Name
	case br.Label != "":
		return br.Keyword + " " + br.Label
	}
	return br.Keyword
}

// fnBody is the body of the function being written, or of the range
// over a function whose body it is.
func (e *Emitter) fnBody() ast.Node {
	switch n := e.fn.Node.(type) {
	case *ast.FuncDecl:
		return n.Body
	case *ast.FuncLit:
		return n.Body
	case *ast.RangeStmt:
		return n.Body
	}
	return e.fn.Node
}

// within reports whether node n lies inside the source span of node in,
// as positions say: a branch target inside a body.
func within(n, in ast.Node) bool {
	return n != nil && in != nil && in.Pos() <= n.Pos() && n.End() <= in.End()
}

// ---- Struct literals before a block (3.4).

func (e *Emitter) condition(x ast.Expr) string {
	test := e.result(x, e.expr(x))
	if e.showsLiteral(ast.Unparen(x)) {
		return "(" + bare(test) + ")"
	}
	return unwrapParens(test)
}

func (e *Emitter) guarded(x ast.Expr, rust string) string {
	if e.showsLiteral(x) {
		return "(" + rust + ")"
	}
	return rust
}

func (e *Emitter) showsLiteral(x ast.Expr) bool {
	switch x := x.(type) {
	case *ast.CompositeLit:
		_, isStruct := core(e.typeOf(x)).(*types.Struct)
		return isStruct
	case *ast.BinaryExpr:
		return e.showsLiteral(x.X) || e.showsLiteral(x.Y)
	case *ast.UnaryExpr:
		return e.showsLiteral(x.X)
	case *ast.StarExpr:
		return e.showsLiteral(x.X)
	case *ast.SelectorExpr:
		return e.showsLiteral(x.X)
	case *ast.IndexExpr:
		return e.showsLiteral(x.X)
	case *ast.SliceExpr:
		return e.showsLiteral(x.X)
	case *ast.TypeAssertExpr:
		return e.showsLiteral(x.X)
	case *ast.CallExpr:
		if e.facts.Types.Types[x.Fun].IsType() {
			return e.showsLiteral(ast.Unparen(x.Args[0]))
		}
		return e.showsLiteral(x.Fun)
	case *ast.ParenExpr, *ast.Ident, *ast.BasicLit, *ast.FuncLit, *ast.IndexListExpr, *ast.ArrayType, *ast.StructType, *ast.FuncType, *ast.InterfaceType, *ast.MapType, *ast.ChanType:
		return false
	}
	panic(fmt.Sprintf("rules: no rule for %T before a block", x))
}

// ---- switch (3.7).

// onlyDefault reports a switch whose one clause always runs: its block is
// the switch's.
func onlyDefault(body *ast.BlockStmt) bool {
	return len(body.List) == 1 && body.List[0].(*ast.CaseClause).List == nil
}

func (e *Emitter) switchStmt(s *ast.SwitchStmt) string {
	if arms, ok := e.matchArms(s); ok {
		return e.matchStmt(s, arms)
	}
	var b strings.Builder
	label := e.label(s)
	closing := ""
	if label != "" || len(e.loopVars(s.Init)) > 0 || onlyDefault(s.Body) {
		b.WriteString(label + "{\n")
		closing = "}\n"
	}
	if s.Init != nil {
		b.WriteString(e.stmt(s.Init))
	}
	tag := "true"
	var tagType types.Type = types.Typ[types.Bool]
	if s.Tag != nil {
		tag = e.fresh("tag")
		tagType = e.typeOf(s.Tag)
		fmt.Fprintf(&b, "let %s = %s;\n", tag, bare(e.expr(s.Tag)))
	}
	// A case's test: any of its expressions equal to the tag, in order.
	test := func(cc *ast.CaseClause) string {
		var conds []string
		for _, x := range cc.List {
			if s.Tag == nil {
				if xt := e.typeOf(x); isInterface(xt) {
					// The tag is true: an interface case compares with it.
					conds = append(conds, fmt.Sprintf("%s == %s", e.convertValue("true", types.Typ[types.Bool], xt), e.guarded(x, e.expr(x))))
					continue
				}
				if len(cc.List) == 1 {
					conds = append(conds, e.condition(x))
					continue
				}
				conds = append(conds, e.guarded(x, leftOperand(&ast.BinaryExpr{X: x, Op: token.LOR}, e.under(e.expr(x), e.typeOf(x)))))
			} else {
				if isNilExpr(e, x) {
					// case nil: the comparison with nil, the only one of
					// a slice, map or func (4.7).
					conds = append(conds, e.under(tag, tagType)+" == nil()")
					continue
				}
				ct := commonType(tagType, e.typeOf(x))
				conds = append(conds, fmt.Sprintf("%s == %s", e.convertValue(tag, tagType, ct), e.guarded(x, asOperand(besideOperator(e.convert(x, ct), ct)))))
			}
		}
		return strings.Join(conds, " || ")
	}
	var def *ast.CaseClause
	falls := false
	for _, c := range s.Body.List {
		cc := c.(*ast.CaseClause)
		if cc.List == nil {
			def = cc
		}
		if FallsThrough(cc.Body) {
			falls = true
		}
	}
	if !falls {
		// The cases in order, the default last: if … else if … else.
		sep := ""
		for _, c := range s.Body.List {
			cc := c.(*ast.CaseClause)
			if cc == def {
				continue
			}
			fmt.Fprintf(&b, "%sif %s {\n%s}", sep, test(cc), e.clauseBody(cc.Pos(), cc.Body))
			sep = " else "
		}
		if def != nil {
			if sep == "" {
				b.WriteString(e.clauseBody(def.Pos(), def.Body))
			} else {
				fmt.Fprintf(&b, " else {\n%s}", e.clauseBody(def.Pos(), def.Body))
			}
		}
		b.WriteString("\n" + commentMark(s.Body.Rbrace) + closing)
		return b.String()
	}
	// With fallthrough: choose the clause first (the default when no case
	// matches), then run the bodies in source order, each when it is the
	// chosen one; a body that ends in fallthrough chooses the next.
	clause := e.fresh("case")
	fmt.Fprintf(&b, "let mut %s = ", clause)
	sep := ""
	for i, c := range s.Body.List {
		cc := c.(*ast.CaseClause)
		if cc == def {
			continue
		}
		fmt.Fprintf(&b, "%sif %s { %d }", sep, test(cc), i+1)
		sep = " else "
	}
	other := 0
	for i, c := range s.Body.List {
		if c.(*ast.CaseClause) == def {
			other = i + 1
		}
	}
	if sep == "" {
		fmt.Fprintf(&b, "%d;\n", other)
	} else {
		fmt.Fprintf(&b, " else { %d };\n", other)
	}
	for i, c := range s.Body.List {
		body := c.(*ast.CaseClause).Body
		next := ""
		if FallsThrough(body) {
			next = fmt.Sprintf("%s = %d; // fallthrough\n", clause, i+2)
		}
		fmt.Fprintf(&b, "if %s == %d {\n%s%s}\n", clause, i+1, e.clauseBody(c.Pos(), body), next)
	}
	b.WriteString(commentMark(s.Body.Rbrace) + closing)
	return b.String()
}

// matchArms is the patterns of a switch that Rust's match can write: its
// tag is an integer that Rust has as its own, every case is a constant with a
// pattern, and no case falls through. A type whose every value has a case
// has none left for the _ that ends a match.
func (e *Emitter) matchArms(s *ast.SwitchStmt) (map[*ast.CaseClause]string, bool) {
	if s.Tag == nil {
		return nil, false
	}
	t, ok := types.Unalias(e.typeOf(s.Tag)).(*types.Basic)
	if !ok || t.Info()&types.IsInteger == 0 || isNewtype(t) {
		return nil, false
	}
	arms, cases := map[*ast.CaseClause]string{}, 0
	for _, c := range s.Body.List {
		cc := c.(*ast.CaseClause)
		if FallsThrough(cc.Body) {
			return nil, false
		}
		var patterns []string
		for _, x := range cc.List {
			p, ok := e.pattern(x, t)
			if !ok {
				return nil, false
			}
			patterns = append(patterns, p)
		}
		if cc.List != nil {
			arms[cc] = strings.Join(patterns, " | ")
		}
		cases += len(cc.List)
	}
	return arms, cases > 0 && cases < 1<<8
}

// pattern is a constant case as a pattern. A cast is not one, so only a
// byte's character has a pattern.
func (e *Emitter) pattern(x ast.Expr, t *types.Basic) (string, bool) {
	v := e.facts.Types.Types[x].Value
	if v == nil {
		return "", false
	}
	if name, ok := e.constName(unparen(x), t); ok {
		return name, true
	}
	if c, ok := e.constChar(x, v, t); ok {
		return bare(c), t.Kind() == types.Uint8
	}
	return strings.TrimSuffix(bare(e.constValue(v, t)), basicType(t)), true
}

func (e *Emitter) matchStmt(s *ast.SwitchStmt, arms map[*ast.CaseClause]string) string {
	var b strings.Builder
	label := e.label(s)
	scoped := label != "" || len(e.loopVars(s.Init)) > 0
	if scoped {
		b.WriteString(label + "{\n")
	}
	if s.Init != nil {
		b.WriteString(e.stmt(s.Init))
	}
	fmt.Fprintf(&b, "match %s {\n", e.guarded(s.Tag, bare(e.expr(s.Tag))))
	arm := func(cc *ast.CaseClause, pattern string) {
		b.WriteString(commentMark(cc.Pos()))
		if len(cc.Body) == 1 {
			if r, ok := cc.Body[0].(*ast.ReturnStmt); ok && !e.inRangeBody() {
				if pre, value := e.returned(r); pre == "" {
					switch {
					case value == "":
						value = "return"
					case !e.endsFunction(r):
						value = "return " + value
					default:
						value = blockFirst(value)
					}
					fmt.Fprintf(&b, "%s%s%s => %s,\n%s", commentMark(r.Pos()), posMark(r.Pos()), pattern, value, trailingMark(r.Pos(), r.End()))
					return
				}
			}
		}
		fmt.Fprintf(&b, "%s => {\n%s}\n", pattern, e.stmtList(cc.Body))
	}
	var def *ast.CaseClause
	for _, c := range s.Body.List {
		cc := c.(*ast.CaseClause)
		if cc.List == nil {
			def = cc
			continue
		}
		arm(cc, arms[cc])
	}
	if def != nil {
		arm(def, "_")
	} else {
		b.WriteString("_ => {}\n")
	}
	b.WriteString(commentMark(s.Body.Rbrace) + "}\n")
	if scoped {
		b.WriteString("}\n")
	}
	return b.String()
}

// commonType is the type a switch compares its tag and a case in: the
// interface when one of them is, else the one the other is assignable
// to, as for == (a chan T tag and a <-chan T case compare as <-chan T).
func commonType(a, b types.Type) types.Type {
	if isInterface(a) {
		return a
	}
	if isInterface(b) {
		return b
	}
	if !types.Identical(a, b) && types.AssignableTo(a, b) {
		return b
	}
	return a
}

// ---- Type switch (3.8).

func (e *Emitter) typeSwitch(s *ast.TypeSwitchStmt) string {
	var b strings.Builder
	label := e.label(s)
	scoped := label != "" || len(e.loopVars(s.Init)) > 0
	if scoped {
		b.WriteString(label + "{\n")
	}
	if s.Init != nil {
		b.WriteString(e.stmt(s.Init))
	}
	var x ast.Expr
	var bound *ast.Ident
	switch a := s.Assign.(type) {
	case *ast.AssignStmt:
		bound = a.Lhs[0].(*ast.Ident)
		x = a.Rhs[0].(*ast.TypeAssertExpr).X
	case *ast.ExprStmt:
		x = a.X.(*ast.TypeAssertExpr).X
	}
	val := e.expr(x)
	if !isSimple(val) {
		tmp := e.fresh("x")
		fmt.Fprintf(&b, "let %s = %s;\n", tmp, val)
		val = tmp
	}
	first := true
	var def *ast.CaseClause
	for _, c := range s.Body.List {
		cc := c.(*ast.CaseClause)
		if cc.List == nil {
			def = cc
			continue
		}
		cond, binding := e.caseTypes(cc, val), e.caseBinding(cc, bound, val, e.typeOf(x))
		if v := e.caseVar(cc, bound); v != nil {
			cond, binding = fmt.Sprintf("let (%s, true) = %s.assert_ok::<%s>()", e.mut(v)+e.localName(v), val, e.rustType(v.Type())), ""
		}
		if !first {
			b.WriteString(" else ")
		}
		first = false
		fmt.Fprintf(&b, "if %s {\n%s%s%s}", cond, commentMark(cc.Pos()), binding, e.stmtList(cc.Body))
	}
	if def != nil {
		if !first {
			b.WriteString(" else {\n")
		} else {
			b.WriteString("{\n")
		}
		b.WriteString(commentMark(def.Pos()) + e.caseBinding(def, bound, val, e.typeOf(x)) + e.stmtList(def.Body) + "}")
	}
	b.WriteString("\n" + commentMark(s.Body.Rbrace))
	if scoped {
		b.WriteString("}\n")
	}
	return b.String()
}

func (e *Emitter) caseTypes(cc *ast.CaseClause, val string) string {
	var conds []string
	for _, t := range cc.List {
		if isNilExpr(e, t) {
			conds = append(conds, val+" == nil()")
		} else {
			conds = append(conds, fmt.Sprintf("%s.is::<%s>()", val, e.rustType(e.typeOf(t))))
		}
	}
	return strings.Join(conds, " || ")
}

func (e *Emitter) caseVar(cc *ast.CaseClause, bound *ast.Ident) *types.Var {
	if bound == nil || len(cc.List) != 1 || isNilExpr(e, cc.List[0]) {
		return nil
	}
	v, ok := e.facts.Types.Implicits[cc].(*types.Var)
	if !ok || !e.isOnStack(v) {
		return nil
	}
	return v
}

// caseBinding declares a type switch's variable in one clause: the value
// as the clause's single type, or the interface value itself, of the
// switched value's type xt.
func (e *Emitter) caseBinding(cc *ast.CaseClause, bound *ast.Ident, val string, xt types.Type) string {
	if bound == nil {
		return ""
	}
	obj, ok := e.facts.Types.Implicits[cc].(*types.Var)
	if !ok {
		return ""
	}
	if len(cc.List) == 1 && !isNilExpr(e, cc.List[0]) && !isInterface(obj.Type()) {
		return e.declareTyped(obj, fmt.Sprintf("%s.assert::<%s>()", val, e.rustType(obj.Type())))
	}
	return e.declareTyped(obj, e.ifaceAs(val, xt, obj.Type()))
}

// ---- defer (3.12) and go (3.13).

// deferStmt evaluates the function and its arguments now, and pushes
// the call to run when the function returns or panics.
func (e *Emitter) deferStmt(s *ast.DeferStmt) string {
	pre, call, fv := e.deferredCall(s.Call)
	list := "defers"
	if _, ok := e.fn.Node.(*ast.RangeStmt); ok {
		// In the body of a range over a function: the function's
		// deferred calls, which wait in the range's list (rangeFunc).
		list = rangeDefers
	}
	push := ".push_any("
	switch callee := e.deferredCallee(s.Call.Fun); {
	case callee == "None" && !e.callsMethod(s.Call):
		// A func value names the function its calls reach first.
		call = "gort::panic::deferred_func(&" + fv + ");\n" + call
	case callee == "None":
		sel, _ := selectorOf(unparen(s.Call.Fun))
		call = fmt.Sprintf("gort::panic::deferred_method(%s.ty(), %q);\n", fv, sel.Sel.Name) + call
	case callee != "":
		push = ".push(" + callee + ", "
	}
	if _, ok := e.calledBody(s.Call); !ok {
		wrapper := noFunctionMark
		if id, ok := unparen(s.Call.Fun).(*ast.Ident); ok && e.facts.Types.ObjectOf(id) == types.Universe.Lookup("panic") {
			wrapper = posMark(s.Call.Pos())
		}
		call = wrapper + unplaced(call) + posMark(s.Pos())
	}
	return inOrder(pre, list+push+"move || {\n"+call+"});\n")
}

func (e *Emitter) callsMethod(x *ast.CallExpr) bool {
	sel, ok := selectorOf(unparen(x.Fun))
	if !ok {
		return false
	}
	s := e.facts.Types.Selections[sel]
	return s != nil && s.Kind() == types.MethodVal
}

func (e *Emitter) calledBody(x *ast.CallExpr) (*ast.FuncLit, bool) {
	lit, ok := unparen(x.Fun).(*ast.FuncLit)
	return lit, ok && len(x.Args) == 0 && e.typeOf(lit).(*types.Signature).Results().Len() == 0
}

// deferredCallee names the function a deferred call calls, as its
// entry does (frameID), or None when only the call's run time knows it:
// a func value, or a method of an interface; "" for a builtin, which
// is no function.
func (e *Emitter) deferredCallee(fun ast.Expr) string {
	switch f := unparen(fun).(type) {
	case *ast.FuncLit:
		return e.frameID(f)
	case *ast.IndexExpr:
		return e.deferredCallee(f.X)
	case *ast.IndexListExpr:
		return e.deferredCallee(f.X)
	case *ast.Ident:
		switch obj := e.facts.Types.ObjectOf(f).(type) {
		case *types.Func:
			return rustStrLit(frameName(obj))
		case *types.Builtin:
			return ""
		}
	case *ast.SelectorExpr:
		if s := e.facts.Types.Selections[f]; s != nil {
			fn, ok := s.Obj().(*types.Func)
			if ok && s.Kind() != types.FieldVal && !isInterface(fn.Type().(*types.Signature).Recv().Type()) {
				return rustStrLit(frameName(fn))
			}
			return "None"
		}
		if fn, ok := e.facts.Types.ObjectOf(f.Sel).(*types.Func); ok {
			return rustStrLit(frameName(fn))
		}
	}
	return "None"
}

func (e *Emitter) goStmt(s *ast.GoStmt) string {
	pre, call, _ := e.deferredCall(s.Call)
	return inOrder(pre, "go_spawn(move || {\n"+call+"});\n")
}

// deferredCall splits a call into the evaluation of its function and
// arguments, which happens now, and the call itself, which happens later,
// as statements; with the variable holding the func value it calls or the
// receiver of the method it calls, when it calls one.
func (e *Emitter) deferredCall(x *ast.CallExpr) ([]string, string, string) {
	pre, call, fv := e.deferredCallExpr(x)
	if call == "" || strings.HasSuffix(call, "\n") {
		return pre, call, fv
	}
	return pre, call + ";\n", fv
}

// deferredCallExpr is deferredCall with the call as an expression, or as
// statements ending in a newline: a literal's body.
func (e *Emitter) deferredCallExpr(x *ast.CallExpr) ([]string, string, string) {
	var pre []string
	var args []*ast.Ident
	// Each argument into a temporary now; f(g()) takes each of g's
	// results.
	newArgs := make([]ast.Expr, len(x.Args))
	for i, a := range x.Args {
		if tup, ok := e.typeOf(a).(*types.Tuple); ok && tup.Len() > 1 {
			var ts []string
			for j := 0; j < tup.Len(); j++ {
				t := e.fresh("arg")
				ts = append(ts, t)
				args = append(args, ast.NewIdent(t))
			}
			pre = append(pre, fmt.Sprintf("let (%s) = %s;", strings.Join(ts, ", "), e.expr(a)))
			newArgs[i] = a
			continue
		}
		t := e.fresh("arg")
		pre = append(pre, fmt.Sprintf("let %s = %s;", t, bare(e.expr(a))))
		id := ast.NewIdent(t)
		args = append(args, id)
		newArgs[i] = a
	}
	// The call, with the temporaries for arguments.
	fun := unparen(x.Fun)
	if tv := e.facts.Types.Types[fun]; tv.IsType() {
		return pre, e.expr(x), ""
	}
	if lit, ok := e.calledBody(x); ok {
		// func() { … }(): the literal's body is the call, with its
		// captured variables bound now, as the literal would bind them.
		caps, _, _, body := e.funcLitParts(lit)
		return append(pre, caps...), body, ""
	}
	if lit, ok := fun.(*ast.FuncLit); ok && len(x.Args) == 0 {
		f := e.fresh("f")
		pre = append(pre, fmt.Sprintf("let %s = %s;", f, e.funcLit(lit)))
		return pre, f + ".get()()", f
	}
	var argVals []string
	for i := range args {
		argVals = append(argVals, args[i].Name)
	}
	sig, _ := core(e.typeOf(fun)).(*types.Signature)
	if id, ok := fun.(*ast.Ident); ok {
		if b, ok := e.facts.Types.ObjectOf(id).(*types.Builtin); ok {
			// A builtin: evaluate its operands now too.
			return pre, e.deferredBuiltin(x, b.Name(), argVals), ""
		}
	}
	if sel, ok := selectorOf(fun); ok {
		if s := e.facts.Types.Selections[sel]; s != nil && s.Kind() == types.MethodVal {
			// The receiver is evaluated now, as a method value.
			bind, r, call := e.boundMethod(sel, s)
			if isInterface(s.Obj().(*types.Func).Signature().Recv().Type()) {
				bind = append(bind, "if "+r+".is_nil() { gort::panic::nil_deref() }")
			}
			return append(pre, bind...), call(e.convertedArgs(x, sig, argVals)), r
		}
	}
	if e.isNamedFunc(fun) {
		return pre, fmt.Sprintf("%s(%s)", e.funcName(fun), strings.Join(e.convertedArgs(x, sig, argVals), ", ")), ""
	}
	f := e.fresh("f")
	pre = append(pre, fmt.Sprintf("let %s = %s;", f, e.under(e.expr(fun), e.typeOf(fun))))
	return pre, fmt.Sprintf("%s.get()(%s)", f, strings.Join(e.convertedArgs(x, sig, argVals), ", ")), f
}

// argTypes are the types of a call's arguments: f(g())'s are g's results.
func (e *Emitter) argTypes(x *ast.CallExpr) []types.Type {
	var ts []types.Type
	for _, a := range x.Args {
		if tup, ok := e.typeOf(a).(*types.Tuple); ok {
			for v := range tup.Variables() {
				ts = append(ts, v.Type())
			}
			continue
		}
		ts = append(ts, e.typeOf(a))
	}
	return ts
}

// convertedArgs converts already-evaluated arguments to the parameters'
// types, packing a variadic tail.
func (e *Emitter) convertedArgs(x *ast.CallExpr, sig *types.Signature, vals []string) []string {
	if sig == nil {
		return vals
	}
	srcs := e.argTypes(x)
	out := make([]string, len(vals))
	for i, v := range vals {
		var pt types.Type
		if sig.Variadic() && i >= sig.Params().Len()-1 {
			pt = sig.Params().At(sig.Params().Len() - 1).Type()
			if !x.Ellipsis.IsValid() {
				pt = core(pt).(*types.Slice).Elem()
			}
		} else {
			pt = sig.Params().At(i).Type()
		}
		if b, ok := srcs[i].(*types.Basic); ok && b.Kind() == types.UntypedNil {
			// nil: the parameter type's zero.
			out[i] = e.zeroValue(pt)
			continue
		}
		out[i] = e.convertValue(v, srcs[i], pt)
	}
	return e.packVariadic(sig, out, x, asWritten)
}

// deferredBuiltin is a deferred or spawned builtin call.
func (e *Emitter) deferredBuiltin(x *ast.CallExpr, name string, vals []string) string {
	switch name {
	case "panic":
		if isNilExpr(e, x.Args[0]) {
			return "panic(Iface::zero())"
		}
		return panicWith(vals[0], e.typeOf(x.Args[0]))
	case "close":
		return e.under(vals[0], e.typeOf(x.Args[0])) + ".close()"
	case "clear":
		return e.under(vals[0], e.typeOf(x.Args[0])) + ".clear()"
	case "delete":
		mt := core(e.typeOf(x.Args[0])).(*types.Map)
		return fmt.Sprintf("%s.delete(&%s)", e.under(vals[0], e.typeOf(x.Args[0])), e.convertValue(vals[1], e.typeOf(x.Args[1]), mt.Key()))
	case "copy":
		src := e.under(vals[1], e.typeOf(x.Args[1]))
		if isString(e.typeOf(x.Args[1])) {
			return fmt.Sprintf("copy_string(&%s, &%s)", e.under(vals[0], e.typeOf(x.Args[0])), src)
		}
		return fmt.Sprintf("gort::slice::copy(&%s, &%s)", e.under(vals[0], e.typeOf(x.Args[0])), src)
	case "recover":
		if e.fn == nil {
			return "gort::panic::recover(None)"
		}
		return "gort::panic::deferred_recover(recover_frame)"
	case "print", "println":
		var ps []string
		for i, t := range e.argTypes(x) {
			ps = append(ps, printable(e.printed(vals[i], t)))
		}
		return fmt.Sprintf("go_print(&[%s], %v)", strings.Join(ps, ", "), name == "println")
	}
	return unsupported("deferred builtin "+name, x)
}

// ---- select (3.9).

// selectChan evaluates a select case's channel, in source order with the
// other cases' channels and values: into a variable, or a plain one
// borrowed where it is, which nothing evaluated meanwhile assigns.
func (e *Emitter) selectChan(b *strings.Builder, x ast.Expr) string {
	if v, ok := e.borrowed(x); ok {
		return e.under(v, e.typeOf(x))
	}
	ch := e.fresh("ch")
	fmt.Fprintf(b, "let %s = %s;\n", ch, e.under(e.expr(x), e.typeOf(x)))
	return ch
}

func (e *Emitter) selectStmt(s *ast.SelectStmt) string {
	var b strings.Builder
	label := e.label(s)
	if label != "" {
		b.WriteString(label + "{\n")
	}
	var cases []string
	var arms []string
	hasDefault := false
	defaultArm := ""
	idx := 0
	for _, c := range s.Body.List {
		cc := c.(*ast.CommClause)
		if cc.Comm == nil {
			// The default arm matches what no case does: it goes last,
			// wherever Go writes it.
			hasDefault = true
			defaultArm = fmt.Sprintf("_ => {\n%s}\n", e.clauseBody(cc.Pos(), cc.Body))
			continue
		}
		switch comm := cc.Comm.(type) {
		case *ast.SendStmt:
			ch, v := e.selectChan(&b, comm.Chan), e.fresh("v")
			ct := core(e.typeOf(comm.Chan)).(*types.Chan)
			fmt.Fprintf(&b, "let %s = %s;\n", v, bare(e.convert(comm.Value, ct.Elem())))
			cases = append(cases, fmt.Sprintf("%s.send_case(%s)", ch, v))
			arms = append(arms, fmt.Sprintf("(%d, _) => {\n%s}\n", idx, e.clauseBody(cc.Pos(), cc.Body)))
		default:
			recv, lhs, tok := recvOf(comm)
			ch := e.selectChan(&b, recv.X)
			cases = append(cases, ch+".recv_case()")
			var bind strings.Builder
			got := e.fresh("got")
			elem := core(e.typeOf(recv.X)).(*types.Chan).Elem()
			for i, l := range lhs {
				if isBlank(l) {
					continue
				}
				part := fmt.Sprintf("%s.0.downcast::<%s>()", got, e.rustType(elem))
				var pt types.Type = elem
				if i == 1 {
					part, pt = got+".1", types.Typ[types.Bool]
				}
				if tok == token.DEFINE {
					if v, ok := e.facts.Types.Defs[l.(*ast.Ident)].(*types.Var); ok {
						bind.WriteString(e.declareTyped(v, part))
					}
				} else {
					// Into a variable of another type: v of an interface
					// type, ok of a named bool type.
					bind.WriteString(e.store(l, e.convertValue(part, pt, e.typeOf(l))))
				}
			}
			arms = append(arms, fmt.Sprintf("(%d, %s) => {\n%s%s%s}\n", idx, got, commentMark(cc.Pos()), bind.String(), e.stmtList(cc.Body)))
		}
		idx++
	}
	if !hasDefault {
		defaultArm = "_ => unreachable!(),\n"
	}
	arms = append(arms, defaultArm)
	fmt.Fprintf(&b, "match select(vec![%s], %v) {\n%s}\n%s", strings.Join(cases, ", "), hasDefault, strings.Join(arms, ""), commentMark(s.Body.Rbrace))
	if label != "" {
		b.WriteString("}\n")
	}
	return b.String()
}

// recvOf takes a select case's receive apart: the receive, the variables
// it assigns, and := or =.
func recvOf(s ast.Stmt) (*ast.UnaryExpr, []ast.Expr, token.Token) {
	switch s := s.(type) {
	case *ast.ExprStmt:
		return unparen(s.X).(*ast.UnaryExpr), nil, token.ILLEGAL
	case *ast.AssignStmt:
		return unparen(s.Rhs[0]).(*ast.UnaryExpr), s.Lhs, s.Tok
	}
	return nil, nil, token.ILLEGAL
}

// ---- goto (3.10).

// gotoList writes a statement list that holds the labels gotos jump
// to: split at those labels into parts that a loop runs one after
// another, a goto choosing the next part by its label's name. The
// variables the list declares are declared first, so every part sees
// them, as Go's scoping lets it, and a part that runs a declaration
// again makes the variable anew.
func (e *Emitter) gotoList(list []ast.Stmt, label string) string {
	var b strings.Builder
	// The parts: the statements before the first label, then one per
	// label.
	names := []string{""}
	parts := [][]ast.Stmt{{}}
	for _, s := range list {
		if t := e.facts.Targets[s]; t != nil && t.Label == label {
			names = append(names, s.(*ast.LabeledStmt).Label.Name)
			parts = append(parts, nil)
		}
		parts[len(parts)-1] = append(parts[len(parts)-1], s)
	}
	// Declarations first; in the parts they become assignments, and the
	// types the list declares are declared here only, where every part,
	// and the variables above, see them.
	for _, s := range list {
		if d := localTypeDecl(s); d != nil {
			b.WriteString(e.declStmt(d))
		}
	}
	for _, s := range list {
		for _, v := range e.declaredVars(s) {
			name, typ, zero := e.localName(v), e.rustType(v.Type()), e.unset(v.Type())
			if e.facts.ShapeOf(v) == facts.Shared {
				typ, zero = "Ptr<"+typ+">", "Zero::zero()"
			} else if e.isBoxed(v) {
				typ, zero = "Box<"+typ+">", "Zero::zero()"
			}
			fmt.Fprintf(&b, "let mut %s: %s = %s;\n", name, typ, zero)
		}
	}
	state := e.gotoState(label)
	fmt.Fprintf(&b, "let mut %s = \"\";\n%s: loop {\nmatch %s {\n", state, label, state)
	for i, part := range parts {
		fmt.Fprintf(&b, "%q => {\n", names[i])
		for _, s := range part {
			b.WriteString(e.gotoStmt(s))
		}
		if i+1 < len(parts) {
			fmt.Fprintf(&b, "%s = %q;\n}\n", state, names[i+1])
		} else {
			fmt.Fprintf(&b, "break %s;\n}\n", label)
		}
	}
	b.WriteString("_ => unreachable!(),\n}\n}\n")
	return b.String() + e.localTypeTables(list)
}

// localTypeDecl is a statement of a goto list that declares types, or
// nil.
func localTypeDecl(s ast.Stmt) *ast.DeclStmt {
	if l, ok := s.(*ast.LabeledStmt); ok {
		s = l.Stmt
	}
	if d, ok := s.(*ast.DeclStmt); ok {
		if g, ok := d.Decl.(*ast.GenDecl); ok && g.Tok == token.TYPE {
			return d
		}
	}
	return nil
}

// declaredVars are the variables a statement of a goto list declares.
func (e *Emitter) declaredVars(s ast.Stmt) []*types.Var {
	if l, ok := s.(*ast.LabeledStmt); ok {
		s = l.Stmt
	}
	var names []*ast.Ident
	switch s := s.(type) {
	case *ast.AssignStmt:
		if s.Tok == token.DEFINE {
			for _, l := range s.Lhs {
				names = append(names, l.(*ast.Ident))
			}
		}
	case *ast.DeclStmt:
		if g, ok := s.Decl.(*ast.GenDecl); ok && g.Tok == token.VAR {
			for _, sp := range g.Specs {
				names = append(names, sp.(*ast.ValueSpec).Names...)
			}
		}
	}
	return e.newVars(names)
}

// newVars are the variables that names, on the left of a declaration,
// declare: not a blank one, nor one a := assigns.
func (e *Emitter) newVars(names []*ast.Ident) []*types.Var {
	var vs []*types.Var
	for _, n := range names {
		if v, ok := e.facts.Types.Defs[n].(*types.Var); ok && n.Name != "_" {
			vs = append(vs, v)
		}
	}
	return vs
}

// gotoStmt writes one statement of a goto list: a declaration as an
// assignment to the variable declared first.
func (e *Emitter) gotoStmt(s ast.Stmt) string {
	if localTypeDecl(s) != nil {
		return ""
	}
	if l, ok := s.(*ast.LabeledStmt); ok {
		s = l.Stmt
	}
	switch d := s.(type) {
	case *ast.AssignStmt:
		if d.Tok == token.DEFINE {
			return e.marked(s, e.gotoDecl(d.Lhs, d.TokPos, d.Rhs))
		}
	case *ast.DeclStmt:
		if g, ok := d.Decl.(*ast.GenDecl); ok && g.Tok == token.VAR {
			var b strings.Builder
			for _, sp := range g.Specs {
				vs := sp.(*ast.ValueSpec)
				names := make([]ast.Expr, len(vs.Names))
				for i, n := range vs.Names {
					names[i] = n
				}
				b.WriteString(e.gotoDecl(names, vs.Names[0].End(), vs.Values))
			}
			return e.marked(s, b.String())
		}
	}
	return e.stmt(s)
}

// gotoDecl writes a declaration in a goto list. A shared variable is a
// new one each time, since pointers and closures may keep the last; a
// plain one is only its value.
func (e *Emitter) gotoDecl(names []ast.Expr, at token.Pos, values []ast.Expr) string {
	var b strings.Builder
	idents := make([]*ast.Ident, len(names))
	for i, n := range names {
		idents[i] = n.(*ast.Ident)
	}
	for _, v := range e.newVars(idents) {
		if e.facts.ShapeOf(v) == facts.Shared {
			fmt.Fprintf(&b, "%s = Ptr::new_zero();\n", e.localName(v))
		} else if len(values) == 0 {
			b.WriteString(e.writeVar(v, e.unset(v.Type())) + ";\n")
		}
	}
	if len(values) > 0 {
		b.WriteString(e.assign(&ast.AssignStmt{Lhs: names, TokPos: at, Tok: token.ASSIGN, Rhs: values}))
	}
	return b.String()
}

// inGotoList reports whether v is declared by a list that holds a
// goto's label, and so before the statements around its declaration.
func (e *Emitter) inGotoList(v *types.Var) bool {
	for s, t := range e.facts.Targets {
		if l, ok := s.(*ast.LabeledStmt); ok && t.Label != "" && v.Parent().Contains(l.Pos()) && v.Parent().Innermost(l.Pos()) == v.Parent() {
			return true
		}
	}
	return false
}

func (e *Emitter) gotoState(label string) string {
	return strings.TrimPrefix(label, "'") + "_"
}

// gotoJump is goto L: the loop that runs L's list continues at L.
func (e *Emitter) gotoJump(br *facts.Branch) string {
	name := br.Target.(*ast.LabeledStmt).Label.Name
	return fmt.Sprintf("%s = %q;\ncontinue %s;\n", e.gotoState(br.Label), name, br.Label)
}

// unwrapParens drops the parentheses around a whole condition, which
// Rust's if and while do not want: (a < b) is a < b. A condition that is
// a block or a struct literal keeps them, which Rust needs there.
func unwrapParens(c string) string {
	if !parenthesized(unplaced(c)) {
		return c
	}
	first, last := strings.IndexByte(c, '('), strings.LastIndexByte(c, ')')
	return c[:first] + c[first+1:last] + c[last+1:]
}

func parenthesized(c string) bool {
	if !wrapped(c) {
		return false
	}
	inner := c[1 : len(c)-1]
	return !strings.HasPrefix(strings.TrimSpace(inner), "{") && !strings.Contains(inner, " { ")
}

func FallsThrough(body []ast.Stmt) bool {
	if len(body) == 0 {
		return false
	}
	last := body[len(body)-1]
	for {
		l, ok := last.(*ast.LabeledStmt)
		if !ok {
			break
		}
		last = l.Stmt
	}
	br, ok := last.(*ast.BranchStmt)
	return ok && br.Tok == token.FALLTHROUGH
}
