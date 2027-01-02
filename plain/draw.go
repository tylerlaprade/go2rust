package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"go/version"
	"slices"
)

func (e *writer) draw(c *ast.CallExpr) string {
	e.random = true
	below := atom("0").span(e.expr(c.Args[0]), "..").code
	if generator := e.drawnFrom(c); generator != nil {
		return e.expr(generator).method("isize", below).code
	}
	return "fastrand::isize(" + below + ")"
}

func (e *writer) drawFraction(*ast.CallExpr) string {
	e.random = true
	e.helpers["random_f32"] = randomFraction
	return "random_f32()"
}

const randomFraction = `
pub(super) fn random_f32() -> f32 {
    loop {
        let fraction = (fastrand::u64(..1 << 63) as f64 / (1_u64 << 63) as f64) as f32;
        if fraction < 1.0 {
            return fraction;
        }
    }
}
`

func (j *judge) drawnFrom(c *ast.CallExpr) ast.Expr {
	if method, ok := ast.Unparen(c.Fun).(*ast.SelectorExpr); ok && j.generators[j.object(method.X)] {
		return method.X
	}
	return nil
}

func (j *judge) generator(c *ast.CallExpr) {
	_, unused := j.parents[c].(*ast.ExprStmt)
	v := j.newLocal(c)
	if v == nil && !unused {
		j.no(c, "a random generator needs its own local variable")
		return
	}
	if j.functionName(c.Args[0]) != "math/rand.NewSource" {
		j.no(c, "a random generator's source is made somewhere else")
		return
	}
	if !j.seedsFromClock(c, c.Args[0].(*ast.CallExpr).Args[0]) || unused {
		return
	}
	j.generators[v] = true
	for id, used := range j.TypesInfo.Uses {
		if used == v {
			j.drawsOnly(id, v, j.running(c))
		}
	}
}

func (j *judge) drawsOnly(id *ast.Ident, generator types.Object, made ast.Node) {
	method, ok := j.parents[id].(*ast.SelectorExpr)
	var c *ast.CallExpr
	if ok {
		c, ok = j.parents[method].(*ast.CallExpr)
	}
	switch {
	case !ok || c.Fun != method:
		j.no(id, "a random generator is used other than by calling a method on it")
	case j.functionName(c) != "math/rand.Rand.Intn":
		j.no(id, "no rule covers "+method.Sel.Name+" of a random generator")
	case j.running(id) != made:
		j.no(id, "a closure draws from a random generator")
	case j.inPlace(c.Args[0], generator) > 0:
		j.no(id, "a random generator is used inside its own call")
	default:
		j.fileMethod(c)
	}
}

func (j *judge) running(n ast.Node) ast.Node {
	at := j.enclosing(n)
	for {
		lit, ok := at.(*ast.FuncLit)
		if !ok || !j.calledAtOnce(lit) {
			return at
		}
		at = j.enclosing(j.parents[lit])
	}
}

func (j *judge) ignoresSeeds() bool {
	v := j.Types.GoVersion()
	return v != "" && version.Compare(v, "go1.24") >= 0
}

func (j *judge) seeds(c *ast.CallExpr) {
	if !j.ignoresSeeds() {
		j.seedsFromClock(c, c.Args[0])
		return
	}
	if !j.goesUnnoticed(c.Args[0]) {
		j.no(c, "working out an unused seed could do something else")
		return
	}
	j.leftOut = append(j.leftOut, Refusal{Position: j.Fset.PositionFor(c.Pos(), false), Reason: "rand.Seed does nothing from Go 1.24 on"})
	for n := range ast.Preorder(c) {
		j.handles[n] = true
	}
}

func (j *judge) goesUnnoticed(x ast.Expr) bool {
	if j.TypesInfo.Types[x].Value != nil {
		return true
	}
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		return is(j.TypesInfo.TypeOf(v), types.IsNumeric)
	case *ast.BinaryExpr:
		return slices.Contains([]token.Token{token.ADD, token.SUB, token.MUL}, v.Op) && j.goesUnnoticed(v.X) && j.goesUnnoticed(v.Y)
	case *ast.CallExpr:
		if j.TypesInfo.Types[v.Fun].IsType() {
			return j.goesUnnoticed(v.Args[0])
		}
		switch j.functionName(v) {
		case "time.Now", "os.Getpid":
			return true
		case "time.Time.Unix", "time.Time.UnixNano", "time.Time.UnixMilli", "time.Time.UnixMicro", "time.Time.Nanosecond":
			read, ok := v.Fun.(*ast.SelectorExpr)
			return ok && j.functionName(ast.Unparen(read.X)) == "time.Now"
		}
	}
	return false
}

