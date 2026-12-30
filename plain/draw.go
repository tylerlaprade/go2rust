package plain

import (
	"go/ast"
	"go/token"
	"go/types"
)

func (e *writer) draw(c *ast.CallExpr) string {
	e.helpers["draw"] = draw
	return "draw(" + e.expr(c.Args[0]) + ")"
}

const draw = `
fn draw(bound: isize) -> isize {
    use std::hash::{BuildHasher, RandomState};
    thread_local! {
        static SEQUENCE: (RandomState, std::cell::Cell<u64>) = Default::default();
    }
    assert!(bound > 0);
    let size = bound as u64;
    let skip = size.wrapping_neg() % size;
    loop {
        let n = SEQUENCE.with(|(state, counter)| {
            let i = counter.get();
            counter.set(i.wrapping_add(1));
            state.hash_one(i)
        });
        if n >= skip { return (n % size) as isize; }
    }
}
`

const entries = `
fn entries<K,V>(table: &HashMap<K,V>) -> impl Iterator<Item = (&K,&V)> {
    let n = table.len();
    let start = if n == 0 { 0 } else { draw(n as isize) as usize };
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
			switch e.functionName(v) {
			case "fmt.Print", "fmt.Println", "fmt.Printf":
			default:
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
