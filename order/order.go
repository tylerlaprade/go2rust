// Package order makes gc's order of evaluation explicit in the Go source
// before it is translated (translation_rules.md 1.4).
//
// The specification orders a statement's calls, method calls and
// receives left to right, and leaves open when its other operands are
// read. gc evaluates the calls, and a few other operations (see when),
// into temporaries in that order, and reads the rest of the operands
// after them, when the statement runs: in fmt.Println(x, f()) it calls f,
// then reads x. Rust evaluates operands left to right, reading x first.
//
// Where an operand that Rust's order reads before a call could see what
// the call changes, or could panic before it, this pass moves the
// statement's early operations into variables declared just before it,
// in gc's order:
//
//	fmt.Println(s[0], set())   →   set1 := set()
//	                               fmt.Println(s[0], set1)
//
// A statement whose late operands its calls cannot change, and which
// cannot panic, is left as it is, so most are.
//
// The pass changes only the AST and the type checker's facts about the
// nodes it makes; the rules then translate the program as written.
package order

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/parser"
	"go/token"
	"go/types"
	"slices"
	"strconv"
	"strings"
	"sync"
	"unicode/utf8"

	"go2rust/facts"
)

// Package rewrites the function bodies of a type-checked package.
func Package(info *types.Info, pkg *types.Package, files []*ast.File, settled map[types.Object]bool) {
	f := facts.Compute(info, files)
	for _, file := range files {
		for _, d := range file.Decls {
			switch d := d.(type) {
			case *ast.FuncDecl:
				if d.Body == nil {
					continue
				}
				p := newPass(info, pkg, f.Shapes, settled, d)
				var sig *types.Signature
				if obj, ok := info.Defs[d.Name].(*types.Func); ok {
					sig = obj.Type().(*types.Signature)
				}
				p.functions(d, sig, d.Body)
			case *ast.GenDecl:
				for _, spec := range d.Specs {
					if vs, ok := spec.(*ast.ValueSpec); ok && d.Tok == token.VAR {
						newPass(info, pkg, f.Shapes, settled, vs).packageVars(vs)
					}
				}
			}
		}
	}
}

func newPass(info *types.Info, pkg *types.Package, shapes map[*types.Var]facts.Shape, settled map[types.Object]bool, in ast.Node) *pass {
	p := &pass{info: info, pkg: pkg, shapes: shapes, settled: settled, names: map[string]bool{}, gotos: map[string]bool{}, wrappers: map[*ast.BlockStmt]bool{}, fn: in, captured: map[*types.Var]bool{}}
	p.capture(in)
	ast.Inspect(in, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.Ident:
			p.names[n.Name] = true
		case *ast.BranchStmt:
			if n.Tok == token.GOTO {
				p.gotos[n.Label.Name] = true
			}
		}
		return true
	})
	return p
}

func (p *pass) capture(n ast.Node) {
	ast.Inspect(n, func(n ast.Node) bool {
		switch fn := n.(type) {
		case *ast.FuncLit:
			p.captures(fn)
		case *ast.RangeStmt:
			if _, overFunc := underCore(p.info.TypeOf(fn.X)).(*types.Signature); overFunc {
				p.captures(fn)
			}
		}
		return true
	})
}

func (p *pass) captures(fn ast.Node) {
	ast.Inspect(fn, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok {
			if v, ok := p.info.Uses[id].(*types.Var); ok && (v.Pos() < fn.Pos() || v.Pos() >= fn.End()) {
				p.captured[v] = true
			}
		}
		return true
	})
}

func (p *pass) functions(in ast.Node, sig *types.Signature, body *ast.BlockStmt) {
	var lits []*ast.FuncLit
	ast.Inspect(in, func(n ast.Node) bool {
		if lit, ok := n.(*ast.FuncLit); ok {
			lits = append(lits, lit)
		}
		return true
	})
	if body != nil {
		p.fn, p.sig, p.defers = in, sig, defers(body)
		p.block(body)
	}
	for _, lit := range lits {
		p.fn = lit
		p.sig, _ = p.info.TypeOf(lit).(*types.Signature)
		p.defers = defers(lit.Body)
		p.block(lit.Body)
	}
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

func (p *pass) packageVars(vs *ast.ValueSpec) {
	p.functions(vs, nil, nil)
	for i := range vs.Values {
		x := vs.Values[i]
		var t types.Type
		if vs.Type != nil {
			t = p.info.TypeOf(vs.Type)
		}
		result := p.valueType(x, t)
		pre := p.before(p.newScan().static(target{&vs.Values[i], t}))
		if len(pre) == 0 {
			continue
		}
		var results []*types.Var
		if tup, ok := result.(*types.Tuple); ok {
			for v := range tup.Variables() {
				results = append(results, types.NewParam(x.Pos(), p.pkg, "", v.Type()))
			}
		} else {
			results = append(results, types.NewParam(x.Pos(), p.pkg, "", result))
		}
		sig := types.NewSignatureType(nil, nil, nil, nil, types.NewTuple(results...), false)
		fields := &ast.FieldList{}
		for _, r := range results {
			name := &ast.Ident{NamePos: x.Pos(), Name: r.Type().String()}
			fields.List = append(fields.List, &ast.Field{Type: name})
		}
		returned := []ast.Expr{vs.Values[i]}
		if _, isCall := ast.Unparen(vs.Values[i]).(*ast.CallExpr); len(results) > 1 && !isCall {
			returned = nil
			pre = append(pre, p.defineResults(vs.Values[i], p.nameFor(x), result.(*types.Tuple), &returned))
		}
		body := &ast.BlockStmt{Lbrace: x.Pos(), List: append(pre, &ast.ReturnStmt{Return: x.Pos(), Results: returned}), Rbrace: x.End()}
		lit := &ast.FuncLit{Type: &ast.FuncType{Func: x.Pos(), Params: &ast.FieldList{}, Results: fields}, Body: body}
		p.info.Types[lit] = value(sig)
		call := &ast.CallExpr{Fun: lit, Lparen: x.Pos(), Rparen: x.End()}
		p.info.Types[call] = value(result)
		vs.Values[i] = call
		for _, in := range p.info.InitOrder {
			if in.Rhs == x {
				in.Rhs = call
			}
		}
	}
}

type pass struct {
	info    *types.Info
	pkg     *types.Package
	shapes  map[*types.Var]facts.Shape
	settled map[types.Object]bool
	// sig is the signature of the function whose statements these are.
	sig      *types.Signature
	fn       ast.Node
	captured map[*types.Var]bool
	defers   bool
	// names are the identifiers of the function, which a new variable's
	// name must not be.
	names map[string]bool
	// gotos are the labels a goto names.
	gotos map[string]bool
	// wrappers are the blocks made to hold an if or switch statement after
	// the operations moved out of its condition or tag.
	wrappers map[*ast.BlockStmt]bool
}

// block rewrites a statement list and the lists inside it.
func (p *pass) block(b *ast.BlockStmt) {
	if b != nil {
		b.List = p.list(b.List)
	}
}

func (p *pass) list(stmts []ast.Stmt) []ast.Stmt {
	var out []ast.Stmt
	for _, s := range splitVarGroups(splitLabels(stmts)) {
		pre, s2 := p.stmt(s)
		out = append(out, pre...)
		out = append(out, s2)
	}
	return out
}

func splitLabels(stmts []ast.Stmt) []ast.Stmt {
	var out []ast.Stmt
	for _, s := range stmts {
		for l, ok := s.(*ast.LabeledStmt); ok; l, ok = s.(*ast.LabeledStmt) {
			inner, again := l.Stmt.(*ast.LabeledStmt)
			if !again {
				break
			}
			l.Stmt = &ast.EmptyStmt{Semicolon: l.Colon, Implicit: true}
			out = append(out, l)
			s = inner
		}
		out = append(out, s)
	}
	return out
}

// splitVarGroups gives each spec of a var group a declaration of its
// own: the specs are declarations one after another, each value computed
// once the variables before it are declared, so what comes before one is
// ordered with it alone.
func splitVarGroups(stmts []ast.Stmt) []ast.Stmt {
	var out []ast.Stmt
	for _, s := range stmts {
		var g *ast.GenDecl
		if d, ok := s.(*ast.DeclStmt); ok {
			g, _ = d.Decl.(*ast.GenDecl)
		}
		if g == nil || g.Tok != token.VAR || len(g.Specs) < 2 {
			out = append(out, s)
			continue
		}
		for _, spec := range g.Specs {
			out = append(out, &ast.DeclStmt{Decl: &ast.GenDecl{Doc: g.Doc, TokPos: g.TokPos, Tok: token.VAR, Specs: []ast.Spec{spec}}})
		}
	}
	return out
}

// nested rewrites the statement lists inside a statement.
func (p *pass) nested(s ast.Stmt) {
	switch s := s.(type) {
	case *ast.BlockStmt:
		p.block(s)
	case *ast.IfStmt:
		p.block(s.Body)
		if s.Else != nil {
			p.nested(s.Else)
		}
	case *ast.ForStmt:
		p.block(s.Body)
	case *ast.RangeStmt:
		p.rangeTargets(s)
		if _, overFunc := underCore(p.info.TypeOf(s.X)).(*types.Signature); overFunc {
			outer := p.fn
			p.fn = s
			p.block(s.Body)
			p.fn = outer
			return
		}
		p.block(s.Body)
	case *ast.SwitchStmt:
		p.clauses(s.Body)
	case *ast.TypeSwitchStmt:
		p.clauses(s.Body)
	case *ast.SelectStmt:
		p.clauses(s.Body)
	}
}

// rangeTargets gives a range that assigns to places it already has, such as
// `for i, x[f()] = range y { … }`, an assignment of its own at the body's
// start: `for k1, v1 := range y { i, x[f()] = k1, v1; … }`. gc orders the
// places' operands as that statement does, in every iteration. Over a
// function, gc's rewrite of the body assigns the key and then the value, in
// two statements, before it checks that the iterator may call the body: a
// block at the range's own position holds them (rangeAssigns in rules).
func (p *pass) rangeTargets(s *ast.RangeStmt) {
	if s.Tok != token.ASSIGN || isPlain(s.Key) && isPlain(s.Value) {
		return
	}
	kt, vt := rangeTypes(p.info.TypeOf(s.X))
	if b, ok := kt.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
		kt = p.info.TypeOf(s.Key)
	}
	produced := func(target ast.Expr, name string, t types.Type) (def, use ast.Expr) {
		if target == nil || isBlank(target) {
			return target, target
		}
		v := p.newVar(s.For, name, t)
		return p.def(v), p.use(v)
	}
	k, kv := produced(s.Key, "k", kt)
	v, vv := produced(s.Value, "v", vt)
	var assigns []ast.Stmt
	assign := func(lhs, rhs []ast.Expr) {
		assigns = append(assigns, &ast.AssignStmt{Lhs: lhs, TokPos: s.For, Tok: token.ASSIGN, Rhs: rhs})
	}
	_, overFunc := underCore(p.info.TypeOf(s.X)).(*types.Signature)
	key, value := !isBlank(s.Key), s.Value != nil && !isBlank(s.Value)
	if key && value && !overFunc {
		assign([]ast.Expr{s.Key, s.Value}, []ast.Expr{kv, vv})
	} else {
		if key {
			assign([]ast.Expr{s.Key}, []ast.Expr{kv})
		}
		if value {
			assign([]ast.Expr{s.Value}, []ast.Expr{vv})
		}
	}
	if overFunc {
		assigns = []ast.Stmt{&ast.BlockStmt{Lbrace: s.For, List: assigns, Rbrace: s.For}}
	}
	s.Key, s.Value, s.Tok = k, v, token.DEFINE
	s.Body.List = append(assigns, s.Body.List...)
}

