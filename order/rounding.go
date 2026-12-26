package order

import (
	"cmp"
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"maps"
	"math"
	"slices"

	"golang.org/x/tools/go/ast/astutil"

	"go2rust/rules"
)

type Place struct {
	Line, Column int
}

type Merged string

const (
	OnlyProduct  Merged = ""
	LeftProduct  Merged = "<"
	RightProduct Merged = ">"
)

var runtimeNumbers = types.NewPackage(rules.RuntimeNumbers, "num")

type fusedSum struct {
	op           token.Token
	productFirst bool
}

var fusedSums = map[fusedSum]string{
	{token.ADD, true}:  "arm_mul_add",
	{token.ADD, false}: "arm_add_mul",
	{token.SUB, true}:  "arm_mul_sub",
	{token.SUB, false}: "arm_sub_mul",
}

type product struct {
	x, y ast.Expr
}

type rounding struct {
	*pass
	fset   *token.FileSet
	places map[Place]Merged
	before map[ast.Stmt][]ast.Stmt
}

func RoundSumsOnce(fset *token.FileSet, info *types.Info, pkg *types.Package, file *ast.File, places map[Place]Merged) []Place {
	left := maps.Clone(places)
	for _, d := range file.Decls {
		if len(left) == 0 {
			break
		}
		r := &rounding{pass: newPass(info, pkg, nil, d), fset: fset, places: left, before: map[ast.Stmt][]ast.Stmt{}}
		r.sums(d)
	}
	return slices.SortedFunc(maps.Keys(left), Place.Compare)
}

func (r *rounding) sums(d ast.Decl) {
	astutil.Apply(d, nil, func(c *astutil.Cursor) bool {
		switch n := c.Node().(type) {
		case *ast.BinaryExpr:
			if n.Op == token.MUL {
				if call := r.complexProduct(n); call != nil {
					c.Replace(call)
				}
			}
			if n.Op == token.ADD || n.Op == token.SUB {
				if call := r.sum(d, n.OpPos, n.Op, n.X, n.Y); call != nil {
					c.Replace(call)
				}
			}
		case *ast.AssignStmt:
			op := map[token.Token]token.Token{token.ADD_ASSIGN: token.ADD, token.SUB_ASSIGN: token.SUB}[n.Tok]
			if op != token.ILLEGAL && readsAlike(n.Lhs[0]) {
				if call := r.sum(d, n.TokPos, op, n.Lhs[0], n.Rhs[0]); call != nil {
					n.Tok, n.Rhs[0] = token.ASSIGN, call
				}
			}
		}
		return true
	})
	ast.Inspect(d, func(n ast.Node) bool {
		if list := statements(n); list != nil {
			var with []ast.Stmt
			for _, s := range *list {
				with = append(append(with, r.before[s]...), s)
			}
			*list = with
		}
		return true
	})
}

func statements(n ast.Node) *[]ast.Stmt {
	switch n := n.(type) {
	case *ast.BlockStmt:
		return &n.List
	case *ast.CaseClause:
		return &n.Body
	case *ast.CommClause:
		return &n.Body
	}
	return nil
}

func readsAlike(place ast.Expr) bool {
	switch x := place.(type) {
	case *ast.Ident:
		return true
	case *ast.ParenExpr:
		return readsAlike(x.X)
	case *ast.SelectorExpr:
		return readsAlike(x.X)
	case *ast.StarExpr:
		return readsAlike(x.X)
	case *ast.IndexExpr:
		_, literal := x.Index.(*ast.BasicLit)
		return readsAlike(x.X) && (literal || readsAlike(x.Index))
	}
	return false
}

func (r *rounding) complexProduct(x *ast.BinaryExpr) ast.Expr {
	position := r.fset.PositionFor(x.OpPos, false)
	at := Place{position.Line, position.Column}
	t, ok := types.Unalias(r.info.TypeOf(x)).(*types.Basic)
	merged, listed := r.places[at]
	if !listed || !ok || t.Kind() != types.Complex64 && (t.Kind() != types.Complex128 || merged != RightProduct) {
		return nil
	}
	delete(r.places, at)
	if t.Kind() == types.Complex64 {
		return nil
	}
	return r.runtimeCall("arm_complex_product", t, x.Pos(), x.End(), x.X, x.Y)
}

