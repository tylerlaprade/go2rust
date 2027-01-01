package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"go/version"
)

func (e *writer) draw(c *ast.CallExpr) string {
	e.random = true
	return "fastrand::isize(0.." + e.expr(c.Args[0]) + ")"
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

func (j *judge) unusedGenerator(c *ast.CallExpr) {
	if _, unused := j.parents[c].(*ast.ExprStmt); !unused || j.functionName(c.Args[0]) != "math/rand.NewSource" {
		return
	}
	j.seedsFromClock(c, c.Args[0].(*ast.CallExpr).Args[0])
}

func (j *judge) seedsSharedNumbers(c *ast.CallExpr) {
	if v := j.Types.GoVersion(); v == "" || version.Compare(v, "go1.24") >= 0 {
		j.no(c, "rand.Seed does nothing from Go 1.24 on")
	} else if !j.seedsFromClock(c, c.Args[0]) {
		j.no(c, "the random numbers after this seed are always the same in Go")
	}
}

func (j *judge) seedsFromClock(c *ast.CallExpr, seed ast.Expr) bool {
	if _, _, ok := j.clockSeed(seed); !ok {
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
	case "time.Unix":
		return "as_secs()", "", true
	case "time.UnixNano":
		return "as_nanos()", " as u64", true
	}
	return "", "", false
}

func (e *writer) newGenerator(c *ast.CallExpr) string {
	return "fastrand::Rng::with_seed(" + e.clockReading(c.Args[0].(*ast.CallExpr).Args[0]) + ")"
}

func (e *writer) seedNumbers(c *ast.CallExpr) string {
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