// rangeLength gives a range over an array, or a pointer to one, that has no
// place for a value its length to range over: Go evaluates the array only
// for its calls and receives.
func (p *pass) rangeLength(s *ast.RangeStmt) {
	if s.Value != nil || p.calls(s.X) {
		return
	}
	t := p.info.TypeOf(s.X).Underlying()
	if ptr, ok := t.(*types.Pointer); ok {
		t = ptr.Elem().Underlying()
	}
	if arr, ok := t.(*types.Array); ok {
		n := &ast.BasicLit{ValuePos: s.X.Pos(), Kind: token.INT, Value: strconv.FormatInt(arr.Len(), 10)}
		p.info.Types[n] = number(int(arr.Len()))
		s.X = n
	}
}

// calls reports an expression that calls a function or receives when it is
// evaluated.
func (p *pass) calls(x ast.Expr) bool {
	found := false
	ast.Inspect(x, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.CallExpr:
			found = found || p.info.Types[n].Value == nil && !p.isType(n.Fun)
		case *ast.UnaryExpr:
			found = found || n.Op == token.ARROW
		}
		x, isExpr := n.(ast.Expr)
		return !found && (!isExpr || p.info.Types[x].Value == nil)
	})
	return found
}

// isPlain reports a range target that is a variable, or none.
func isPlain(x ast.Expr) bool {
	if x == nil {
		return true
	}
	_, ok := ast.Unparen(x).(*ast.Ident)
	return ok
}

// rangeTypes is the types of the key and value a range over a value of
// type t produces; nil for one it does not produce.
func rangeTypes(t types.Type) (types.Type, types.Type) {
	switch u := underCore(t).(type) {
	case *types.Basic:
		if u.Info()&types.IsString != 0 {
			return types.Typ[types.Int], types.Universe.Lookup("rune").Type()
		}
		return t, nil
	case *types.Slice:
		return types.Typ[types.Int], u.Elem()
	case *types.Array:
		return types.Typ[types.Int], u.Elem()
	case *types.Pointer:
		return types.Typ[types.Int], underCore(u.Elem()).(*types.Array).Elem()
	case *types.Map:
		return u.Key(), u.Elem()
	case *types.Chan:
		return u.Elem(), nil
	case *types.Signature:
		yield := underCore(u.Params().At(0).Type()).(*types.Signature).Params()
		return at(yield, 0), at(yield, 1)
	}
	return t, nil
}

func (p *pass) clauses(b *ast.BlockStmt) {
	for _, c := range b.List {
		switch c := c.(type) {
		case *ast.CaseClause:
			c.Body = p.list(c.Body)
		case *ast.CommClause:
			p.parallelReceive(c)
			c.Body = p.list(c.Body)
		}
	}
}

func (p *pass) parallelReceive(c *ast.CommClause) {
	s, ok := c.Comm.(*ast.AssignStmt)
	if !ok || s.Tok != token.ASSIGN {
		return
	}
	places := 0
	moves, plain := false, true
	for i, l := range s.Lhs {
		if isBlank(l) {
			continue
		}
		sc := p.newScan()
		places++
		_, name := ast.Unparen(l).(*ast.Ident)
		plain = plain && name
		place, reached := sc.place(&s.Lhs[i], storing)
		moves = moves || len(place.early) > 0 || len(join(place.run(), sc.after(reached)).moved()) > 0
	}
	if !moves && (places < 2 || plain) {
		return
	}
	received := []types.Type{underCore(p.info.TypeOf(ast.Unparen(s.Rhs[0]).(*ast.UnaryExpr).X)).(*types.Chan).Elem(), types.Typ[types.Bool]}
	assign := &ast.AssignStmt{TokPos: s.TokPos, Tok: token.ASSIGN}
	for i, l := range s.Lhs {
		if isBlank(l) {
			continue
		}
		v := p.newVar(l.Pos(), "v", received[i])
		assign.Lhs, assign.Rhs = append(assign.Lhs, l), append(assign.Rhs, p.use(v))
		s.Lhs[i] = p.def(v)
	}
	s.Tok = token.DEFINE
	c.Body = append([]ast.Stmt{assign}, c.Body...)
}

