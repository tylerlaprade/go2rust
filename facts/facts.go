// Package facts computes, before any Rust is written, everything a
// translation rule may know beyond its own syntax node. The list is fixed
// by docs/translation_rules.md, section 0:
//
//  1. the type checker's facts about the node (Types);
//  2. each variable's shape (Shapes), and whether it is assigned again
//     after its declaration (Reassigned);
//  3. the facts of each function (Funcs);
//  4. the target of each break, continue and goto (Branches).
//
// A rule reads these and nothing else. A rule never looks at what
// surrounds its node: whatever it needs to know about its surroundings
// is one of these facts, computed here from the whole function.
package facts

import (
	"go/ast"
	"go/token"
	"go/types"
	"go/version"
	"slices"
)

// Facts is everything the rules of one package may read beyond their
// own nodes.
type Facts struct {
	Types  *types.Info
	Shapes map[*types.Var]Shape
	// Reassigned are the variables a statement assigns, whole or in part,
	// after their declaration. A return assigns no variable of the Rust.
	Reassigned map[*types.Var]bool
	Funcs      map[ast.Node]*Func
	Branches   map[*ast.BranchStmt]*Branch
	Targets    map[ast.Stmt]*Target
}

// Shape is how a variable is held (translation_rules.md 1.2).
type Shape int

const (
	// Plain: a Rust `let`, or `let mut` when it is assigned again.
	Plain Shape = iota
	Shared
)

// Func is what a rule may know about the function a node is in.
type Func struct {
	// Node is the *ast.FuncDecl or *ast.FuncLit, or the *ast.RangeStmt
	// of a range over a function, whose body is a function of its own.
	Node ast.Node
	// Sig is the function's signature; for the body of a range over a
	// function, that of the function its returns return from.
	Sig *types.Signature
	// Results are the named result variables, or nil.
	Results  []*types.Var
	HasDefer bool
	// HasGoto and HasReturn say the body has a goto or a return
	// statement: one in the body of a range over a function too, which
	// jumps in or returns from this function, but not one in a function
	// literal, which does so in the literal.
	HasGoto   bool
	HasReturn bool
	// Captures are the variables of enclosing functions a function
	// literal uses, in order of first use.
	Captures []*types.Var
	// Names are the identifiers the function uses, so that a rule can
	// make a temporary that does not collide with any of them.
	Names map[string]bool
}

// Branch is how a break, continue or goto is written in Rust.
type Branch struct {
	// Target is the *ast.ForStmt, *ast.RangeStmt, *ast.SwitchStmt,
	// *ast.TypeSwitchStmt, *ast.SelectStmt or, for goto, the
	// *ast.LabeledStmt it leaves or jumps to.
	Target ast.Stmt
	// Keyword is "break" or "continue": a continue of a loop with a post
	// statement runs that first, or is a break out of the loop's body
	// block.
	Keyword string
	// Label is the Rust label the branch names, or "" when the target is
	// the innermost Rust loop around the branch and needs none.
	Label string
}

// Target is what a loop, switch or select needs for the branches that
// leave it: the labels on the Rust loop or block, "" when none.
type Target struct {
	Label string
	// BodyLabel labels the body block of a loop with a post statement,
	// which a continue leaves so that the post statement runs.
	BodyLabel string
}

// Compute analyzes the files of one type-checked package.
func Compute(info *types.Info, files []*ast.File) *Facts {
	f := &Facts{
		Types:      info,
		Shapes:     map[*types.Var]Shape{},
		Reassigned: map[*types.Var]bool{},
		Funcs:      map[ast.Node]*Func{},
		Branches:   map[*ast.BranchStmt]*Branch{},
		Targets:    map[ast.Stmt]*Target{},
	}
	for _, file := range files {
		for _, d := range file.Decls {
			switch d := d.(type) {
			case *ast.GenDecl:
				// Package variables are reached from other packages and
				// goroutines: always shared.
				if d.Tok == token.VAR {
					for _, s := range d.Specs {
						vs := s.(*ast.ValueSpec)
						for _, n := range vs.Names {
							if v, ok := info.Defs[n].(*types.Var); ok {
								f.Shapes[v] = Shared
							}
						}
						// Function literals in initializers are
						// functions of their own.
						for _, x := range vs.Values {
							ast.Inspect(x, func(n ast.Node) bool {
								if lit, ok := n.(*ast.FuncLit); ok {
									f.function(lit, lit.Type, lit.Body, nil)
									return false
								}
								return true
							})
						}
					}
				}
			case *ast.FuncDecl:
				if d.Body != nil {
					f.function(d, d.Type, d.Body, nil)
				}
			}
		}
	}
	return f
}