func (r *rounding) sum(d ast.Decl, pos token.Pos, op token.Token, x, y ast.Expr) ast.Expr {
	position := r.fset.PositionFor(pos, false)
	at := Place{position.Line, position.Column}
	merged, listed := r.places[at]
	if !listed {
		return nil
	}
	t := r.info.TypeOf(x)
	if r.info.Types[x].Value != nil {
		t = r.info.TypeOf(y)
	}
	basic, ok := types.Unalias(t).(*types.Basic)
	if !ok || basic.Kind() != types.Float32 && basic.Kind() != types.Float64 {
		return nil
	}
	left, onLeft := r.product(d, x, pos)
	right, onRight := r.product(d, y, pos)
	if onLeft && onRight && op == token.ADD {
		onLeft, onRight = merged == LeftProduct, merged == RightProduct
	}
	var call ast.Expr
	switch {
	case onRight:
		call = r.runtimeCall(fusedSums[fusedSum{op, false}], basic, x.Pos(), y.End(), x, right.x, right.y)
	case onLeft:
		call = r.runtimeCall(fusedSums[fusedSum{op, true}], basic, x.Pos(), y.End(), left.x, left.y, y)
	default:
		return nil
	}
	delete(r.places, at)
	return call
}

func (r *rounding) runtimeCall(name string, t types.Type, pos, end token.Pos, args ...ast.Expr) ast.Expr {
	var params []*types.Var
	for range args {
		params = append(params, types.NewParam(token.NoPos, runtimeNumbers, "", t))
	}
	result := types.NewTuple(types.NewParam(token.NoPos, runtimeNumbers, "", t))
	f := types.NewFunc(token.NoPos, runtimeNumbers, name, types.NewSignatureType(nil, nil, nil, types.NewTuple(params...), result, false))
	fun := &ast.Ident{NamePos: pos, Name: f.Name()}
	r.info.Uses[fun] = f
	r.info.Types[fun] = value(f.Type())
	call := &ast.CallExpr{Fun: fun, Lparen: pos, Args: args, Rparen: end - 1}
	r.info.Types[call] = value(t)
	return call
}

func (r *rounding) product(d ast.Decl, x ast.Expr, sum token.Pos) (product, bool) {
	if r.info.Types[x].Value != nil {
		return product{}, false
	}
	switch x := x.(type) {
	case *ast.ParenExpr:
		return r.product(d, x.X, sum)
	case *ast.UnaryExpr:
		m, ok := r.product(d, x.X, sum)
		if !ok || x.Op != token.SUB {
			return product{}, false
		}
		return product{r.negative(m.x), m.y}, true
	case *ast.BinaryExpr:
		if inverse, ok := r.exactInverse(x); ok {
			return product{x.X, inverse}, true
		}
		return product{x.X, x.Y}, x.Op == token.MUL
	case *ast.Ident:
		if v, ok := r.info.Uses[x].(*types.Var); ok {
			return r.assignedProduct(d, v, sum)
		}
	}
	return product{}, false
}

func (r *rounding) negative(x ast.Expr) ast.Expr {
	t := r.info.TypeOf(x)
	inner := r.info.Types[x]
	paren := &ast.ParenExpr{Lparen: x.Pos(), X: x, Rparen: x.End()}
	r.info.Types[paren] = inner
	minus := &ast.UnaryExpr{OpPos: x.Pos(), Op: token.SUB, X: paren}
	tv := value(t)
	if inner.Value != nil {
		tv = inner
		tv.Value = constant.UnaryOp(token.SUB, inner.Value, 0)
	}
	r.info.Types[minus] = tv
	return minus
}

func (r *rounding) assignedProduct(d ast.Decl, v *types.Var, sum token.Pos) (product, bool) {
	if len(r.gotos) > 0 || r.captured[v] || r.addressed(d, v) {
		return product{}, false
	}
	var last ast.Stmt
	var changes []ast.Stmt
	ast.Inspect(d, func(n ast.Node) bool {
		if s, ok := n.(ast.Stmt); ok && r.assigns(s, v) {
			changes = append(changes, s)
			_, assignment := s.(*ast.AssignStmt)
			after := assignment && s.End() > sum
			if s.Pos() < sum && !after && (last == nil || s.Pos() > last.Pos()) {
				last = s
			}
		}
		return true
	})
	assign, ok := last.(*ast.AssignStmt)
	if !ok || assign.End() > sum || !r.reaches(d, assign, sum, changes) {
		return product{}, false
	}
	i := slices.IndexFunc(assign.Lhs, func(x ast.Expr) bool { return r.variable(x) == v })
	if len(assign.Lhs) != len(assign.Rhs) || len(assign.Lhs) > 1 && !r.quiet(assign.Rhs) {
		return product{}, false
	}
	if assign.Tok == token.MUL_ASSIGN {
		m := product{r.use(v), assign.Rhs[0]}
		whole := &ast.BinaryExpr{X: m.x, OpPos: assign.TokPos, Op: token.MUL, Y: &ast.ParenExpr{Lparen: m.y.Pos(), X: m.y, Rparen: m.y.End()}}
		r.info.Types[whole.Y] = r.info.Types[m.y]
		r.info.Types[whole] = value(v.Type())
		assign.Tok, assign.Rhs[0] = token.ASSIGN, whole
	}
	if assign.Tok != token.ASSIGN && assign.Tok != token.DEFINE {
		return product{}, false
	}
	return r.keptFactors(d, assign, sum, &assign.Rhs[i])
}