// stmt rewrites one statement: the statements to put before it, and the
// statement itself.
func (p *pass) stmt(s ast.Stmt) ([]ast.Stmt, ast.Stmt) {
	p.nested(s)
	sc := p.newScan()
	switch s := s.(type) {
	case *ast.ExprStmt:
		return p.before(sc.expr(&s.X, nil).all()), s
	case *ast.AssignStmt:
		return p.assign(sc, s)
	case *ast.ReturnStmt:
		return p.returns(sc, s), s
	case *ast.SendStmt:
		return p.before(sc.send(s)), s
	case *ast.IncDecStmt:
		return p.before(sc.update(&s.X, nil, s.Tok, nil)), s
	case *ast.GoStmt:
		return p.before(sc.deferred(s.Call)), s
	case *ast.DeferStmt:
		return p.before(sc.deferred(s.Call)), s
	case *ast.DeclStmt:
		return p.declaration(sc, s), s
	case *ast.IfStmt:
		return p.ifStmt(s)
	case *ast.ForStmt:
		return p.forStmt(s), s
	case *ast.RangeStmt:
		p.rangeLength(s)
		return p.before(sc.expr(&s.X, nil).all()), s
	case *ast.SwitchStmt:
		return p.switchStmt(s)
	case *ast.TypeSwitchStmt:
		return p.typeSwitch(sc, s)
	case *ast.SelectStmt:
		return p.before(sc.selects(s)), s
	case *ast.LabeledStmt:
		return p.labeled(s)
	case *ast.BlockStmt, *ast.BranchStmt, *ast.EmptyStmt:
		return nil, s
	default:
		panic(fmt.Sprintf("order: no rule for %T", s))
	}
}

func (p *pass) before(seq sequence) []ast.Stmt {
	var pre []ast.Stmt
	p.move(seq.moved(), &pre)
	return pre
}

func (p *pass) move(seq sequence, pre *[]ast.Stmt) {
	for _, st := range seq {
		if st.hold != nil {
			st.hold(pre)
			continue
		}
		if st.slot == nil {
			panic("order: a store cannot move before its statement")
		}
		p.declare(st, pre)
	}
}

func (p *pass) declare(st *step, pre *[]ast.Stmt) {
	x := *st.slot
	if tup, ok := st.typ.(*types.Tuple); ok {
		if st.spread == nil {
			panic("order: an operation with several results cannot move")
		}
		var uses []ast.Expr
		*pre = append(*pre, p.defineResults(x, st.name, tup, &uses))
		st.spread.Args = uses
		return
	}
	v := p.newVar(x.Pos(), st.name, st.typ)
	*pre = append(*pre, p.define(v, x))
	*st.slot = p.inPlaceOf(x, v)
}

func (p *pass) defineResults(x ast.Expr, name string, tup *types.Tuple, uses *[]ast.Expr) ast.Stmt {
	var defs []ast.Expr
	for i := 0; i < tup.Len(); i++ {
		v := p.newVar(x.Pos(), name, types.Default(tup.At(i).Type()))
		defs, *uses = append(defs, p.def(v)), append(*uses, p.use(v))
	}
	return &ast.AssignStmt{Lhs: defs, TokPos: x.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{x}}
}

func (p *pass) define(v *types.Var, x ast.Expr) ast.Stmt {
	return &ast.AssignStmt{Lhs: []ast.Expr{p.def(v)}, TokPos: x.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{x}}
}

func (p *pass) store(place, x ast.Expr) ast.Stmt {
	return &ast.AssignStmt{Lhs: []ast.Expr{place}, TokPos: x.Pos(), Tok: token.ASSIGN, Rhs: []ast.Expr{x}}
}

func (p *pass) not(x ast.Expr) ast.Expr {
	tv := value(p.info.TypeOf(x))
	if _, isIdent := x.(*ast.Ident); !isIdent {
		x = &ast.ParenExpr{Lparen: x.Pos(), X: x, Rparen: x.End()}
		p.info.Types[x] = tv
	}
	not := &ast.UnaryExpr{OpPos: x.Pos(), Op: token.NOT, X: x}
	p.info.Types[not] = tv
	return not
}

func (p *pass) newVar(pos token.Pos, base string, t types.Type) *types.Var {
	for i := 1; ; i++ {
		name := fmt.Sprintf("%s%d", base, i)
		if !p.names[name] {
			p.names[name] = true
			return types.NewVar(pos, p.pkg, name, t)
		}
	}
}

func (p *pass) def(v *types.Var) *ast.Ident {
	id := &ast.Ident{NamePos: v.Pos(), Name: v.Name()}
	p.info.Defs[id] = v
	return id
}

func (p *pass) use(v *types.Var) *ast.Ident {
	id := &ast.Ident{NamePos: v.Pos(), Name: v.Name()}
	p.info.Uses[id] = v
	p.info.Types[id] = variable(v.Type())
	return id
}

func (p *pass) inPlaceOf(x ast.Expr, v *types.Var) *ast.Ident {
	id := p.use(v)
	id.NamePos = x.End() - token.Pos(len(id.Name))
	return id
}

func (p *pass) assign(sc *scan, s *ast.AssignStmt) ([]ast.Stmt, ast.Stmt) {
	switch {
	case s.Tok != token.ASSIGN && s.Tok != token.DEFINE:
		return p.update(sc, s), s
	case len(s.Lhs) != len(s.Rhs):
		return p.assignResults(sc, s)
	case len(s.Lhs) > 1:
		return p.parallel(sc, s)
	case s.Tok == token.DEFINE || isBlank(s.Lhs[0]):
		return p.before(sc.expr(&s.Rhs[0], nil).all()), s
	}
	v := sc.expr(&s.Rhs[0], p.info.TypeOf(s.Lhs[0]))
	place, reached := sc.place(&s.Lhs[0], storing)
	last := sc.after(reached)
	if p.isMapEntry(s.Lhs[0]) {
		return p.before(join(place.early, v.early, v.run(), place.run(), last)), s
	}
	return p.before(join(place.early, v.early, place.mid, place.copied, v.run(), place.rest(), last)), s
}

func (p *pass) update(sc *scan, s *ast.AssignStmt) []ast.Stmt {
	var old *types.Var
	hold := func(pre *[]ast.Stmt) {
		old = p.newVar(s.Pos(), p.nameFor(s.Lhs[0]), p.info.TypeOf(s.Lhs[0]))
		*pre = append(*pre, p.define(old, s.Lhs[0]))
	}
	pre := p.before(sc.update(&s.Lhs[0], &s.Rhs[0], s.Tok, hold))
	if old != nil {
		by := &ast.ParenExpr{Lparen: s.Rhs[0].Pos(), X: s.Rhs[0], Rparen: s.Rhs[0].End()}
		p.info.Types[by] = p.info.Types[s.Rhs[0]]
		result := &ast.BinaryExpr{X: p.use(old), OpPos: s.TokPos, Op: s.Tok - token.ADD_ASSIGN + token.ADD, Y: by}
		p.info.Types[result] = value(old.Type())
		s.Tok, s.Rhs[0] = token.ASSIGN, result
	}
	return pre
}

func (s *scan) after(st *step) sequence {
	if st == nil {
		return nil
	}
	s.clock++
	st.at = s.clock
	return sequence{st}
}

// entry puts a map entry that one of several assignments sets in the map, as
// gc does before the value's late operations: when one of them panics, the
// entry is there with the value it had, or zero. A single assignment needs
// none: gc evaluates its value first.
func (s *scan) entry(slot *ast.Expr) *step {
	st := s.step(slot, s.p.info.TypeOf(*slot))
	st.effect, st.faults = true, true
	st.hold = func(pre *[]ast.Stmt) { s.p.holdAddress(slot, pre) }
	return st
}

func (p *pass) isMapEntry(x ast.Expr) bool {
	index, ok := ast.Unparen(x).(*ast.IndexExpr)
	if !ok {
		return false
	}
	_, isMap := underCore(p.info.TypeOf(index.X)).(*types.Map)
	return isMap
}

func (s *scan) update(slot, by *ast.Expr, tok token.Token, hold func(pre *[]ast.Stmt)) sequence {
	p := s.p
	divides := tok == token.QUO_ASSIGN || tok == token.REM_ASSIGN
	valueFirst := p.isMapEntry(*slot) && !divides
	var v operand
	if by != nil && valueFirst {
		v = s.expr(by, nil)
	}
	place, reached := s.place(slot, storing)
	if !valueFirst {
		for _, st := range place.all() {
			st.moves = st.moves || st.effect
		}
	}
	var read sequence
	if reached != nil {
		r := *reached
		r.effect, r.reads, r.hold = false, true, hold
		read = s.after(&r)
	}
	var op sequence
	if by != nil {
		if !valueFirst {
			v = s.expr(by, nil)
		}
		t, _ := underCore(p.info.TypeOf(*slot)).(*types.Basic)
		n, _ := underCore(p.info.TypeOf(*by)).(*types.Basic)
		integer := t == nil || t.Info()&types.IsInteger != 0
		signed := n == nil || n.Info()&types.IsUnsigned == 0
		shifts := tok == token.SHL_ASSIGN || tok == token.SHR_ASSIGN
		if p.info.Types[*by].Value == nil && (divides && integer || shifts && signed) {
			op = s.after(&step{faults: true})
		}
	}
	last := s.after(reached)
	switch {
	case !p.isMapEntry(*slot):
		return join(place.early, v.early, place.mid, place.copied, v.mid, place.rest(), read, v.late, op, last)
	case divides:
		return join(place.early, v.early, place.run(), read, v.run(), op, last)
	default:
		return join(place.early, v.early, v.run(), place.run(), op, last)
	}
}