const largestOnGoStack = 128 << 10

func sizeWithWordsForTypeParams(t types.Type) int64 {
	sizes := types.SizesFor("gc", "amd64")
	if _, ok := types.Unalias(t).(*types.TypeParam); ok {
		return sizes.Sizeof(types.Typ[types.Uintptr])
	}
	if !HasTypeParam(t) {
		return sizes.Sizeof(t)
	}
	switch u := t.Underlying().(type) {
	case *types.Array:
		return u.Len() * sizeWithWordsForTypeParams(u.Elem())
	case *types.Struct:
		var total int64
		for field := range u.Fields() {
			total += sizeWithWordsForTypeParams(field.Type())
		}
		return total
	default:
		return sizes.Sizeof(u)
	}
}

func IsLargeLocal(v *types.Var) bool {
	return v.Kind() == types.LocalVar && sizeWithWordsForTypeParams(v.Type()) > largestOnGoStack
}

// unwrapPlainVariables turns on the escape analysis: a variable that is
// never shared becomes a plain Rust variable. It was off until every
// program was correct with every variable wrapped, as Tyler's plan
// ordered it: correctness first, then make it smarter, measured by the
// tests.
const unwrapPlainVariables = true

// ShapeOf is a variable's shape: shared, until the escape analysis is on.
func (f *Facts) ShapeOf(v *types.Var) Shape {
	if !unwrapPlainVariables {
		return Shared
	}
	return f.Shapes[v]
}

// function analyzes one function and, through it, the literals inside.
// function analyzes a function: a declaration, a literal, or the body of
// a range over a function, whose returns return from returnsFrom: its
// Sig and Results are that function's.
func (f *Facts) function(node ast.Node, typ *ast.FuncType, body *ast.BlockStmt, returnsFrom *Func) {
	fn := &Func{Node: node, Names: map[string]bool{}}
	switch n := node.(type) {
	case *ast.FuncDecl:
		if obj, ok := f.Types.Defs[n.Name].(*types.Func); ok {
			fn.Sig = obj.Type().(*types.Signature)
		}
	case *ast.FuncLit:
		fn.Sig, _ = f.Types.TypeOf(n).(*types.Signature)
	}
	if returnsFrom != nil {
		fn.Sig = returnsFrom.Sig
	}
	if fn.Sig != nil && fn.Sig.Results().Len() > 0 && fn.Sig.Results().At(0).Name() != "" {
		for i := 0; i < fn.Sig.Results().Len(); i++ {
			fn.Results = append(fn.Results, fn.Sig.Results().At(i))
			fn.Names[fn.Sig.Results().At(i).Name()] = true
		}
	}
	f.Funcs[node] = fn
	a := &funcAnalysis{f: f, fn: fn, own: map[*types.Var]bool{}, assigned: map[*types.Var]int{}, decl: map[*types.Var]bool{}}
	if typ != nil {
		a.declareParams(typ)
	}
	if rs, ok := node.(*ast.RangeStmt); ok && rs.Tok == token.DEFINE {
		// The body of a range over a function is a function of its own,
		// whose parameters are the range's variables.
		for _, x := range []ast.Expr{rs.Key, rs.Value} {
			if id, ok := x.(*ast.Ident); ok {
				if v, ok := f.Types.Defs[id].(*types.Var); ok {
					a.own[v] = true
				}
			}
		}
	}
	if d, ok := node.(*ast.FuncDecl); ok && d.Recv != nil {
		a.declareFields(d.Recv)
	}
	a.walkBlock(body)
	a.finish()
	f.branches(body)
}

// funcAnalysis gathers one function's facts as it walks the function.
type funcAnalysis struct {
	f  *Facts
	fn *Func
	// own are the variables declared in this function (its literals
	// included, which are analyzed on their own as well).
	own map[*types.Var]bool
	// assigned counts assignments to each variable after its declaration.
	assigned map[*types.Var]int
	decl     map[*types.Var]bool
	// captured are variables used inside a nested function literal.
	captured []*types.Var
}