func (j *judge) seedsFromClock(c *ast.CallExpr, seed ast.Expr) bool {
	if j.TypesInfo.Types[seed].Value != nil {
		j.no(c, "a fixed seed has no rule")
		return false
	}
	if _, _, ok := j.clockSeed(seed); !ok {
		j.no(c, "a seed needs to be the clock in seconds or nanoseconds")
		return false
	}
	for n := range ast.Preorder(c) {
		j.handles[n] = true
	}
	return true
}

func (j *judge) clockSeed(x ast.Expr) (unit, suffix string, ok bool) {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	if !ok {
		return "", "", false
	}
	read, ok := c.Fun.(*ast.SelectorExpr)
	if !ok || j.functionName(ast.Unparen(read.X)) != "time.Now" {
		return "", "", false
	}
	switch j.functionName(c) {
	case "time.Time.Unix":
		return "as_secs()", "", true
	case "time.Time.UnixNano":
		return "as_nanos()", " as u64", true
	}
	return "", "", false
}

func (e *writer) newGenerator(c *ast.CallExpr) string {
	return "fastrand::Rng::with_seed(" + e.clockReading(c.Args[0].(*ast.CallExpr).Args[0]) + ")"
}

func (e *writer) seedNumbers(c *ast.CallExpr) string {
	if e.ignoresSeeds() {
		return ""
	}
	return "fastrand::seed(" + e.clockReading(c.Args[0]) + ")"
}

func (e *writer) clockReading(seed ast.Expr) string {
	e.random, e.clock = true, true
	unit, suffix, _ := e.clockSeed(seed)
	return "UNIX_EPOCH.elapsed().unwrap_or_default()." + unit + suffix
}

const entries = `
pub(super) fn entries<K,V>(table: &HashMap<K,V>) -> impl Iterator<Item = (&K,&V)> {
    let n = table.len();
    let start = if n == 0 { 0 } else { fastrand::usize(0..n) };
    table.iter().cycle().skip(start).take(n)
}
`

func (e *writer) picksEntry(loop *ast.RangeStmt) bool {
	for n := range ast.Preorder(loop.Body) {
		if e.changesInOrder(loop, n) {
			return true
		}
		if e.changesOnly(loop, n) {
			continue
		}
		switch v := n.(type) {
		case *ast.AssignStmt:
			if !e.collects(loop, v) {
				return true
			}
		case *ast.IncDecStmt:
			if e.object(v.X) == nil {
				return true
			}
		case *ast.ReturnStmt:
			return true
		case *ast.CallExpr:
			if e.TypesInfo.Types[v.Fun].IsType() || e.builtin(v) == "append" || e.builtin(v) == "len" {
				continue
			}
			if !e.printsText(v) {
				return true
			}
		case *ast.BranchStmt:
			if branch := e.Branches[v]; branch != nil && branch.Target != nil {
				if branch.Target.Pos() < loop.Pos() || branch.Target == loop && v.Tok == token.BREAK {
					return true
				}
			}
		}
	}
	return false
}

func (e *writer) collects(loop *ast.RangeStmt, s *ast.AssignStmt) bool {
	if len(s.Lhs) != 1 || len(s.Rhs) != 1 {
		return false
	}
	to, x := s.Lhs[0], s.Rhs[0]
	if at, ok := to.(*ast.IndexExpr); ok {
		return e.isMap(at.X) && e.object(at.X) != e.object(loop.X) && e.object(at.Index) != nil && e.object(at.Index) == e.object(loop.Key)
	}
	dst := e.object(to)
	if dst == nil {
		return true
	}
	if loop.Pos() <= dst.Pos() && dst.Pos() < loop.End() {
		return true
	}
	if s.Tok == token.ADD_ASSIGN && is(dst.Type(), types.IsInteger) || e.builtin(x) == "append" {
		return true
	}
	if sum, ok := x.(*ast.BinaryExpr); ok && sum.Op == token.ADD && is(dst.Type(), types.IsInteger) {
		return e.object(sum.X) == dst || e.object(sum.Y) == dst
	}
	block, ok := e.parents[s].(*ast.BlockStmt)
	if !ok {
		return false
	}
	branch, ok := e.parents[block].(*ast.IfStmt)
	if !ok || branch.Body != block || e.object(x) == nil {
		return false
	}
	cond, ok := branch.Cond.(*ast.BinaryExpr)
	if !ok {
		return false
	}
	switch cond.Op {
	case token.LSS, token.GTR, token.LEQ, token.GEQ:
		a, b := e.object(cond.X), e.object(cond.Y)
		return a == dst && b == e.object(x) || b == dst && a == e.object(x)
	}
	return false
}