func (p *pass) assignResults(sc *scan, s *ast.AssignStmt) ([]ast.Stmt, ast.Stmt) {
	if s.Tok == token.DEFINE || !slices.ContainsFunc(s.Lhs, func(x ast.Expr) bool { return !isBlank(x) }) {
		return p.before(sc.expr(&s.Rhs[0], nil).all()), s
	}
	call := sc.expr(&s.Rhs[0], nil).all()
	a := &aliases{p: p, assigned: map[types.Object]bool{}}
	var early, saved, late sequence
	for i := range s.Lhs {
		if isBlank(s.Lhs[i]) {
			continue
		}
		place, reached := sc.place(&s.Lhs[i], storing)
		early = append(early, place.early...)
		held, _, v := p.changedParts(a, &place, &s.Lhs[i])
		saved = append(saved, held...)
		late = join(late, place.run(), sc.after(reached))
		a.stored(v, false)
	}
	if len(join(early, call, saved, late).moved()) == 0 {
		return p.heldTargets(s), s
	}
	var pre []ast.Stmt
	p.move(early, &pre)
	x := s.Rhs[0]
	var results []ast.Expr
	before, define := p.stmt(p.defineResults(x, p.nameFor(x), p.info.TypeOf(x).(*types.Tuple), &results))
	pre = append(append(pre, before...), define)
	s.Rhs = results
	after, last := p.stmt(s)
	return append(pre, after...), last
}

type aliases struct {
	p        *pass
	assigned map[types.Object]bool
	memory   bool
	results  bool
}

func (a *aliases) affected(x ast.Expr) bool {
	found := a.results
	ast.Inspect(x, func(n ast.Node) bool {
		x, ok := n.(ast.Expr)
		if found || !ok || a.p.isType(x) {
			return !found && !ok
		}
		if id, ok := x.(*ast.Ident); ok && a.assigned[a.p.info.ObjectOf(id)] {
			found = true
		}
		if a.p.when(x, nil) != late {
			return false
		}
		found = found || a.memory && a.p.readsMemory(x)
		_, isFunc := x.(*ast.FuncLit)
		return !found && !isFunc
	})
	return found
}

func (a *aliases) stored(v *types.Var, isResult bool) {
	switch {
	case v == nil:
		a.memory = true
	case isResult:
		a.results = true
	case v.Name() == "_":
	case a.p.inMemory(v):
		a.memory = true
	default:
		a.assigned[v] = true
	}
}

func (p *pass) inMemory(v *types.Var) bool {
	if v.IsField() {
		return false
	}
	if p.shared(v) || v.Pos() < p.fn.Pos() || v.Pos() >= p.fn.End() {
		return true
	}
	if hasTypeParam(v.Type()) {
		return false
	}
	size := gcSizes.Sizeof(v.Type())
	return p.captured[v] && size > 128 || size > 128<<10
}

func (p *pass) readsMemory(x ast.Expr) bool {
	if tv, ok := p.info.Types[x]; ok && (tv.Value != nil || tv.IsNil()) {
		return false
	}
	switch x := x.(type) {
	case *ast.Ident:
		v, ok := p.info.Uses[x].(*types.Var)
		return ok && p.inMemory(v)
	case *ast.ParenExpr, *ast.TypeAssertExpr, *ast.KeyValueExpr, *ast.BasicLit:
		return false
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		return sel != nil && (sel.Kind() != types.FieldVal || sel.Indirect() || isPointer(p.info.TypeOf(x.X)))
	case *ast.UnaryExpr:
		return x.Op == token.AND || x.Op == token.NOT
	case *ast.BinaryExpr:
		switch x.Op {
		case token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ:
			return true
		}
		return isStringType(p.info.TypeOf(x))
	case *ast.CallExpr:
		return isStringType(p.info.TypeOf(x)) != isStringType(p.info.TypeOf(x.Args[0]))
	}
	return true
}

func (p *pass) parts(slot *ast.Expr) ([]*ast.Expr, *types.Var) {
	switch x := ast.Unparen(*slot).(type) {
	case *ast.Ident:
		v, _ := p.info.ObjectOf(x).(*types.Var)
		return nil, v
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		if sel == nil {
			v, _ := p.info.Uses[x.Sel].(*types.Var)
			return nil, v
		}
		if sel.Indirect() || isPointer(p.info.TypeOf(x.X)) {
			return []*ast.Expr{&x.X}, nil
		}
		return p.parts(&x.X)
	case *ast.IndexExpr:
		if _, isArray := underCore(p.info.TypeOf(x.X)).(*types.Array); isArray {
			parts, v := p.parts(&x.X)
			return append([]*ast.Expr{&x.Index}, parts...), v
		}
		return []*ast.Expr{&x.X, &x.Index}, nil
	case *ast.StarExpr:
		return []*ast.Expr{&x.X}, nil
	default:
		panic(fmt.Sprintf("order: %T is not a place", x))
	}
}

func (seq sequence) of(x ast.Expr) (in, others sequence) {
	nodes := map[ast.Node]bool{}
	ast.Inspect(x, func(n ast.Node) bool {
		nodes[n] = true
		return true
	})
	for _, st := range seq {
		if st.slot != nil && nodes[*st.slot] {
			in = append(in, st)
		} else {
			others = append(others, st)
		}
	}
	return in, others
}

func (p *pass) changedParts(a *aliases, place *operand, slot *ast.Expr) (held sequence, changed []*ast.Expr, v *types.Var) {
	parts, v := p.parts(slot)
	for _, part := range parts {
		if !a.affected(*part) {
			continue
		}
		changed = append(changed, part)
		var mid, rest sequence
		mid, place.mid = place.mid.of(*part)
		rest, place.late = place.late.of(*part)
		held = join(held, mid, rest)
	}
	return held, changed, v
}

func (p *pass) parallel(sc *scan, s *ast.AssignStmt) ([]ast.Stmt, ast.Stmt) {
	places, values := make([]operand, len(s.Lhs)), make([]operand, len(s.Rhs))
	last, entry := make([]sequence, len(s.Lhs)), make([]*step, len(s.Lhs))
	stores := func(i int) bool { return s.Tok == token.ASSIGN && !isBlank(s.Lhs[i]) }
	var early, saved, late sequence
	entered := make([]bool, len(s.Lhs))
	for i := range s.Rhs {
		var typ types.Type
		if !isBlank(s.Lhs[i]) {
			typ = p.info.TypeOf(s.Lhs[i])
		}
		values[i] = sc.expr(&s.Rhs[i], typ)
	}
	for i := range s.Lhs {
		if !stores(i) {
			continue
		}
		var reached *step
		places[i], reached = sc.place(&s.Lhs[i], storing)
		early = append(early, places[i].early...)
		if p.isMapEntry(s.Lhs[i]) {
			entry[i] = sc.entry(&s.Lhs[i])
		}
		last[i] = sc.after(reached)
	}
	for i := range values {
		early = append(early, values[i].early...)
	}
	a := &aliases{p: p, assigned: map[types.Object]bool{}}
	var saves []*ast.Expr
	for i := range s.Lhs {
		place, v := places[i], (*types.Var)(nil)
		if stores(i) {
			var held sequence
			var parts []*ast.Expr
			held, parts, v = p.changedParts(a, &place, &s.Lhs[i])
			saves, saved = append(saves, parts...), append(saved, held...)
		} else {
			v, _ = p.info.ObjectOf(s.Lhs[i].(*ast.Ident)).(*types.Var)
		}
		value := values[i].run()
		if a.affected(s.Rhs[i]) {
			saves = append(saves, &s.Rhs[i])
			saved, value = append(saved, value...), nil
		}
		switch {
		case entry[i] == nil:
			late = join(late, place.mid, place.copied, value, place.rest(), last[i])
		case value.faults():
			entered[i] = true
			late = join(late, place.run(), sequence{entry[i]}, value, last[i])
		default:
			late = join(late, place.run(), value, last[i])
		}
		if v != nil || stores(i) {
			a.stored(v, false)
		}
	}
	moved := join(early, saved, late).moved()
	split := false
	for _, st := range moved {
		split = split || st.slot == nil
	}
	var pre []ast.Stmt
	if !split {
		p.move(moved, &pre)
		if s.Tok == token.ASSIGN {
			pre = append(pre, p.heldTargets(s)...)
		}
		return pre, s
	}
	p.move(early, &pre)
	for _, slot := range saves {
		x := *slot
		if tv, ok := p.info.Types[x]; ok && (tv.Value != nil || tv.IsNil()) {
			continue
		}
		before, define := p.stmt(p.define(p.newVar(x.Pos(), p.nameFor(x), p.valueType(x, nil)), x))
		pre = append(append(pre, before...), define)
		*slot = p.inPlaceOf(x, p.info.Defs[define.(*ast.AssignStmt).Lhs[0].(*ast.Ident)].(*types.Var))
	}
	for i := range s.Lhs {
		if entered[i] {
			var hold []ast.Stmt
			p.holdAddress(&s.Lhs[i], &hold)
			before, define := p.stmt(hold[0])
			pre = append(append(pre, before...), define)
		}
		before, one := p.stmt(&ast.AssignStmt{Lhs: s.Lhs[i : i+1 : i+1], TokPos: s.TokPos, Tok: token.ASSIGN, Rhs: s.Rhs[i : i+1 : i+1]})
		pre = append(append(pre, before...), one)
	}
	return pre[:len(pre)-1], pre[len(pre)-1]
}