func (a *funcAnalysis) declareParams(typ *ast.FuncType) {
	a.declareFields(typ.Params)
	a.declareFields(typ.Results)
}

func (a *funcAnalysis) declareFields(fl *ast.FieldList) {
	if fl == nil {
		return
	}
	for _, fld := range fl.List {
		for _, n := range fld.Names {
			if v, ok := a.f.Types.Defs[n].(*types.Var); ok {
				a.own[v] = true
			}
		}
	}
}

func EachPassHasItsOwnVariables(info *types.Info, loop ast.Stmt) bool {
	for file, language := range info.FileVersions {
		if file.FileStart <= loop.Pos() && loop.Pos() < file.FileEnd {
			return language == "" || version.Compare(language, "go1.22") >= 0
		}
	}
	return true
}

func (a *funcAnalysis) walkBlock(b *ast.BlockStmt) {
	ast.Inspect(b, a.visit)
}

// visit records declarations, uses, assignments and address-taking, and
// hands each function literal to an analysis of its own.
func (a *funcAnalysis) visit(n ast.Node) bool {
	var lit *Func
	var litBody *ast.BlockStmt
	switch n := n.(type) {
	case *ast.FuncLit:
		a.f.function(n, n.Type, n.Body, nil)
		lit, litBody = a.f.Funcs[n], n.Body
	case *ast.RangeStmt:
		if _, ok := f0(a.f.Types.TypeOf(n.X)); ok {
			// The range expression is this function's; the body is a
			// function of its own (see function).
			ast.Inspect(n.X, a.visit)
			if n.Tok != token.DEFINE {
				for _, x := range []ast.Expr{n.Key, n.Value} {
					if v := rootVar(a.f.Types, x); v != nil {
						a.assign(v)
					}
				}
			}
			a.f.function(n, nil, n.Body, a.fn)
			lit, litBody = a.f.Funcs[n], n.Body
			if lit.HasDefer {
				// A defer in the body defers to this function's return.
				a.fn.HasDefer = true
			}
			if lit.HasGoto {
				a.fn.HasGoto = true
			}
			if lit.HasReturn {
				// So does a return, which assigns its results.
				a.fn.HasReturn = true
				for _, v := range a.fn.Results {
					a.assigned[v]++
				}
			}
			if n.Tok != token.DEFINE {
				// for k, v = range f: the body assigns k and v, and uses
				// the variables they name (a in a[i]), this function's.
				for _, x := range []ast.Expr{n.Key, n.Value} {
					if x == nil {
						continue
					}
					ast.Inspect(x, func(m ast.Node) bool {
						id, ok := m.(*ast.Ident)
						if !ok {
							return true
						}
						if v, ok := a.f.Types.Uses[id].(*types.Var); ok && !v.IsField() && v.Parent() != nil && v.Parent() != v.Pkg().Scope() && !containsVar(lit.Captures, v) {
							lit.Captures = append(lit.Captures, v)
						}
						return true
					})
				}
			}
		}
	}
	if lit != nil {
		for _, v := range lit.Captures {
			if !containsVar(a.captured, v) {
				a.captured = append(a.captured, v)
			}
			// A variable of an outer function that a nested literal
			// uses is captured by this function too.
			if !a.own[v] && !containsVar(a.fn.Captures, v) {
				a.fn.Captures = append(a.fn.Captures, v)
			}
		}
		// Uses inside the literal count as this function's too, for the
		// literal's own captures of this function's variables.
		ast.Inspect(litBody, func(m ast.Node) bool {
			if id, ok := m.(*ast.Ident); ok {
				a.fn.Names[id.Name] = true
			}
			if as, ok := m.(*ast.AssignStmt); ok && as.Tok != token.DEFINE {
				for _, l := range as.Lhs {
					if v := rootVar(a.f.Types, l); v != nil {
						a.assign(v)
					}
				}
			}
			if inc, ok := m.(*ast.IncDecStmt); ok {
				if v := rootVar(a.f.Types, inc.X); v != nil {
					a.assign(v)
				}
			}
			if u, ok := m.(*ast.UnaryExpr); ok && u.Op == token.AND {
				a.addressTaken(u.X)
			}
			return true
		})
		return false
	}
	switch n := n.(type) {
	case *ast.Ident:
		a.fn.Names[n.Name] = true
		if v, ok := a.f.Types.Defs[n].(*types.Var); ok && v != nil {
			a.own[v] = true
		}
		if v, ok := a.f.Types.Uses[n].(*types.Var); ok && !v.IsField() && v.Parent() != nil && v.Parent() != v.Pkg().Scope() {
			if !a.own[v] && !containsVar(a.fn.Captures, v) {
				a.fn.Captures = append(a.fn.Captures, v)
			}
		}
	case *ast.CaseClause:
		// A type switch's variable is declared again in each clause,
		// implicitly: it is the function's own.
		if v, ok := a.f.Types.Implicits[n].(*types.Var); ok {
			a.own[v] = true
		}
	case *ast.ReturnStmt:
		a.fn.HasReturn = true
		// A return with values assigns the named results, which a
		// deferred closure may read after it.
		if len(n.Results) > 0 {
			for _, v := range a.fn.Results {
				a.assigned[v]++
			}
		}
		if _, ok := a.fn.Node.(*ast.RangeStmt); ok {
			// A return in a range over a function assigns or reads the
			// named results of the function it returns from.
			for _, v := range a.fn.Results {
				if !a.own[v] && !containsVar(a.fn.Captures, v) {
					a.fn.Captures = append(a.fn.Captures, v)
				}
			}
		}
	case *ast.DeferStmt:
		a.fn.HasDefer = true
	case *ast.BranchStmt:
		if n.Tok == token.GOTO {
			a.fn.HasGoto = true
		}
	case *ast.AssignStmt:
		if n.Tok != token.DEFINE {
			for _, l := range n.Lhs {
				if v := rootVar(a.f.Types, l); v != nil {
					a.assign(v)
				}
			}
		} else {
			for _, l := range n.Lhs {
				id, ok := l.(*ast.Ident)
				if !ok {
					continue
				}
				// A := that redeclares an existing variable assigns it.
				if v, ok := a.f.Types.Uses[id].(*types.Var); ok {
					a.assign(v)
				}
			}
		}
	case *ast.IncDecStmt:
		if v := rootVar(a.f.Types, n.X); v != nil {
			a.assign(v)
		}
	case *ast.RangeStmt:
		if n.Tok == token.ASSIGN || n.Tok == token.DEFINE && !EachPassHasItsOwnVariables(a.f.Types, n) {
			for _, l := range []ast.Expr{n.Key, n.Value} {
				if v := rootVar(a.f.Types, l); v != nil && n.Tok == token.ASSIGN {
					a.assign(v)
				} else if v != nil {
					a.assigned[v]++
				}
			}
		}
	case *ast.UnaryExpr:
		if n.Op == token.AND {
			a.addressTaken(n.X)
		}
	case *ast.SliceExpr:
		// Slicing an array takes its address.
		if t := a.f.Types.TypeOf(n.X); t != nil && MayBeArray(t) {
			a.addressTaken(n.X)
		}
	case *ast.SelectorExpr:
		// A pointer-method call on an addressable value takes its
		// address.
		if sel := a.f.Types.Selections[n]; sel != nil && sel.Kind() == types.MethodVal {
			if m, ok := sel.Obj().(*types.Func); ok {
				recv := m.Type().(*types.Signature).Recv()
				if recv != nil {
					if _, isPtr := recv.Type().(*types.Pointer); isPtr {
						if _, xPtr := sel.Recv().Underlying().(*types.Pointer); !xPtr {
							a.addressTaken(n.X)
						}
					}
				}
			}
		}
	}
	return true
}

