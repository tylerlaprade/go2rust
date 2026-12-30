package plain

import (
	"fmt"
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
	var delay string
	if k := e.TypesInfo.Types[x].Value; k != nil {
		n, _ := constant.Int64Val(k)
		if n <= 0 {
			return ""
		}
		unit, scale := "nanos", int64(1)
		switch {
		case n%1_000_000_000 == 0:
			unit, scale = "secs", 1_000_000_000
		case n%1_000_000 == 0:
			unit, scale = "millis", 1_000_000
		case n%1000 == 0:
			unit, scale = "micros", 1000
		}
		delay = fmt.Sprintf("from_%s(%d)", unit, n/scale)
	} else {
		e.helpers["sleep_nanos"] = `
pub(super) fn sleep_nanos(nanos:i64) {
    if nanos>0 {
        std::thread::sleep(std::time::Duration::from_nanos(nanos as u64));
    }
}
`
		return "sleep_nanos(" + e.expr(x) + ")"
	}
	return "std::thread::sleep(std::time::Duration::" + delay + ")"
}