func (p *pass) returns(sc *scan, s *ast.ReturnStmt) []ast.Stmt {
	var results *types.Tuple
	if p.sig != nil {
		results = p.sig.Results()
	}
	if len(s.Results) == 1 {
		return p.before(sc.expr(&s.Results[0], at(results, 0)).all())
	}
	values := make([]operand, len(s.Results))
	var early, saved, late, kept sequence
	for i := range s.Results {
		values[i] = sc.expr(&s.Results[i], at(results, i))
		early = append(early, values[i].early...)
	}
	a := &aliases{p: p, assigned: map[types.Object]bool{}}
	_, overFunc := p.fn.(*ast.RangeStmt)
	for i := range s.Results {
		v := results.At(i)
		if id, ok := ast.Unparen(s.Results[i]).(*ast.Ident); ok && p.info.ObjectOf(id) == v && !overFunc {
			kept = append(kept, values[i].run()...)
			continue
		}
		if a.affected(s.Results[i]) {
			saved = append(saved, values[i].run()...)
		} else {
			late = append(late, values[i].run()...)
		}
		if overFunc {
			a.memory = true
		} else {
			a.stored(v, p.defers)
		}
	}
	return p.before(join(early, saved, late, kept))
}

func (s *scan) send(x *ast.SendStmt) sequence {
	p := s.p
	c := s.expr(&x.Chan, nil)
	var elem types.Type
	if ch, ok := underCore(p.info.TypeOf(x.Chan)).(*types.Chan); ok {
		elem = ch.Elem()
	}
	v := s.expr(&x.Value, elem)
	if p.addressable(x.Value) && isIface(elem) == isIface(p.info.TypeOf(x.Value)) {
		return join(c.early, v.early, c.run(), v.run())
	}
	return join(c.early, v.early, v.run(), c.run())
}

func (s *scan) deferred(x *ast.CallExpr) sequence {
	p := s.p
	var early, saved, late sequence
	a := &aliases{p: p, assigned: map[types.Object]bool{}}
	add := func(x ast.Expr, typ types.Type, o operand) {
		if tv := p.info.Types[x]; tv.Value != nil || tv.IsNil() {
			return
		}
		early = append(early, o.early...)
		if a.affected(x) {
			saved = append(saved, o.run()...)
		} else {
			late = append(late, o.run()...)
		}
		if t := p.valueType(x, typ); !isTuple(t) && !hasTypeParam(t) && gcSizes.Sizeof(t) > 128 {
			a.memory = true
		}
	}
	sel, _ := ast.Unparen(x.Fun).(*ast.SelectorExpr)
	method := sel != nil && p.info.Selections[sel] != nil && p.info.Selections[sel].Kind() == types.MethodVal
	if method {
		recv := p.info.Selections[sel].Obj().Type().(*types.Signature).Recv().Type()
		a.memory = !isIface(recv) && !hasTypeParam(recv) && gcSizes.Sizeof(recv) > 128
	}
	sig, _ := underCore(p.info.TypeOf(x.Fun)).(*types.Signature)
	for i := range x.Args {
		if isTuple(p.info.TypeOf(x.Args[i])) {
			o := s.expr(&x.Args[i], nil)
			o.early[len(o.early)-1].spread = x
			add(x.Args[i], nil, o)
			continue
		}
		arg := target{slot: &x.Args[i]}
		if sig != nil {
			n := sig.Params().Len()
			if sig.Variadic() && i >= n-1 && !x.Ellipsis.IsValid() {
				arg.typ = sig.Params().At(n - 1).Type().Underlying().(*types.Slice).Elem()
			} else {
				arg.typ = sig.Params().At(i).Type()
			}
		}
		values := p.valuesOf(arg, p.elements)
		for i, o := range inSource(p.valuesOf(arg, p.written), values, func(v target) operand { return s.expr(v.slot, v.typ) }) {
			add(*values[i].slot, values[i].typ, o)
		}
	}
	var fun operand
	var own *step
	switch {
	case p.builtin(x) != "" || p.isType(x.Fun):
	case method:
		fun, own = s.receiver(sel, &x.Fun)
	default:
		fun = s.expr(&x.Fun, nil)
	}
	if own != nil {
		fun.late = append(fun.late, own)
	}
	return join(fun.early, early, saved, fun.run(), late)
}

func (s *scan) selects(x *ast.SelectStmt) sequence {
	var seq sequence
	for _, c := range x.Body.List {
		switch comm := c.(*ast.CommClause).Comm.(type) {
		case nil:
		case *ast.SendStmt:
			elem := underCore(s.p.info.TypeOf(comm.Chan)).(*types.Chan).Elem()
			seq = join(seq, s.expr(&comm.Chan, nil).all(), s.expr(&comm.Value, elem).all())
		case *ast.ExprStmt:
			seq = append(seq, s.expr(&ast.Unparen(comm.X).(*ast.UnaryExpr).X, nil).all()...)
		case *ast.AssignStmt:
			seq = append(seq, s.expr(&ast.Unparen(comm.Rhs[0]).(*ast.UnaryExpr).X, nil).all()...)
		default:
			panic(fmt.Sprintf("order: no rule for a select case's %T", comm))
		}
	}
	return seq
}

func (p *pass) declaration(sc *scan, s *ast.DeclStmt) []ast.Stmt {
	g := s.Decl.(*ast.GenDecl)
	if g.Tok != token.VAR {
		return nil
	}
	spec := g.Specs[0].(*ast.ValueSpec)
	var typ types.Type
	if spec.Type != nil {
		typ = p.info.TypeOf(spec.Type)
	}
	if len(spec.Values) == 1 {
		return p.before(sc.expr(&spec.Values[0], typ).all())
	}
	values := make([]operand, len(spec.Values))
	var early, saved, late sequence
	for i := range spec.Values {
		values[i] = sc.expr(&spec.Values[i], typ)
		early = append(early, values[i].early...)
	}
	a := &aliases{p: p, assigned: map[types.Object]bool{}}
	for i := range spec.Values {
		if a.affected(spec.Values[i]) {
			saved = append(saved, values[i].run()...)
		} else {
			late = append(late, values[i].run()...)
		}
		if v, ok := p.info.Defs[spec.Names[i]].(*types.Var); ok {
			a.stored(v, false)
		}
	}
	return p.before(join(early, saved, late))
}

func isTuple(t types.Type) bool {
	_, ok := t.(*types.Tuple)
	return ok
}

func isBlank(x ast.Expr) bool {
	id, ok := x.(*ast.Ident)
	return ok && id.Name == "_"
}