func (a *funcAnalysis) assign(v *types.Var) {
	a.assigned[v]++
	a.f.Reassigned[v] = true
}

// addressTaken marks the variable at the root of a place as shared.
func (a *funcAnalysis) addressTaken(x ast.Expr) {
	if v := rootVar(a.f.Types, x); v != nil {
		a.f.Shapes[v] = Shared
	}
}

// finish decides the shapes of the variables closures capture: a
// variable a closure captures and that is assigned after its declaration
// is shared.
func (a *funcAnalysis) finish() {
	for _, v := range a.captured {
		if a.assigned[v] > 0 || IsLargeLocal(v) {
			a.f.Shapes[v] = Shared
		}
	}
}

// rootVar is the variable a place is part of: x in x, x.f, x[i] (x an
// array), (x). Nil when the place is reached through a pointer, a slice
// or a map, or is not a variable.
func rootVar(info *types.Info, x ast.Expr) *types.Var {
	for {
		switch e := x.(type) {
		case *ast.ParenExpr:
			x = e.X
		case *ast.Ident:
			v, _ := info.ObjectOf(e).(*types.Var)
			if v == nil || v.IsField() {
				return nil
			}
			return v
		case *ast.SelectorExpr:
			sel := info.Selections[e]
			if sel == nil || sel.Kind() != types.FieldVal || sel.Indirect() {
				return nil
			}
			if _, ok := info.TypeOf(e.X).Underlying().(*types.Pointer); ok {
				return nil
			}
			x = e.X
		case *ast.IndexExpr:
			t := info.TypeOf(e.X)
			if t == nil {
				return nil
			}
			if !MayBeArray(t) {
				return nil
			}
			x = e.X
		default:
			return nil
		}
	}
}

