package plain

import (
	"go/ast"
	"go/constant"
	"go/types"
)

func duration(t types.Type) bool {
	n, ok := types.Unalias(t).(*types.Named)
	return ok && n.Obj().Pkg() != nil && n.Obj().Pkg().Path() == "time" && n.Obj().Name() == "Duration"
}

func (e *writer) sleep(c *ast.CallExpr) string {
	x := c.Args[0]
	k := e.TypesInfo.Types[x].Value
	switch {
	case k != nil && constant.Sign(k) <= 0:
		return ""
	case e.durations:
		return e.sleeper() + "(" + e.expr(x).code + ")"
	case k != nil:
		nanos, _ := constant.Int64Val(k)
		return e.sleeper() + "(" + e.wait(nanos) + ")"
	}
	nanos := e.expr(x).method("max", "0").cast("u64")
	return e.sleeper() + "(std::time::Duration::from_nanos(" + nanos.code + "))"
}

func (e *writer) sleeper() string {
	if len(e.goroutines) > 0 {
		return e.library("thread") + "::sleep"
	}
	e.sleeps = true
	return "sleep"
}
