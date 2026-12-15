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
	"go/parser"
	"go/token"
	"go/types"
	"strings"
	"sync"
	"unicode/utf8"

	"go2rust/facts"
)

// Package rewrites the function bodies of a type-checked package.
func Package(info *types.Info, pkg *types.Package, files []*ast.File) {
	// Every variable whose address is taken is one a call can change:
	// no Keeps.
	f := facts.Compute(info, files, nil)
	for _, file := range files {
		for _, d := range file.Decls {
			fd, ok := d.(*ast.FuncDecl)
			if !ok || fd.Body == nil {
				continue
			}
			p := &pass{info: info, pkg: pkg, shapes: f.Shapes, names: map[string]bool{}, gotos: map[string]bool{}, wrappers: map[*ast.BlockStmt]bool{}}
			var lits []*ast.FuncLit
			ast.Inspect(fd, func(n ast.Node) bool {
				switch n := n.(type) {
				case *ast.Ident:
					p.names[n.Name] = true
				case *ast.BranchStmt:
					if n.Tok == token.GOTO {
						p.gotos[n.Label.Name] = true
					}
				case *ast.FuncLit:
					lits = append(lits, n)
				}
				return true
			})
			if obj, ok := info.Defs[fd.Name].(*types.Func); ok {
				p.sig = obj.Type().(*types.Signature)
			}
			p.block(fd.Body)
			// A function literal's statements are its own, and its returns
			// return its results.
			for _, lit := range lits {
				p.sig, _ = info.TypeOf(lit).(*types.Signature)
				p.block(lit.Body)
			}
		}
	}
}

type pass struct {
	info   *types.Info
	pkg    *types.Package
	shapes map[*types.Var]facts.Shape
	// sig is the signature of the function whose statements these are.
	sig *types.Signature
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
	for _, s := range splitVarGroups(stmts) {
		pre, s2 := p.stmt(s)
		out = append(out, pre...)
		out = append(out, s2)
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
		p.parallelRange(s)
		p.block(s.Body)
	case *ast.SwitchStmt:
		p.clauses(s.Body)
	case *ast.TypeSwitchStmt:
		p.clauses(s.Body)
	case *ast.SelectStmt:
		p.clauses(s.Body)
	}
}

// parallelRange gives a range that assigns its key and value to places
// it already has an assignment statement of their own, when the value's
// place reads the key's variable: `for i, x[i] = range y { … }` becomes
// `for k1, v1 := range y { i, x[i] = k1, v1; … }`. The range assigns as
// that statement does, in parallel, so x is indexed with i as it was;
// heldTargets then orders the statement as any other.
func (p *pass) parallelRange(s *ast.RangeStmt) {
	if s.Tok != token.ASSIGN || s.Key == nil || s.Value == nil {
		return
	}
	key, ok := ast.Unparen(s.Key).(*ast.Ident)
	if !ok || key.Name == "_" {
		return
	}
	kv, ok := p.info.ObjectOf(key).(*types.Var)
	if !ok {
		return
	}
	if _, plain := ast.Unparen(s.Value).(*ast.Ident); plain {
		return
	}
	reads := false
	ast.Inspect(s.Value, func(n ast.Node) bool {
		if id, ok := n.(*ast.Ident); ok && p.info.ObjectOf(id) == kv {
			reads = true
		}
		return !reads
	})
	if !reads {
		return
	}
	kt, vt := rangeTypes(p.info.TypeOf(s.X))
	if kt == nil || vt == nil {
		return
	}
	fresh := func(base string, t types.Type) (*ast.Ident, *ast.Ident) {
		var name string
		for i := 1; ; i++ {
			name = fmt.Sprintf("%s%d", base, i)
			if !p.names[name] {
				break
			}
		}
		p.names[name] = true
		v := types.NewVar(s.For, p.pkg, name, t)
		def := &ast.Ident{NamePos: s.For, Name: name}
		use := &ast.Ident{NamePos: s.For, Name: name}
		p.info.Defs[def] = v
		p.info.Uses[use] = v
		p.info.Types[use] = variable(t)
		return def, use
	}
	kDef, kUse := fresh("k", kt)
	vDef, vUse := fresh("v", vt)
	assign := &ast.AssignStmt{Lhs: []ast.Expr{s.Key, s.Value}, TokPos: s.For, Tok: token.ASSIGN, Rhs: []ast.Expr{kUse, vUse}}
	s.Key, s.Value, s.Tok = kDef, vDef, token.DEFINE
	s.Body.List = append([]ast.Stmt{assign}, s.Body.List...)
}