// heldTargets reads, into variables, the operands of an assignment's
// places that mention a variable the assignment itself assigns, or a part
// of one that an earlier target stores to: Go reads the operands of index
// expressions and pointer indirections on the left before any store, so
// in prev, cur, cur.next = cur, cur.next, prev the last store goes through
// the old cur. Read after the statement's early operations, as gc reads
// them, they leave the rules places whose operands no store of the
// statement changes.
func (p *pass) heldTargets(s *ast.AssignStmt) []ast.Stmt {
	if s.Tok != token.ASSIGN || len(s.Lhs) < 2 {
		return nil
	}
	assigned := map[types.Object]bool{}
	for _, l := range s.Lhs {
		if id, ok := ast.Unparen(l).(*ast.Ident); ok && id.Name != "_" {
			if v, ok := p.info.ObjectOf(id).(*types.Var); ok {
				assigned[v] = true
			}
		}
	}
	var stored []part
	mentions := func(x ast.Expr) bool {
		found := p.readsAny(x, stored)
		ast.Inspect(x, func(n ast.Node) bool {
			if id, ok := n.(*ast.Ident); ok && assigned[p.info.ObjectOf(id)] {
				found = true
			}
			return !found
		})
		return found
	}
	var pre []ast.Stmt
	hold := func(slot *ast.Expr) {
		x := *slot
		if tv, ok := p.info.Types[x]; (ok && tv.Value != nil) || !mentions(x) {
			return
		}
		p.declare(&step{slot: slot, typ: p.info.TypeOf(x), name: p.nameFor(x)}, &pre)
	}
	var place func(slot *ast.Expr)
	place = func(slot *ast.Expr) {
		switch x := ast.Unparen(*slot).(type) {
		case *ast.IndexExpr:
			if facts.MayBeArray(p.info.TypeOf(x.X)) {
				place(&x.X)
			} else {
				hold(&x.X)
			}
			hold(&x.Index)
		case *ast.StarExpr:
			hold(&x.X)
		case *ast.SelectorExpr:
			sel := p.info.Selections[x]
			if sel == nil {
				return
			}
			if sel.Indirect() || isPointer(p.info.TypeOf(x.X)) {
				hold(&x.X)
				return
			}
			place(&x.X)
		}
	}
	for i := range s.Lhs {
		place(&s.Lhs[i])
		if of, ok := p.partOf(s.Lhs[i]); ok && len(of.steps) > 0 {
			stored = append(stored, of)
		}
	}
	return pre
}

type part struct {
	v     *types.Var
	steps []partStep
}

type partStep struct {
	at    int64
	known bool
}

func (a part) apart(b part) bool {
	for i := range min(len(a.steps), len(b.steps)) {
		if x, y := a.steps[i], b.steps[i]; x.known && y.known && x.at != y.at {
			return true
		}
	}
	return a.v != b.v
}

func (p *pass) partOf(x ast.Expr) (part, bool) {
	switch x := ast.Unparen(x).(type) {
	case *ast.Ident:
		v, ok := p.info.ObjectOf(x).(*types.Var)
		return part{v: v}, ok
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		if sel == nil {
			return p.partOf(x.Sel)
		}
		if sel.Kind() != types.FieldVal || sel.Indirect() || isPointer(p.info.TypeOf(x.X)) {
			return part{}, false
		}
		of, ok := p.partOf(x.X)
		for _, i := range sel.Index() {
			of.steps = append(of.steps, partStep{at: int64(i), known: true})
		}
		return of, ok
	case *ast.IndexExpr:
		if _, isArray := underCore(p.info.TypeOf(x.X)).(*types.Array); !isArray {
			return part{}, false
		}
		of, ok := p.partOf(x.X)
		var step partStep
		if n := p.info.Types[x.Index].Value; n != nil {
			step.at, step.known = constant.Int64Val(constant.ToInt(n))
		}
		of.steps = append(of.steps, step)
		return of, ok
	}
	return part{}, false
}

func (p *pass) readsAny(x ast.Expr, stored []part) bool {
	found := false
	ast.Inspect(x, func(n ast.Node) bool {
		x, ok := n.(ast.Expr)
		if found || !ok || p.isType(x) || p.info.Types[x].Value != nil {
			return !found && !ok
		}
		read, ok := p.partOf(x)
		if !ok {
			return true
		}
		found = slices.ContainsFunc(stored, func(s part) bool { return !read.apart(s) })
		for y := ast.Unparen(x); !found; {
			switch z := y.(type) {
			case *ast.IndexExpr:
				found = p.readsAny(z.Index, stored)
				y = ast.Unparen(z.X)
			case *ast.SelectorExpr:
				y = ast.Unparen(z.X)
			default:
				return false
			}
		}
		return false
	})
	return found
}

// ifStmt moves the operations of an if's condition before it, in a block
// with its init statement, so that the init's variables keep their
// scope; an else if's go into its else block.
func (p *pass) ifStmt(s *ast.IfStmt) ([]ast.Stmt, ast.Stmt) {
	if e, ok := s.Else.(*ast.IfStmt); ok {
		epre, e2 := p.ifStmt(e)
		if len(epre) > 0 {
			s.Else = &ast.BlockStmt{Lbrace: e.Pos(), List: append(epre, e2), Rbrace: e.End()}
		} else if b, ok := e2.(*ast.BlockStmt); ok {
			s.Else = b
		}
	}
	var pre []ast.Stmt
	if s.Init != nil {
		pre, s.Init = p.stmt(s.Init)
	}
	moved := p.before(p.newScan().expr(&s.Cond, nil).all())
	if len(moved) == 0 {
		return pre, s
	}
	return pre, p.wrap(&s.Init, moved, s)
}

func (p *pass) forStmt(s *ast.ForStmt) []ast.Stmt {
	var pre []ast.Stmt
	if s.Init != nil {
		pre, s.Init = p.stmt(s.Init)
	}
	if s.Post != nil {
		moved, post := p.stmt(s.Post)
		if len(moved) > 0 {
			post = &ast.BlockStmt{Lbrace: post.Pos(), List: append(moved, post), Rbrace: post.End()}
		}
		s.Post = post
	}
	if s.Cond == nil {
		return pre
	}
	moved := p.before(p.newScan().expr(&s.Cond, nil).all())
	if len(moved) == 0 {
		return pre
	}
	stop := &ast.IfStmt{If: s.Cond.Pos(), Cond: p.not(s.Cond), Body: &ast.BlockStmt{List: []ast.Stmt{&ast.BranchStmt{TokPos: s.Cond.Pos(), Tok: token.BREAK}}}}
	s.Body.List = append(append(moved, stop), s.Body.List...)
	s.Cond = nil
	return pre
}

func (p *pass) switchStmt(s *ast.SwitchStmt) ([]ast.Stmt, ast.Stmt) {
	var pre []ast.Stmt
	if s.Init != nil {
		pre, s.Init = p.stmt(s.Init)
	}
	var moved []ast.Stmt
	if s.Tag != nil {
		moved = p.before(p.newScan().expr(&s.Tag, nil).all())
	}
	moves := false
	for _, c := range s.Body.List {
		for i := range c.(*ast.CaseClause).List {
			moves = moves || len(p.newScan().expr(&c.(*ast.CaseClause).List[i], nil).all().moved()) > 0
		}
	}
	if moves {
		moved = append(moved, p.tryCases(s)...)
	}
	if len(moved) == 0 {
		return pre, s
	}
	return pre, p.wrap(&s.Init, moved, s)
}

func (p *pass) tryCases(s *ast.SwitchStmt) []ast.Stmt {
	var out []ast.Stmt
	var tag *types.Var
	if s.Tag != nil {
		tag = p.newVar(s.Tag.Pos(), "tag", p.valueType(s.Tag, nil))
		out = append(out, p.define(tag, s.Tag))
	}
	chosen := p.newVar(s.Switch, "case", types.Typ[types.Int])
	out = append(out, p.define(chosen, p.number(s.Switch, 0)))
	for i, c := range s.Body.List {
		clause := c.(*ast.CaseClause)
		for _, x := range clause.List {
			matches := x
			if tag != nil {
				matches = &ast.BinaryExpr{X: p.use(tag), OpPos: x.Pos(), Op: token.EQL, Y: x}
				p.info.Types[matches] = value(types.Typ[types.Bool])
			}
			try := &ast.IfStmt{If: x.Pos(), Cond: matches, Body: &ast.BlockStmt{Lbrace: x.Pos(), List: []ast.Stmt{p.store(p.use(chosen), p.number(x.Pos(), i+1))}, Rbrace: x.End()}}
			before, ordered := p.ifStmt(try)
			none := &ast.BinaryExpr{X: p.use(chosen), OpPos: x.Pos(), Op: token.EQL, Y: p.number(x.Pos(), 0)}
			p.info.Types[none] = value(types.Typ[types.Bool])
			out = append(out, &ast.IfStmt{If: x.Pos(), Cond: none, Body: &ast.BlockStmt{Lbrace: x.Pos(), List: append(before, ordered), Rbrace: x.End()}})
		}
		if clause.List != nil {
			clause.List = []ast.Expr{p.number(clause.Case, i+1)}
		}
	}
	s.Tag = p.use(chosen)
	return out
}