func (r *rounding) keptFactors(d ast.Decl, assign *ast.AssignStmt, sum token.Pos, x *ast.Expr) (product, bool) {
	if r.info.Types[*x].Value != nil {
		return product{}, false
	}
	switch e := (*x).(type) {
	case *ast.ParenExpr:
		return r.keptFactors(d, assign, sum, &e.X)
	case *ast.UnaryExpr:
		m, ok := r.keptFactors(d, assign, sum, &e.X)
		if !ok || e.Op != token.SUB {
			return product{}, false
		}
		return product{r.negative(m.x), m.y}, true
	case *ast.BinaryExpr:
		if inverse, ok := r.exactInverse(e); ok {
			return product{r.kept(d, assign, sum, &e.X), inverse}, true
		}
		if e.Op != token.MUL {
			return product{}, false
		}
		return product{r.kept(d, assign, sum, &e.X), r.kept(d, assign, sum, &e.Y)}, true
	}
	return product{}, false
}

func (r *rounding) kept(d ast.Decl, assign *ast.AssignStmt, sum token.Pos, x *ast.Expr) ast.Expr {
	if r.info.Types[*x].Value != nil {
		return *x
	}
	if v := r.variable(ast.Unparen(*x)); v != nil && r.unchanging(d, v) {
		return r.use(v)
	}
	v := r.newVar((*x).Pos(), "factor", r.info.TypeOf(*x))
	keep := &ast.AssignStmt{Lhs: []ast.Expr{r.def(v)}, TokPos: (*x).Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{*x}}
	if loop := loopLeft(d, assign, sum); loop != nil {
		keep.Lhs[0], keep.Tok = r.use(v), token.ASSIGN
		r.before[loop] = append(r.before[loop], &ast.AssignStmt{Lhs: []ast.Expr{r.def(v)}, TokPos: loop.Pos(), Tok: token.DEFINE, Rhs: []ast.Expr{r.number(loop.Pos(), constant.MakeInt64(0), v.Type())}})
	}
	at := ast.Stmt(assign)
	if owner := opened(d, assign, sum); owner != nil {
		at = owner
	}
	r.before[at] = append(r.before[at], keep)
	*x = r.use(v)
	return r.use(v)
}

func (r *rounding) unchanging(d ast.Decl, v *types.Var) bool {
	if v.Parent() == r.pkg.Scope() || v.Pkg() != r.pkg || r.captured[v] || r.addressed(d, v) {
		return false
	}
	changes := 0
	ast.Inspect(d, func(n ast.Node) bool {
		if s, ok := n.(ast.Stmt); ok && r.assigns(s, v) {
			if assign, ok := s.(*ast.AssignStmt); !ok || assign.Tok != token.DEFINE {
				changes++
			}
		}
		return true
	})
	return changes == 0
}

func (r *rounding) variable(x ast.Expr) *types.Var {
	id, ok := x.(*ast.Ident)
	if !ok {
		return nil
	}
	v, _ := r.info.ObjectOf(id).(*types.Var)
	return v
}

func (r *rounding) assigns(s ast.Stmt, v *types.Var) bool {
	is := func(x ast.Expr) bool { return x != nil && r.variable(ast.Unparen(x)) == v }
	switch s := s.(type) {
	case *ast.AssignStmt:
		return slices.ContainsFunc(s.Lhs, is)
	case *ast.IncDecStmt:
		return is(s.X)
	case *ast.RangeStmt:
		return is(s.Key) || is(s.Value)
	case *ast.DeclStmt:
		found := false
		ast.Inspect(s, func(n ast.Node) bool {
			if id, ok := n.(*ast.Ident); ok && r.info.Defs[id] == v {
				found = true
			}
			return true
		})
		return found
	}
	return false
}