// rangeTypes is the types of the key and value a range over a value of
// type t produces, for parallelRange; nil for none.
func rangeTypes(t types.Type) (types.Type, types.Type) {
	switch u := underCore(t).(type) {
	case *types.Basic:
		if u.Info()&types.IsString != 0 {
			return types.Typ[types.Int], types.Universe.Lookup("rune").Type()
		}
	case *types.Slice:
		return types.Typ[types.Int], u.Elem()
	case *types.Array:
		return types.Typ[types.Int], u.Elem()
	case *types.Pointer:
		if a, ok := underCore(u.Elem()).(*types.Array); ok {
			return types.Typ[types.Int], a.Elem()
		}
	case *types.Map:
		return u.Key(), u.Elem()
	}
	// A range over a function is left as it is: gc's rewrite of its body
	// assigns the key, then the value (range_over_func_results_and_bindings).
	return nil, nil
}

func (p *pass) clauses(b *ast.BlockStmt) {
	for _, c := range b.List {
		switch c := c.(type) {
		case *ast.CaseClause:
			c.Body = p.list(c.Body)
		case *ast.CommClause:
			c.Body = p.list(c.Body)
		}
	}
}

// stmt rewrites one statement: the statements to put before it, and the
// statement itself.
func (p *pass) stmt(s ast.Stmt) ([]ast.Stmt, ast.Stmt) {
	p.nested(s)
	sc := p.newScan()
	switch s := s.(type) {
	case *ast.ExprStmt:
		sc.top(&s.X, nil)
	case *ast.AssignStmt:
		p.assign(sc, s)
		return append(p.rewrite(sc), p.heldTargets(s)...), s
	case *ast.ReturnStmt:
		var results *types.Tuple
		if p.sig != nil {
			results = p.sig.Results()
		}
		for i := range s.Results {
			if len(s.Results) == 1 {
				sc.top(&s.Results[i], at(results, i))
			} else {
				sc.expr(&s.Results[i], at(results, i))
			}
		}
	case *ast.SendStmt:
		sc.expr(&s.Chan, nil)
		var elem types.Type
		if ch, ok := underCore(p.info.TypeOf(s.Chan)).(*types.Chan); ok {
			elem = ch.Elem()
		}
		sc.expr(&s.Value, elem)
	case *ast.IncDecStmt:
		sc.expr(&s.X, nil)
	case *ast.GoStmt:
		sc.children(s.Call)
	case *ast.DeferStmt:
		sc.children(s.Call)
	case *ast.DeclStmt:
		g, ok := s.Decl.(*ast.GenDecl)
		if !ok || g.Tok != token.VAR {
			return nil, s
		}
		for _, spec := range g.Specs {
			vs := spec.(*ast.ValueSpec)
			var typ types.Type
			if vs.Type != nil {
				typ = p.info.TypeOf(vs.Type)
			}
			for i := range vs.Values {
				if len(vs.Values) == 1 && len(g.Specs) == 1 {
					sc.top(&vs.Values[i], typ)
				} else {
					sc.expr(&vs.Values[i], typ)
				}
			}
		}
	case *ast.IfStmt:
		return p.ifStmt(s)
	case *ast.ForStmt:
		p.forStmt(s)
		return nil, s
	case *ast.SwitchStmt:
		return p.switchStmt(s)
	case *ast.LabeledStmt:
		return p.labeled(s)
	default:
		return nil, s
	}
	return p.rewrite(sc), s
}