func (p *pass) number(pos token.Pos, n int) ast.Expr {
	lit := &ast.BasicLit{ValuePos: pos, Kind: token.INT, Value: strconv.Itoa(n)}
	p.info.Types[lit] = number(n)
	return lit
}

func (p *pass) typeSwitch(sc *scan, s *ast.TypeSwitchStmt) ([]ast.Stmt, ast.Stmt) {
	var pre []ast.Stmt
	if s.Init != nil {
		pre, s.Init = p.stmt(s.Init)
	}
	var x ast.Expr
	switch a := s.Assign.(type) {
	case *ast.ExprStmt:
		x = a.X
	case *ast.AssignStmt:
		x = a.Rhs[0]
	default:
		panic(fmt.Sprintf("order: no rule for a type switch's %T", a))
	}
	moved := p.before(sc.expr(&ast.Unparen(x).(*ast.TypeAssertExpr).X, nil).all())
	if len(moved) == 0 {
		return pre, s
	}
	return pre, p.wrap(&s.Init, moved, s)
}

// wrap puts a statement in a block after its init statement and the
// operations moved out of it.
func (p *pass) wrap(init *ast.Stmt, moved []ast.Stmt, s ast.Stmt) *ast.BlockStmt {
	var list []ast.Stmt
	if *init != nil {
		list = append(list, *init)
		*init = nil
	}
	list = append(append(list, moved...), s)
	b := &ast.BlockStmt{Lbrace: s.Pos(), List: list, Rbrace: s.End()}
	p.wrappers[b] = true
	return b
}

// labeled rewrites a labeled statement. Its moved operations go before
// the label, unless a goto names it: a goto must run them too, so they go
// in a block with the statement, which the label then names. A label a
// goto names stays as it is on a switch, which a break may also name,
// and on a statement that declares variables.
func (p *pass) labeled(s *ast.LabeledStmt) ([]ast.Stmt, ast.Stmt) {
	if p.gotos[s.Label.Name] {
		switch in := s.Stmt.(type) {
		case *ast.SwitchStmt, *ast.DeclStmt:
			p.nested(in)
			return nil, s
		case *ast.AssignStmt:
			if in.Tok == token.DEFINE {
				return nil, s
			}
		}
		pre, in := p.stmt(s.Stmt)
		if len(pre) > 0 {
			in = &ast.BlockStmt{Lbrace: in.Pos(), List: append(pre, in), Rbrace: in.End()}
		}
		s.Stmt = in
		return nil, s
	}
	pre, in := p.stmt(s.Stmt)
	if b, ok := in.(*ast.BlockStmt); ok && p.wrappers[b] {
		// The label names the if or switch, for break.
		last := len(b.List) - 1
		b.List[last] = &ast.LabeledStmt{Label: s.Label, Colon: s.Colon, Stmt: b.List[last]}
		return pre, b
	}
	s.Stmt = in
	return pre, s
}

// when says when gc evaluates an operation.
type when int

const (
	// late: when the statement runs, after its early operations.
	late when = iota
	// earlyOp: as it comes, among the calls, into a temporary.
	earlyOp
	// effects: early, and it can change what other operands read.
	effects
)

// when is gc's order pass (cmd/compile/internal/walk/order.go): calls,
// receives, most builtins, && and ||, slicing, a type assertion to a type
// that is not a pointer, a map literal, a string converted to bytes or
// runes, and an operand converted to an interface by address are
// evaluated early.
func (p *pass) when(x ast.Expr, target types.Type) when {
	switch x := x.(type) {
	case *ast.CallExpr:
		if p.isType(x.Fun) {
			to := p.info.TypeOf(x.Fun)
			if isIface(to) && p.convertsEarly(x.Args[0]) {
				return earlyOp
			}
			if isStringToSlice(p.info.TypeOf(x.Args[0]), to) {
				return earlyOp
			}
			break
		}
		switch p.builtin(x) {
		case "", "append", "copy", "recover", "clear", "delete", "close", "panic", "print", "println":
			return effects
		default:
			// len, cap, min, max, real, imag, complex, make, new and
			// unsafe's functions.
			return earlyOp
		}
	case *ast.UnaryExpr:
		if x.Op == token.ARROW {
			return effects
		}
	case *ast.BinaryExpr:
		if x.Op == token.LAND || x.Op == token.LOR {
			return earlyOp
		}
	case *ast.TypeAssertExpr:
		if t := p.info.TypeOf(x); t != nil && !directIface(t) {
			return earlyOp
		}
	case *ast.CompositeLit:
		if _, ok := underCore(p.info.TypeOf(x)).(*types.Map); ok {
			return earlyOp
		}
	case *ast.SliceExpr:
		return earlyOp
	case *ast.FuncLit:
		return late
	}
	if isIface(target) && p.convertsEarly(x) {
		return earlyOp
	}
	return late
}

// convertsEarly reports an operand that gc copies into a temporary to
// convert it to an interface: one that is not addressable, of a type the
// conversion takes by address.
func (p *pass) convertsEarly(x ast.Expr) bool {
	tv, ok := p.info.Types[x]
	if !ok || tv.Value != nil || tv.IsNil() || tv.IsType() {
		return false
	}
	t := tv.Type
	if isIface(t) || isTypeParam(t) || isTuple(t) {
		return false
	}
	return takenByAddress(t) && !p.addressable(x)
}

// changeable reports an identifier of a variable a call can change: a
// package variable, or a local a closure assigns or whose address is
// taken.
func (p *pass) changeable(id *ast.Ident) bool {
	v, ok := p.info.Uses[id].(*types.Var)
	return ok && p.shared(v) && !p.settled[v]
}

func (p *pass) shared(v *types.Var) bool {
	if v.IsField() {
		return false
	}
	if v.Pkg() != nil && v.Parent() == v.Pkg().Scope() {
		return true
	}
	return p.shapes[v] == facts.Shared
}

// addressable is gc's: a variable, or what a pointer or slice holds, or a
// part of an addressable array or struct.
func (p *pass) addressable(x ast.Expr) bool {
	switch x := ast.Unparen(x).(type) {
	case *ast.Ident:
		_, ok := p.info.Uses[x].(*types.Var)
		return ok
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		if sel == nil {
			_, ok := p.info.Uses[x.Sel].(*types.Var)
			return ok
		}
		if sel.Kind() != types.FieldVal {
			return false
		}
		return sel.Indirect() || isPointer(p.info.TypeOf(x.X)) || p.addressable(x.X)
	case *ast.IndexExpr:
		switch underCore(p.info.TypeOf(x.X)).(type) {
		case *types.Slice, *types.Pointer:
			return true
		case *types.Array:
			return p.addressable(x.X)
		}
	case *ast.StarExpr:
		return true
	}
	return false
}

// builtin is the name of the builtin function a call calls, or "".
func (p *pass) builtin(c *ast.CallExpr) string {
	var id *ast.Ident
	switch f := ast.Unparen(c.Fun).(type) {
	case *ast.Ident:
		id = f
	case *ast.SelectorExpr:
		id = f.Sel
	}
	if id != nil {
		if b, ok := p.info.Uses[id].(*types.Builtin); ok {
			return b.Name()
		}
	}
	return ""
}

func (p *pass) isType(x ast.Expr) bool {
	tv, ok := p.info.Types[x]
	return ok && tv.IsType()
}