func MayBeArray(t types.Type) bool {
	if _, ok := t.Underlying().(*types.Array); ok {
		return true
	}
	tp, ok := types.Unalias(t).(*types.TypeParam)
	if !ok {
		return false
	}
	var in func(it *types.Interface) bool
	in = func(it *types.Interface) bool {
		for i := 0; i < it.NumEmbeddeds(); i++ {
			switch e := it.EmbeddedType(i).(type) {
			case *types.Union:
				for j := 0; j < e.Len(); j++ {
					if inner, ok := e.Term(j).Type().Underlying().(*types.Interface); ok {
						if in(inner) {
							return true
						}
					} else if _, ok := e.Term(j).Type().Underlying().(*types.Array); ok {
						return true
					}
				}
			default:
				if inner, ok := e.Underlying().(*types.Interface); ok {
					if in(inner) {
						return true
					}
				} else if _, ok := e.Underlying().(*types.Array); ok {
					return true
				}
			}
		}
		return false
	}
	it, ok := tp.Constraint().Underlying().(*types.Interface)
	return ok && in(it)
}

func containsVar(vs []*types.Var, v *types.Var) bool {
	for _, w := range vs {
		if w == v {
			return true
		}
	}
	return false
}

// branches resolves every break, continue and goto in a function body
// (not in its literals, which resolve their own) to its target, and
// gives the targets the Rust labels the branches name.
func (f *Facts) branches(body *ast.BlockStmt) {
	b := &branchWalk{f: f, labels: map[string]ast.Stmt{}, lists: map[ast.Stmt]ast.Stmt{}, machines: map[ast.Stmt]string{}, jumps: map[ast.Stmt][]*jump{}}
	b.collectLabels(body)
	b.stmt(body)
	b.labelJumps()
}

type branchWalk struct {
	f *Facts
	// open are the enclosing breakable statements, innermost last, and
	// the statement lists that goto jumps within (a Rust loop each).
	open   []ast.Stmt
	labels map[string]ast.Stmt
	// lists maps each labeled statement to the block or clause whose
	// statement list holds it; machines maps a list that a goto jumps
	// into to the Rust label of the loop that runs it.
	lists    map[ast.Stmt]ast.Stmt
	machines map[ast.Stmt]string
	targets  []ast.Stmt
	jumps    map[ast.Stmt][]*jump
	n        int
}

// collectLabels maps each label of the function to its statement, and
// gives each statement list that holds a goto's label the label of the
// Rust loop that runs it (translation_rules.md 3.10).
func (b *branchWalk) collectLabels(body *ast.BlockStmt) {
	var gotos []*ast.BranchStmt
	ast.Inspect(body, func(n ast.Node) bool {
		var list []ast.Stmt
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.LabeledStmt:
			b.labels[n.Label.Name] = n
		case *ast.BranchStmt:
			if n.Tok == token.GOTO {
				gotos = append(gotos, n)
			}
		case *ast.BlockStmt:
			list = n.List
		case *ast.CaseClause:
			list = n.Body
		case *ast.CommClause:
			list = n.Body
		}
		for _, s := range list {
			if l, ok := s.(*ast.LabeledStmt); ok {
				b.lists[l] = n.(ast.Stmt)
			}
		}
		return true
	})
	for _, g := range gotos {
		l := b.labels[g.Label.Name]
		list := b.lists[l]
		if b.machines[list] == "" {
			b.n++
			b.machines[list] = "'goto_" + itoa(b.n)
		}
		// The labeled statement's Rust label is its list's loop.
		b.target(l).Label = b.machines[list]
	}
}