func (r *rounding) addressed(d ast.Decl, v *types.Var) bool {
	found := false
	ast.Inspect(d, func(n ast.Node) bool {
		if u, ok := n.(*ast.UnaryExpr); ok && u.Op == token.AND && r.variable(ast.Unparen(u.X)) == v {
			found = true
		}
		return true
	})
	return found
}

func (r *rounding) quiet(xs []ast.Expr) bool {
	quiet := true
	for _, x := range xs {
		ast.Inspect(x, func(n ast.Node) bool {
			switch n := n.(type) {
			case *ast.CallExpr:
				quiet = quiet && r.isType(n.Fun)
			case *ast.IndexExpr, *ast.StarExpr, *ast.SelectorExpr, *ast.FuncLit:
				quiet = false
			}
			return true
		})
	}
	return quiet
}

func (r *rounding) reaches(d ast.Decl, assign *ast.AssignStmt, sum token.Pos, changes []ast.Stmt) bool {
	if !listed(d, assign, sum) && loopLeft(d, assign, sum) == nil && opened(d, assign, sum) == nil {
		return false
	}
	again := false
	ast.Inspect(d, func(n ast.Node) bool {
		switch n.(type) {
		case *ast.ForStmt, *ast.RangeStmt, *ast.FuncLit:
			if n.Pos() <= sum && sum < n.End() && !(n.Pos() <= assign.Pos() && assign.Pos() < n.End()) {
				again = again || slices.ContainsFunc(changes, func(s ast.Stmt) bool { return n.Pos() <= s.Pos() && s.Pos() < n.End() })
			}
		}
		return true
	})
	return !again
}

func listed(d ast.Decl, s ast.Stmt, sum token.Pos) bool {
	found := false
	ast.Inspect(d, func(n ast.Node) bool {
		if list := statements(n); list != nil && slices.Contains(*list, s) {
			found = n.Pos() <= sum && sum < n.End()
		}
		return true
	})
	return found
}

func loopLeft(d ast.Decl, assign ast.Stmt, sum token.Pos) *ast.ForStmt {
	var left *ast.ForStmt
	ast.Inspect(d, func(n ast.Node) bool {
		loop, ok := n.(*ast.ForStmt)
		if !ok || loop.Cond != nil || loop.End() > sum || !listed(d, loop, sum) {
			return true
		}
		i := slices.Index(loop.Body.List, assign)
		if i >= 0 && !slices.ContainsFunc(loop.Body.List[:i], leaves) {
			left = loop
		}
		return true
	})
	return left
}

func opened(d ast.Decl, assign ast.Stmt, sum token.Pos) *ast.IfStmt {
	var owner *ast.IfStmt
	ast.Inspect(d, func(n ast.Node) bool {
		if s, ok := n.(*ast.IfStmt); ok && s.Init == assign && sum < s.End() && listed(d, s, sum) {
			owner = s
		}
		return true
	})
	return owner
}

func leaves(s ast.Stmt) bool {
	found := false
	ast.Inspect(s, func(n ast.Node) bool {
		if _, ok := n.(*ast.BranchStmt); ok {
			found = true
		}
		return true
	})
	return found
}

func (r *rounding) exactInverse(x *ast.BinaryExpr) (ast.Expr, bool) {
	by := r.info.Types[x.Y].Value
	if x.Op != token.QUO || by == nil {
		return nil, false
	}
	f, exact := constant.Float64Val(constant.ToFloat(by))
	fraction, _ := math.Frexp(f)
	if !exact || math.Abs(fraction) != 0.5 {
		return nil, false
	}
	return r.number(x.Y.Pos(), constant.BinaryOp(constant.MakeInt64(1), token.QUO, constant.ToFloat(by)), r.info.TypeOf(x)), true
}

func (r *rounding) number(pos token.Pos, v constant.Value, t types.Type) ast.Expr {
	lit := &ast.BasicLit{ValuePos: pos, Kind: token.FLOAT, Value: v.ExactString()}
	tv := mode("constant", t)
	tv.Value = v
	r.info.Types[lit] = tv
	return lit
}

func (at Place) Compare(b Place) int {
	return cmp.Or(at.Line-b.Line, at.Column-b.Column)
}

func (at Place) String() string {
	return fmt.Sprintf("%d:%d", at.Line, at.Column)
}
