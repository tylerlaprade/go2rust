package plain

import (
	"go/ast"
	"go/types"
	"slices"
	"strings"
)

func (j *judge) defers(d *ast.DeferStmt) {
	if j.handles[d] {
		return
	}
	block, ok := j.parents[d].(*ast.BlockStmt)
	if !ok || !j.functionBody(block) {
		j.no(d, "the deferred call may not be made exactly once")
		return
	}
	switch j.functionName(d.Call) {
	case "os.Remove":
	case "bufio.Writer.Flush":
		j.flushes[j.object(d.Call.Fun.(*ast.SelectorExpr).X)] = true
	case "fmt.Print", "fmt.Println", "fmt.Printf":
		for _, x := range d.Call.Args {
			if !j.keepsForLater(x) {
				j.no(x, "the deferred call needs this value as it is now")
			}
		}
	case "fmt.Fprint", "fmt.Fprintln", "fmt.Fprintf":
		j.no(d, "Rust reports a panic on standard error before the deferred calls run")
	default:
		j.no(d, "the deferred call may panic, and Rust ends at once when one panics during another")
	}
}

func (j *judge) keepsForLater(x ast.Expr) bool {
	if j.TypesInfo.Types[x].Value != nil {
		return true
	}
	v, ok := j.object(x).(*types.Var)
	return ok && v.Parent() != j.Types.Scope() && is(v.Type(), types.IsString|types.IsNumeric|types.IsBoolean) && !j.byteValue(x)
}

func (e *writer) deferred(d *ast.DeferStmt) string {
	if e.handles[d] || e.locks.covered[d] {
		return ""
	}
	e.helpers["defer"] = deferCall
	var call string
	var kept []string
	moves := ""
	for _, x := range d.Call.Args {
		if e.TypesInfo.Types[x].Value == nil {
			moves = "move "
		}
	}
	if e.functionName(d.Call) == "os.Remove" {
		e.helpers["remove"] = removeFile
		path := d.Call.Args[0]
		name := e.expr(path).code
		if moves != "" {
			saved := e.temp("path", "saved_path", "file_name")
			kept = append(kept, "let "+saved+" = "+e.value(path).code+";\n")
			name = "&" + saved
		}
		call = "{ remove(" + name + "); }"
	} else {
		for _, x := range d.Call.Args {
			if e.TypesInfo.Types[x].Value == nil && is(e.typ(x), types.IsString) && e.holding(x).form == itself {
				kept = append(kept, "let "+e.expr(x).code+" = "+e.value(x).code+";\n")
			}
		}
		slices.Sort(kept)
		kept = slices.Compact(kept)
		call = strings.TrimSuffix(strings.TrimSpace(e.expr(d.Call).code), ";")
		if call == "" || strings.Contains(call, ";\n") {
			call = "{\n" + call + "\n}"
		}
	}
	call = moves + "|| " + call
	if len(kept) > 0 {
		call = "{\n" + strings.Join(kept, "") + call + "\n}"
	}
	guard := e.temp("_guard", "_deferred")
	return "let " + guard + " = defer(" + call + ");\n"
}

const deferCall = `
pub(super) fn defer<F: FnMut()>(call: F) -> Deferred<F> {
    Deferred(call)
}

pub(super) struct Deferred<F: FnMut()>(F);

impl<F: FnMut()> Drop for Deferred<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}
`
