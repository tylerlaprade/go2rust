package plain

import (
	"go/ast"
)

func (j *judge) checkSecureDraw(c *ast.CallExpr) {
	set, branch := j.checkedFirst(c)
	if set == nil || len(c.Args) != 2 {
		j.no(c, "a random integer needs an immediate error check")
		return
	}
	reader, ok := c.Args[0].(*ast.SelectorExpr)
	if !ok || j.TypesInfo.Uses[reader.Sel] == nil || libraryName(j.TypesInfo.Uses[reader.Sel]) != "crypto/rand.Reader" || j.TypesInfo.Selections[reader] != nil {
		j.no(c, "the random source is not crypto/rand.Reader")
		return
	}
	if bound, ok := c.Args[1].(*ast.CallExpr); ok && j.functionName(bound) == "math/big.NewInt" {
		j.randomBound(bound)
	}
	if !j.handles[c.Args[1]] {
		j.no(c, "the random limit is not made with big.NewInt")
		return
	}
	failed, ok := branch.test.Body.List[0].(*ast.ExprStmt)
	if !ok || len(branch.test.Body.List) != 1 || j.builtin(failed.X) != "panic" {
		j.no(branch.test, "a failure of the random source must stop the program")
		return
	}
	j.boxes.errors[branch.err] = true
	j.reads[set] = branch
	j.handles[c], j.handles[reader], j.handles[reader.Sel], j.handles[set.Lhs[0]] = true, true, true, true
	for _, id := range j.reader.uses[branch.value] {
		sel, ok := j.parents[id].(*ast.SelectorExpr)
		call, called := j.parents[sel].(*ast.CallExpr)
		if !ok || sel.X != id || !called || call.Fun != sel || j.functionName(call) != "math/big.Int.Int64" {
			j.no(id, "a random integer is used other than through Int64")
			continue
		}
		j.fileMethod(call)
	}
}

func (j *judge) randomBound(c *ast.CallExpr) {
	if len(c.Args) != 1 {
		return
	}
	if _, ok := c.Fun.(*ast.SelectorExpr); !ok {
		return
	}
	if v := j.newLocal(c); v != nil {
		for _, id := range j.reader.uses[v] {
			call, ok := j.parents[id].(*ast.CallExpr)
			if !ok || j.functionName(call) != "crypto/rand.Int" || len(call.Args) != 2 || call.Args[1] != id {
				return
			}
		}
		for _, id := range j.reader.uses[v] {
			j.handles[id] = true
		}
		j.handles[j.parents[c].(*ast.AssignStmt).Lhs[0]] = true
	} else if call, ok := j.parents[c].(*ast.CallExpr); !ok || j.functionName(call) != "crypto/rand.Int" || len(call.Args) != 2 || call.Args[1] != c {
		return
	}
	j.fileMethod(c)
}

func (e *writer) secureDraw(c *ast.CallExpr) string {
	e.secureRandom = true
	e.helpers["random_below"] = randomBelow
	limit := c.Args[1]
	if bound, ok := limit.(*ast.CallExpr); ok {
		limit = bound.Args[0]
	}
	return "random_below(" + e.expr(limit).code + ")"
}

func (e *writer) drawValue(c *ast.CallExpr) string {
	return e.expr(c.Fun.(*ast.SelectorExpr).X).code
}

const randomBelow = `
pub(super) fn random_below(limit: i64) -> Result<i64, getrandom::Error> {
    assert!(limit > 0);
    if limit == 1 {
        return Ok(0);
    }
    let mask = (limit as u64).next_power_of_two() - 1;
    loop {
        let value = getrandom::u64()? & mask;
        if value < limit as u64 {
            return Ok(value as i64);
        }
    }
}
`