// nameFor is the base of the name of an operation's variable: the
// function it calls, or what it is.
func (p *pass) nameFor(x ast.Expr) string {
	switch x := ast.Unparen(x).(type) {
	case *ast.Ident:
		return lowerFirst(x.Name)
	case *ast.SelectorExpr:
		return lowerFirst(x.Sel.Name)
	case *ast.CallExpr:
		if p.isType(x.Fun) {
			return "value"
		}
		switch f := ast.Unparen(x.Fun).(type) {
		case *ast.Ident:
			return lowerFirst(f.Name)
		case *ast.SelectorExpr:
			return lowerFirst(f.Sel.Name)
		case *ast.IndexExpr:
			if id, ok := f.X.(*ast.Ident); ok {
				return lowerFirst(id.Name)
			}
		case *ast.IndexListExpr:
			if id, ok := f.X.(*ast.Ident); ok {
				return lowerFirst(id.Name)
			}
		}
		return "call"
	case *ast.UnaryExpr:
		if x.Op == token.ARROW {
			return "received"
		}
	case *ast.TypeAssertExpr:
		return "asserted"
	case *ast.BinaryExpr:
		if x.Op == token.LAND || x.Op == token.LOR {
			return "cond"
		}
	}
	return "value"
}

func lowerFirst(s string) string {
	r, n := utf8.DecodeRuneInString(s)
	if r == '_' || r == utf8.RuneError {
		return "call"
	}
	return strings.ToLower(string(r)) + s[n:]
}

func at(t *types.Tuple, i int) types.Type {
	if t == nil || i >= t.Len() {
		return nil
	}
	return t.At(i).Type()
}

// underCore is a type's underlying type, or a type parameter's core type
// when its type set has one.
func underCore(t types.Type) types.Type {
	if t == nil {
		return nil
	}
	tp, ok := t.(*types.TypeParam)
	if !ok {
		return t.Underlying()
	}
	iface, _ := tp.Underlying().(*types.Interface)
	if iface == nil {
		return nil
	}
	var core types.Type
	for i := 0; i < iface.NumEmbeddeds(); i++ {
		u, ok := iface.EmbeddedType(i).(*types.Union)
		if !ok {
			continue
		}
		for j := 0; j < u.Len(); j++ {
			ut := u.Term(j).Type().Underlying()
			if core != nil && !types.Identical(core, ut) {
				return nil
			}
			core = ut
		}
	}
	return core
}

func isTypeParam(t types.Type) bool {
	_, ok := t.(*types.TypeParam)
	return ok
}

func isIface(t types.Type) bool {
	return t != nil && !isTypeParam(t) && types.IsInterface(t)
}

func isPointer(t types.Type) bool {
	_, ok := underCore(t).(*types.Pointer)
	return ok
}

func isStringToSlice(from, to types.Type) bool {
	b, ok := underCore(from).(*types.Basic)
	if !ok || b.Info()&types.IsString == 0 {
		return false
	}
	_, ok = underCore(to).(*types.Slice)
	return ok
}

// keyByAddress reports a map whose runtime calls take keys by address:
// every map but one whose keys are strings, integers or pointers of 4 or
// 8 bytes and whose elements are at most 128 bytes (mapfast in
// cmd/compile/internal/walk/walk.go; mapKeyTemp converts such a key in
// place).
func (p *pass) keyByAddress(m *types.Map) bool {
	if hasTypeParam(m) {
		// Its sizes depend on the instance.
		return false
	}
	if gcSizes.Sizeof(m.Elem()) > 128 {
		return true
	}
	switch u := m.Key().Underlying().(type) {
	case *types.Basic:
		if u.Info()&types.IsString != 0 {
			return false
		}
		if u.Info()&types.IsInteger != 0 || u.Kind() == types.UnsafePointer {
			size := gcSizes.Sizeof(u)
			return size != 4 && size != 8
		}
	case *types.Pointer, *types.Chan:
		return false
	}
	return true
}

// gcSizes are the sizes gc lays values out with on a 64-bit machine.
var gcSizes = types.SizesFor("gc", "amd64")

// takenByAddress reports a type gc's conversion to an interface takes by
// address, so that it copies an operand that has none (dataWordFuncName
// in cmd/compile/internal/walk/convert.go).
func takenByAddress(t types.Type) bool {
	if hasTypeParam(t) {
		return false
	}
	size, align := gcSizes.Sizeof(t), gcSizes.Alignof(t)
	switch {
	case size == 0:
		// Nothing to read.
		return false
	case size == 2 && align == 2:
		return false
	case size == 4 && align == 4 && !hasPointers(t):
		return false
	case size == 8 && align == 8 && !hasPointers(t):
		return false
	}
	if sc := soleComponent(t); sc != nil {
		switch u := sc.Underlying().(type) {
		case *types.Basic:
			if u.Info()&types.IsString != 0 {
				return false
			}
		case *types.Slice:
			return false
		}
	}
	return true
}

// hasTypeParam reports a type whose size depends on type arguments.
func hasTypeParam(t types.Type) bool {
	seen := map[types.Type]bool{}
	var in func(t types.Type) bool
	in = func(t types.Type) bool {
		if seen[t] {
			return false
		}
		seen[t] = true
		switch t := types.Unalias(t).(type) {
		case *types.TypeParam:
			return true
		case *types.Pointer:
			return in(t.Elem())
		case *types.Slice:
			return in(t.Elem())
		case *types.Array:
			return in(t.Elem())
		case *types.Chan:
			return in(t.Elem())
		case *types.Map:
			return in(t.Key()) || in(t.Elem())
		case *types.Struct:
			for i := 0; i < t.NumFields(); i++ {
				if in(t.Field(i).Type()) {
					return true
				}
			}
		case *types.Named:
			for i := 0; i < t.TypeArgs().Len(); i++ {
				if in(t.TypeArgs().At(i)) {
					return true
				}
			}
			// A type declared in a generic function depends on the
			// function's type parameters.
			return len(facts.TypeParamsOf(t)) > t.TypeParams().Len()
		}
		return false
	}
	return in(t)
}

// directIface reports a type an interface holds in its data word: a
// pointer shape.
func directIface(t types.Type) bool {
	switch u := t.Underlying().(type) {
	case *types.Pointer, *types.Chan, *types.Map, *types.Signature:
		return true
	case *types.Basic:
		return u.Kind() == types.UnsafePointer
	case *types.Array:
		return u.Len() == 1 && directIface(u.Elem())
	case *types.Struct:
		return u.NumFields() == 1 && directIface(u.Field(0).Type())
	}
	return false
}

func soleComponent(t types.Type) types.Type {
	switch u := t.Underlying().(type) {
	case *types.Struct:
		if u.NumFields() != 1 {
			return nil
		}
		return soleComponent(u.Field(0).Type())
	case *types.Array:
		if u.Len() != 1 {
			return nil
		}
		return soleComponent(u.Elem())
	}
	return t
}

func hasPointers(t types.Type) bool {
	switch u := t.Underlying().(type) {
	case *types.Basic:
		return u.Info()&types.IsString != 0 || u.Kind() == types.UnsafePointer
	case *types.Array:
		return u.Len() > 0 && hasPointers(u.Elem())
	case *types.Struct:
		for i := 0; i < u.NumFields(); i++ {
			if hasPointers(u.Field(i).Type()) {
				return true
			}
		}
		return false
	}
	return true
}

var modes = sync.OnceValue(func() map[string]types.TypeAndValue {
	const src = "package v\nvar variable int\nvar _ = variable\nvar _ = -variable\nvar _ = 1\n"
	fset := token.NewFileSet()
	f, err := parser.ParseFile(fset, "v.go", src, 0)
	if err != nil {
		panic(err)
	}
	info := &types.Info{Types: map[ast.Expr]types.TypeAndValue{}}
	if _, err := (&types.Config{}).Check("v", fset, []*ast.File{f}, info); err != nil {
		panic(err)
	}
	out := map[string]types.TypeAndValue{}
	for x, tv := range info.Types {
		switch x.(type) {
		case *ast.Ident:
			if tv.Addressable() {
				out["variable"] = tv
			}
		case *ast.UnaryExpr:
			out["value"] = tv
		case *ast.BasicLit:
			out["constant"] = tv
		}
	}
	return out
})

func mode(name string, t types.Type) types.TypeAndValue {
	tv := modes()[name]
	tv.Type = t
	return tv
}

func variable(t types.Type) types.TypeAndValue {
	return mode("variable", t)
}

func value(t types.Type) types.TypeAndValue {
	return mode("value", t)
}

func number(n int) types.TypeAndValue {
	tv := mode("constant", types.Typ[types.Int])
	tv.Value = constant.MakeInt64(int64(n))
	return tv
}