func (b *branchWalk) target(s ast.Stmt) *Target {
	t := b.f.Targets[s]
	if t == nil {
		t = &Target{}
		b.f.Targets[s] = t
	}
	return t
}

func isLoop(s ast.Stmt) bool {
	switch s.(type) {
	case *ast.ForStmt, *ast.RangeStmt:
		return true
	}
	return false
}

// label names a target's Rust label: the Go label when it has one.
func (b *branchWalk) label(s ast.Stmt, kind string) string {
	for name, l := range b.labels {
		if l.(*ast.LabeledStmt).Stmt == s {
			return rustLabel(name)
		}
	}
	b.n++
	return "'" + kind + "_" + itoa(b.n)
}

// rustLabel is a Go label as a Rust label: Rust labels cannot be
// keywords, so `loop:` becomes 'loop_.
func rustLabel(name string) string {
	if rustKeywords[name] {
		name += "_"
	}
	return "'" + Spelling(name)
}

var rustKeywords = map[string]bool{
	"as": true, "async": true, "await": true, "break": true, "const": true, "continue": true, "crate": true, "dyn": true, "else": true, "enum": true, "extern": true,
	"false": true, "fn": true, "for": true, "if": true, "impl": true, "in": true, "let": true, "loop": true, "match": true, "mod": true, "move": true, "mut": true,
	"pub": true, "ref": true, "return": true, "self": true, "Self": true, "static": true, "struct": true, "super": true, "trait": true, "true": true, "type": true,
	"unsafe": true, "use": true, "where": true, "while": true, "abstract": true, "become": true, "box": true, "do": true, "final": true, "gen": true, "macro": true,
	"override": true, "priv": true, "try": true, "typeof": true, "unsized": true, "virtual": true, "yield": true,
}

func itoa(n int) string {
	if n == 0 {
		return "0"
	}
	var d []byte
	for ; n > 0; n /= 10 {
		d = append([]byte{byte('0' + n%10)}, d...)
	}
	return string(d)
}

func (b *branchWalk) stmt(s ast.Stmt) {
	ast.Inspect(s, func(n ast.Node) bool {
		switch n := n.(type) {
		case *ast.FuncLit:
			return false
		case *ast.ForStmt, *ast.RangeStmt, *ast.SwitchStmt, *ast.TypeSwitchStmt, *ast.SelectStmt:
			st := n.(ast.Stmt)
			b.open = append(b.open, st)
			for _, kid := range children(st) {
				b.stmt(kid)
			}
			b.open = b.open[:len(b.open)-1]
			return false
		case *ast.BlockStmt, *ast.CaseClause, *ast.CommClause:
			// A list that goto jumps within is a Rust loop: a break or
			// continue of a loop around it names that loop's label.
			st := n.(ast.Stmt)
			if b.machines[st] == "" || (len(b.open) > 0 && b.open[len(b.open)-1] == st) {
				return true
			}
			b.open = append(b.open, st)
			b.stmt(st)
			b.open = b.open[:len(b.open)-1]
			return false
		case *ast.BranchStmt:
			b.branch(n)
		}
		return true
	})
}

// children are the statements inside a breakable statement.
func children(s ast.Stmt) []ast.Stmt {
	switch s := s.(type) {
	case *ast.ForStmt:
		return []ast.Stmt{s.Body}
	case *ast.RangeStmt:
		return []ast.Stmt{s.Body}
	case *ast.SwitchStmt:
		return []ast.Stmt{s.Body}
	case *ast.TypeSwitchStmt:
		return []ast.Stmt{s.Body}
	case *ast.SelectStmt:
		return []ast.Stmt{s.Body}
	}
	return nil
}