// assign scans an assignment: its places' operands, then its values.
func (p *pass) assign(sc *scan, s *ast.AssignStmt) {
	switch s.Tok {
	case token.DEFINE:
	case token.ASSIGN:
		for i := range s.Lhs {
			sc.place(&s.Lhs[i])
		}
	default:
		// x op= y reads x.
		sc.expr(&s.Lhs[0], nil)
	}
	// In x = f() the call is the statement's own operation, unless the
	// place's operands are read after it.
	top := len(s.Rhs) == 1 && (s.Tok == token.ASSIGN || s.Tok == token.DEFINE) && sc.pending[0] == 0
	for i := range s.Rhs {
		var typ types.Type
		if len(s.Lhs) == len(s.Rhs) && !isBlank(s.Lhs[i]) {
			typ = p.info.TypeOf(s.Lhs[i])
		}
		if top {
			sc.top(&s.Rhs[i], typ)
		} else {
			sc.expr(&s.Rhs[i], typ)
		}
	}
}

func isBlank(x ast.Expr) bool {
	id, ok := x.(*ast.Ident)
	return ok && id.Name == "_"
}

// heldTargets reads, into variables, the operands of an assignment's
// places that mention a variable the assignment itself assigns: Go reads
// the operands of index expressions and pointer indirections on the
// left before any store, so in prev, cur, cur.next = cur, cur.next, prev
// the last store goes through the old cur. Read after the statement's
// early operations, as gc reads them, they leave the rules places whose
// operands no store of the statement changes.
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
	if len(assigned) == 0 {
		return nil
	}
	mentions := func(x ast.Expr) bool {
		found := false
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
		name := "value"
		if id, ok := ast.Unparen(x).(*ast.Ident); ok {
			name = lowerFirst(id.Name)
		}
		p.declare(early{slot: slot, typ: p.info.TypeOf(x), name: name}, &pre)
	}
	var place func(slot *ast.Expr)
	place = func(slot *ast.Expr) {
		switch x := ast.Unparen(*slot).(type) {
		case *ast.IndexExpr:
			if _, isArray := underCore(p.info.TypeOf(x.X)).(*types.Array); isArray {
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
	}
	return pre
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
	sc := p.newScan()
	sc.expr(&s.Cond, nil)
	moved := p.rewrite(sc)
	if len(moved) == 0 {
		return pre, s
	}
	return pre, p.wrap(&s.Init, moved, s)
}

// forStmt moves the operations of a loop's condition, which runs before
// each iteration, to the start of its body, which then breaks when the
// condition is false: for init; ; post { ops; if !(cond) { break }; ... }.
// A continue still runs post and then the condition.
func (p *pass) forStmt(s *ast.ForStmt) {
	if s.Cond == nil {
		return
	}
	// The condition's record, a boolean value, is the new operations'.
	tv := p.info.Types[s.Cond]
	sc := p.newScan()
	sc.expr(&s.Cond, nil)
	moved := p.rewrite(sc)
	if len(moved) == 0 {
		return
	}
	paren := &ast.ParenExpr{Lparen: s.Cond.Pos(), X: s.Cond, Rparen: s.Cond.End()}
	not := &ast.UnaryExpr{OpPos: s.Cond.Pos(), Op: token.NOT, X: paren}
	p.info.Types[paren] = tv
	p.info.Types[not] = tv
	stop := &ast.IfStmt{If: s.Cond.Pos(), Cond: not, Body: &ast.BlockStmt{List: []ast.Stmt{&ast.BranchStmt{TokPos: s.Cond.Pos(), Tok: token.BREAK}}}}
	s.Body.List = append(append(moved, stop), s.Body.List...)
	s.Cond = nil
}

// switchStmt is ifStmt for a switch's tag.
func (p *pass) switchStmt(s *ast.SwitchStmt) ([]ast.Stmt, ast.Stmt) {
	var pre []ast.Stmt
	if s.Init != nil {
		pre, s.Init = p.stmt(s.Init)
	}
	if s.Tag == nil {
		return pre, s
	}
	sc := p.newScan()
	sc.top(&s.Tag, nil)
	moved := p.rewrite(sc)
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

// rewrite moves a statement's early operations, up to the last that can
// change what others read, into variables, if the scan found that one of
// them could change an operand Rust's order reads before it.
func (p *pass) rewrite(sc *scan) []ast.Stmt {
	if !sc.needs {
		return nil
	}
	last := -1
	for i, n := range sc.nodes {
		if n.effect {
			last = i
		}
	}
	var pre []ast.Stmt
	for _, n := range sc.nodes[:last+1] {
		p.declare(n, &pre)
	}
	return pre
}

// declare moves one operation into a new variable: name1 := x. An
// operation with several results stays where it is.
func (p *pass) declare(n early, pre *[]ast.Stmt) {
	x := *n.slot
	t := n.typ
	if t == nil {
		return
	}
	if tup, ok := t.(*types.Tuple); ok {
		if n.spread != nil {
			// r1, r2 := f(), and the builtin's operands are r1, r2.
			var defs, uses []ast.Expr
			for i := 0; i < tup.Len(); i++ {
				def, use := p.newVar(x.Pos(), n.name, tup.At(i).Type())
				defs, uses = append(defs, def), append(uses, use)
			}
			*pre = append(*pre, &ast.AssignStmt{Lhs: defs, TokPos: x.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{x}})
			n.spread.Args = uses
			return
		}
		if tup.Len() != 1 {
			return
		}
		t = tup.At(0).Type()
	}
	def, use := p.newVar(x.Pos(), n.name, t)
	*pre = append(*pre, &ast.AssignStmt{Lhs: []ast.Expr{def}, TokPos: x.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{x}})
	*n.slot = use
}

// newVar declares a variable named base1, or base2 when that name is
// taken, and so on: the identifier that defines it and one that uses it.
func (p *pass) newVar(pos token.Pos, base string, t types.Type) (def, use *ast.Ident) {
	var name string
	for i := 1; ; i++ {
		name = fmt.Sprintf("%s%d", base, i)
		if !p.names[name] {
			break
		}
	}
	p.names[name] = true
	v := types.NewVar(pos, p.pkg, name, t)
	def = &ast.Ident{NamePos: pos, Name: name}
	use = &ast.Ident{NamePos: pos, Name: name}
	p.info.Defs[def] = v
	p.info.Uses[use] = v
	p.info.Types[use] = variable(t)
	return def, use
}

// scan follows one statement's operands in Go's order of evaluation.
type scan struct {
	p *pass
	// pending counts, for the statement and for each early operation
	// being evaluated, the operands it reads when it runs that a call
	// could change or that could panic.
	pending []int
	// nodes are the early operations, in the order gc evaluates them.
	nodes []early
	// needs says an operation with an effect runs, in gc's order, before
	// an operand that Rust's order reads before it.
	needs bool
}

// early is an operation gc evaluates into a temporary as it comes.
type early struct {
	slot *ast.Expr
	// effect says it can change what other operands read: a call, a
	// receive.
	effect bool
	typ    types.Type
	name   string
	// spread is the builtin call whose operands are this call's
	// results, each into its own variable.
	spread *ast.CallExpr
}

func (p *pass) newScan() *scan {
	return &scan{p: p, pending: []int{0}}
}

// top scans the statement's own operation (the call of f(x) as a
// statement, the value of x := v), which runs last whatever it is.
func (s *scan) top(slot *ast.Expr, target types.Type) {
	x := ast.Unparen(*slot)
	if s.p.when(x, target) == late {
		s.expr(slot, target)
		return
	}
	s.children(x)
}

// place scans the operands an assignment's place reads.
func (s *scan) place(slot *ast.Expr) {
	switch x := ast.Unparen(*slot).(type) {
	case *ast.IndexExpr:
		if _, isArray := underCore(s.p.info.TypeOf(x.X)).(*types.Array); isArray {
			s.place(&x.X)
		} else {
			s.expr(&x.X, nil)
		}
		s.key(x)
	case *ast.StarExpr:
		s.expr(&x.X, nil)
	case *ast.SelectorExpr:
		sel := s.p.info.Selections[x]
		if sel == nil {
			return
		}
		if sel.Indirect() || isPointer(s.p.info.TypeOf(x.X)) {
			s.expr(&x.X, nil)
			return
		}
		s.place(&x.X)
	}
}

// expr scans an operand; target is the type it is assigned or passed
// to, which may convert it.
func (s *scan) expr(slot *ast.Expr, target types.Type) {
	x := *slot
	if x == nil {
		return
	}
	if par, ok := x.(*ast.ParenExpr); ok {
		s.expr(&par.X, target)
		return
	}
	if tv, ok := s.p.info.Types[x]; ok && (tv.Value != nil || tv.IsType() || tv.IsNil()) {
		return
	}
	s.node(slot, s.p.when(x, target), target)
}

// node scans an operand gc evaluates at w.
func (s *scan) node(slot *ast.Expr, w when, target types.Type) {
	x := *slot
	if w == late {
		s.children(x)
		if s.p.hazard(x) {
			s.pending[len(s.pending)-1]++
		}
		return
	}
	s.pending = append(s.pending, 0)
	s.children(x)
	s.pending = s.pending[:len(s.pending)-1]
	effect := w == effects || s.p.opaqueEffect(x)
	if effect {
		for _, n := range s.pending {
			if n > 0 {
				s.needs = true
			}
		}
	}
	t := s.p.info.TypeOf(x)
	if b, ok := t.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
		if target != nil && !isIface(target) && !isTypeParam(target) {
			t = target
		} else {
			t = types.Default(t)
		}
	}
	s.nodes = append(s.nodes, early{slot: slot, effect: effect, typ: t, name: s.p.nameFor(x)})
}

// children scans an operation's operands, in order.
func (s *scan) children(x ast.Expr) {
	p := s.p
	switch x := x.(type) {
	case *ast.ParenExpr:
		s.expr(&x.X, nil)
	case *ast.SelectorExpr:
		if p.info.Selections[x] != nil {
			s.expr(&x.X, nil)
		}
	case *ast.IndexExpr:
		if _, isFunc := underCore(p.info.TypeOf(x.X)).(*types.Signature); isFunc {
			return
		}
		s.expr(&x.X, nil)
		s.key(x)
	case *ast.SliceExpr:
		s.expr(&x.X, nil)
		s.expr(&x.Low, nil)
		s.expr(&x.High, nil)
		s.expr(&x.Max, nil)
	case *ast.StarExpr:
		s.expr(&x.X, nil)
	case *ast.UnaryExpr:
		s.expr(&x.X, nil)
	case *ast.TypeAssertExpr:
		s.expr(&x.X, nil)
	case *ast.BinaryExpr:
		if x.Op == token.LAND || x.Op == token.LOR {
			// The right operand runs only as the left says: its own
			// order stays in it.
			s.expr(&x.X, nil)
			return
		}
		var tx, ty types.Type
		if x.Op == token.EQL || x.Op == token.NEQ {
			lt, rt := p.info.TypeOf(x.X), p.info.TypeOf(x.Y)
			if isIface(lt) && !isIface(rt) {
				ty = lt
			} else if isIface(rt) && !isIface(lt) {
				tx = rt
			}
		}
		s.expr(&x.X, tx)
		s.expr(&x.Y, ty)
	case *ast.CompositeLit:
		s.elements(x)
	case *ast.CallExpr:
		s.callArgs(x)
	}
}

// key scans an index, or a map key, which gc copies into a temporary as
// it comes when the map's runtime call takes the key by address
// (mapKeyTemp in walk/order.go).
func (s *scan) key(x *ast.IndexExpr) {
	slot := &x.Index
	m, isMap := underCore(s.p.info.TypeOf(x.X)).(*types.Map)
	if tv, ok := s.p.info.Types[*slot]; !isMap || (ok && (tv.Value != nil || tv.IsNil())) {
		s.expr(slot, s.p.keyType(x))
		return
	}
	k := ast.Unparen(*slot)
	if w := s.p.when(k, m.Key()); w == late && s.p.keyByAddress(m) && !s.p.addressable(k) {
		s.node(&x.Index, earlyOp, m.Key())
		return
	}
	s.expr(slot, m.Key())
}

// elements scans a composite literal's elements. A map literal's entries
// are evaluated one at a time, each whole, and stay in it.
func (s *scan) elements(x *ast.CompositeLit) {
	t := underCore(s.p.info.TypeOf(x))
	if ptr, ok := t.(*types.Pointer); ok {
		t = underCore(ptr.Elem())
	}
	if _, isMap := t.(*types.Map); isMap {
		return
	}
	for i := range x.Elts {
		slot := &x.Elts[i]
		key := ""
		if kv, ok := x.Elts[i].(*ast.KeyValueExpr); ok {
			slot = &kv.Value
			if id, ok := kv.Key.(*ast.Ident); ok {
				key = id.Name
			}
		}
		var target types.Type
		switch t := t.(type) {
		case *types.Struct:
			for j := 0; j < t.NumFields(); j++ {
				if (key == "" && j == i) || (key != "" && t.Field(j).Name() == key) {
					target = t.Field(j).Type()
				}
			}
		case *types.Slice:
			target = t.Elem()
		case *types.Array:
			target = t.Elem()
		}
		s.expr(slot, target)
	}
}

// callArgs scans a call's function and arguments, or a conversion's or
// a builtin's operands.
func (s *scan) callArgs(c *ast.CallExpr) {
	p := s.p
	if p.isType(c.Fun) {
		s.expr(&c.Args[0], nil)
		return
	}
	if name := p.builtin(c); name != "" {
		if len(c.Args) == 1 && isTuple(p.info.TypeOf(c.Args[0])) && p.info.TypeOf(c.Args[0]).(*types.Tuple).Len() > 1 {
			// copy(f()), complex(f()): the call's results go into
			// variables, in Go's order, which the builtin then takes
			// as its operands.
			s.node(&c.Args[0], effects, nil)
			s.nodes[len(s.nodes)-1].spread = c
			s.needs = true
			return
		}
		var elem types.Type
		if name == "append" && !c.Ellipsis.IsValid() {
			if sl, ok := underCore(p.info.TypeOf(c)).(*types.Slice); ok {
				elem = sl.Elem()
			}
		}
		for i := range c.Args {
			var target types.Type
			if i > 0 {
				target = elem
			}
			s.expr(&c.Args[i], target)
		}
		return
	}
	s.expr(&c.Fun, nil)
	sig, _ := underCore(p.info.TypeOf(c.Fun)).(*types.Signature)
	for i := range c.Args {
		var target types.Type
		if sig != nil && !isTuple(p.info.TypeOf(c.Args[i])) {
			n := sig.Params().Len()
			switch {
			case sig.Variadic() && i >= n-1 && !c.Ellipsis.IsValid():
				if sl, ok := sig.Params().At(n - 1).Type().Underlying().(*types.Slice); ok {
					target = sl.Elem()
				}
			case i < n:
				target = sig.Params().At(i).Type()
			}
		}
		s.expr(&c.Args[i], target)
	}
}

func isTuple(t types.Type) bool {
	_, ok := t.(*types.Tuple)
	return ok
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

// opaqueEffect reports a call or receive in the part of an early
// operation whose own order stays in it: a && or ||'s right operand, a
// map literal's entries.
func (p *pass) opaqueEffect(x ast.Expr) bool {
	var parts []ast.Node
	switch x := x.(type) {
	case *ast.BinaryExpr:
		if x.Op == token.LAND || x.Op == token.LOR {
			parts = append(parts, x.Y)
		}
	case *ast.CompositeLit:
		if _, ok := underCore(p.info.TypeOf(x)).(*types.Map); ok {
			for _, el := range x.Elts {
				parts = append(parts, el)
			}
		}
	}
	found := false
	for _, part := range parts {
		ast.Inspect(part, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.FuncLit:
				return false
			case *ast.CallExpr:
				if p.when(n, nil) == effects {
					found = true
				}
			case *ast.UnaryExpr:
				found = found || n.Op == token.ARROW
			}
			return !found
		})
	}
	return found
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

// hazard reports an operand, read when the statement runs, that a call
// could change or that could panic.
func (p *pass) hazard(x ast.Expr) bool {
	switch x := x.(type) {
	case *ast.Ident:
		return p.changeable(x)
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		if sel == nil {
			return p.changeable(x.Sel)
		}
		return sel.Kind() == types.FieldVal && (sel.Indirect() || isPointer(p.info.TypeOf(x.X)))
	case *ast.IndexExpr:
		switch underCore(p.info.TypeOf(x.X)).(type) {
		case *types.Signature:
			return false
		case *types.Array:
			return p.info.Types[x.Index].Value == nil
		}
		return true
	case *ast.StarExpr, *ast.TypeAssertExpr:
		return true
	case *ast.BinaryExpr:
		if x.Op == token.QUO || x.Op == token.REM {
			if b, ok := underCore(p.info.TypeOf(x)).(*types.Basic); ok && b.Info()&types.IsInteger != 0 {
				return p.info.Types[x.Y].Value == nil
			}
		}
	case *ast.CallExpr:
		// A slice converted to an array panics if it is too short.
		if p.isType(x.Fun) {
			_, fromSlice := underCore(p.info.TypeOf(x.Args[0])).(*types.Slice)
			_, toSlice := underCore(p.info.TypeOf(x.Fun)).(*types.Slice)
			return fromSlice && !toSlice
		}
	}
	return false
}

// changeable reports an identifier of a variable a call can change: a
// package variable, or a local a closure assigns or whose address is
// taken.
func (p *pass) changeable(id *ast.Ident) bool {
	v, ok := p.info.Uses[id].(*types.Var)
	if !ok || v.IsField() {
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

func (p *pass) keyType(x *ast.IndexExpr) types.Type {
	if m, ok := underCore(p.info.TypeOf(x.X)).(*types.Map); ok {
		return m.Key()
	}
	return nil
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
	switch x := x.(type) {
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
	if directIface(t) || hasTypeParam(t) {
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

var (
	varMode     types.TypeAndValue
	varModeOnce sync.Once
)

// variable is the type checker's record of an operand that is a variable
// of type t, as it records any variable's use.
func variable(t types.Type) types.TypeAndValue {
	varModeOnce.Do(func() {
		fset := token.NewFileSet()
		f, err := parser.ParseFile(fset, "v.go", "package v\nvar x int\nvar _ = x\n", 0)
		if err != nil {
			panic(err)
		}
		info := &types.Info{Types: map[ast.Expr]types.TypeAndValue{}}
		if _, err := (&types.Config{}).Check("v", fset, []*ast.File{f}, info); err != nil {
			panic(err)
		}
		for x, tv := range info.Types {
			if id, ok := x.(*ast.Ident); ok && id.Name == "x" && tv.Addressable() {
				varMode = tv
			}
		}
	})
	tv := varMode
	tv.Type = t
	return tv
}