func (b *branchWalk) branch(n *ast.BranchStmt) {
	br := &Branch{Keyword: n.Tok.String()}
	switch n.Tok {
	case token.GOTO:
		// goto L: the loop that runs L's statement list continues at L.
		br.Target = b.labels[n.Label.Name]
		br.Label = b.machines[b.lists[br.Target]]
		b.f.Branches[n] = br
		return
	case token.FALLTHROUGH:
		b.f.Branches[n] = br
		return
	}
	// The target: the labeled statement, or the innermost loop (for
	// continue) or breakable statement (for break).
	var tgt ast.Stmt
	inner := -1
	for i := len(b.open) - 1; i >= 0; i-- {
		s := b.open[i]
		if n.Label != nil {
			if l, ok := b.labels[n.Label.Name].(*ast.LabeledStmt); ok && l.Stmt == s {
				tgt, inner = s, i
				break
			}
			continue
		}
		if n.Tok == token.CONTINUE && !isLoop(s) {
			continue
		}
		if b.machines[s] != "" {
			continue
		}
		tgt, inner = s, i
		break
	}
	if tgt == nil {
		return
	}
	br.Target = tgt
	b.f.Branches[n] = br
	t := b.target(tgt)
	if !isLoop(tgt) && t.Label == "" {
		t.Label = b.label(tgt, "switch")
	}
	j := &jump{n, br, slices.Clone(b.open[inner+1:])}
	if b.jumps[tgt] == nil {
		b.targets = append(b.targets, tgt)
	}
	b.jumps[tgt] = append(b.jumps[tgt], j)
}

type jump struct {
	stmt   *ast.BranchStmt
	branch *Branch
	leaves []ast.Stmt
}

// labelJumps chooses how each continue of a loop with a post statement
// runs it, then labels the branches that Rust can't tell apart. All of a
// loop's continues repeat the post statement or none does: Rust refuses
// a branch without a label in a labeled block.
func (b *branchWalk) labelJumps() {
	for _, tgt := range b.targets {
		loop, ok := tgt.(*ast.ForStmt)
		if !ok || loop.Post == nil {
			continue
		}
		repeats := true
		for _, j := range b.jumps[tgt] {
			repeats = repeats && (j.stmt.Tok != token.CONTINUE || b.canRepeatPost(loop, j))
		}
		if repeats {
			continue
		}
		t := b.target(tgt)
		for _, j := range b.jumps[tgt] {
			if j.stmt.Tok != token.CONTINUE {
				continue
			}
			if t.BodyLabel == "" {
				// The loop's Go label with _body, or a new one.
				t.BodyLabel = b.label(tgt, "body")
				for _, l := range b.labels {
					if l.(*ast.LabeledStmt).Stmt == tgt {
						t.BodyLabel += "_body"
					}
				}
			}
			j.branch.Keyword, j.branch.Label = "break", t.BodyLabel
		}
	}
	for _, tgt := range b.targets {
		t := b.target(tgt)
		for _, j := range b.jumps[tgt] {
			if j.branch.Label != "" || isLoop(tgt) && t.BodyLabel == "" && !slices.ContainsFunc(j.leaves, b.isLoopOrLabeled) {
				continue
			}
			if t.Label == "" {
				t.Label = b.label(tgt, "loop")
			}
			j.branch.Label = t.Label
		}
	}
}

func (b *branchWalk) isLoopOrLabeled(s ast.Stmt) bool {
	return isLoop(s) || b.machines[s] != "" || b.target(s).Label != ""
}

// canRepeatPost reports a continue that can run its loop's post
// statement itself: i++, i-- or i += a constant, on a plain number that
// no other variable hides there.
func (b *branchWalk) canRepeatPost(loop *ast.ForStmt, j *jump) bool {
	var x ast.Expr
	switch post := loop.Post.(type) {
	case *ast.IncDecStmt:
		x = post.X
	case *ast.AssignStmt:
		if post.Tok != token.ADD_ASSIGN && post.Tok != token.SUB_ASSIGN || b.f.Types.Types[post.Rhs[0]].Value == nil {
			return false
		}
		x = post.Lhs[0]
	default:
		return false
	}
	id, ok := x.(*ast.Ident)
	if !ok {
		return false
	}
	v, ok := b.f.Types.Uses[id].(*types.Var)
	if !ok || b.f.ShapeOf(v) == Shared {
		return false
	}
	if number, ok := v.Type().Underlying().(*types.Basic); !ok || number.Info()&types.IsNumeric == 0 {
		return false
	}
	if init, ok := loop.Init.(*ast.AssignStmt); ok && init.Tok == token.DEFINE {
		for _, l := range init.Lhs {
			if declared, ok := b.f.Types.Defs[l.(*ast.Ident)].(*types.Var); ok && b.f.ShapeOf(declared) == Shared {
				return false
			}
		}
	}
	for _, s := range j.leaves {
		if r, ok := s.(*ast.RangeStmt); ok {
			if _, isFunc := f0(b.f.Types.TypeOf(r.X)); isFunc {
				return false
			}
		}
	}
	for s := v.Pkg().Scope().Innermost(j.stmt.Pos()); s != nil; s = s.Parent() {
		if o := s.Lookup(v.Name()); o != nil && (o == v || o.Pos() < j.stmt.Pos()) {
			return o == v
		}
	}
	return false
}

// f0 reports a function type: the range expression of a range over a
// function.
func f0(t types.Type) (*types.Signature, bool) {
	if t == nil {
		return nil, false
	}
	sig, ok := t.Underlying().(*types.Signature)
	return sig, ok
}

// TypeParamsOf is the type parameters a named type takes: for a type
// declared in a generic function, the function's, as gc's local types
// take them (main.pair[string] in Pairs[string], and two instances'
// types differ), then its own (main.T[int;string] for T[string] in
// F[int]). None for other types.
func TypeParamsOf(n *types.Named) []*types.TypeParam {
	own := list(n.Origin().TypeParams())
	obj := n.Obj()
	if obj.Pkg() == nil || obj.Parent() == nil || obj.Parent() == obj.Pkg().Scope() {
		return own
	}
	return append(localTypeParams(obj), own...)
}

func HasTypeParam(t types.Type) bool {
	switch t := types.Unalias(t).(type) {
	case *types.TypeParam:
		return true
	case *types.Pointer:
		return HasTypeParam(t.Elem())
	case *types.Slice:
		return HasTypeParam(t.Elem())
	case *types.Array:
		return HasTypeParam(t.Elem())
	case *types.Map:
		return HasTypeParam(t.Key()) || HasTypeParam(t.Elem())
	case *types.Chan:
		return HasTypeParam(t.Elem())
	case *types.Named:
		for i := 0; i < t.TypeArgs().Len(); i++ {
			if HasTypeParam(t.TypeArgs().At(i)) {
				return true
			}
		}
		if len(TypeParamsOf(t)) > t.TypeParams().Len() {
			// Declared in a generic function.
			return true
		}
	case *types.Struct:
		for i := 0; i < t.NumFields(); i++ {
			if HasTypeParam(t.Field(i).Type()) {
				return true
			}
		}
	case *types.Tuple:
		for i := 0; i < t.Len(); i++ {
			if HasTypeParam(t.At(i).Type()) {
				return true
			}
		}
	case *types.Signature:
		return HasTypeParam(t.Params()) || HasTypeParam(t.Results())
	case *types.Interface:
		for i := 0; i < t.NumMethods(); i++ {
			if HasTypeParam(t.Method(i).Type()) {
				return true
			}
		}
	}
	return false
}

func list(tps *types.TypeParamList) []*types.TypeParam {
	var out []*types.TypeParam
	for i := 0; i < tps.Len(); i++ {
		out = append(out, tps.At(i))
	}
	return out
}

// localTypeParams is the type parameters of the generic function whose
// body declares obj, a type; nil when the function is not generic.
func localTypeParams(obj *types.TypeName) []*types.TypeParam {
	// The function's scope is a file scope's child.
	pkgScope := obj.Pkg().Scope()
	s := obj.Parent()
	for s.Parent() != nil && s.Parent().Parent() != pkgScope {
		s = s.Parent()
	}
	// The function's type parameters are declared in its scope: most
	// functions have none, and need no search for their object.
	generic := false
	for _, name := range s.Names() {
		if tn, ok := s.Lookup(name).(*types.TypeName); ok {
			if _, ok := tn.Type().(*types.TypeParam); ok {
				generic = true
				break
			}
		}
	}
	if !generic {
		return nil
	}
	for _, name := range pkgScope.Names() {
		switch o := pkgScope.Lookup(name).(type) {
		case *types.Func:
			if o.Scope() == s {
				return list(o.Signature().TypeParams())
			}
		case *types.TypeName:
			if nt, ok := o.Type().(*types.Named); ok && !o.IsAlias() {
				for i := 0; i < nt.NumMethods(); i++ {
					if m := nt.Method(i); m.Scope() == s {
						return append(list(m.Signature().RecvTypeParams()), list(m.Signature().TypeParams())...)
					}
				}
			}
		}
	}
	return nil
}
