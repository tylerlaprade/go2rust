package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (j *judge) typedInput(c *ast.CallExpr) bool {
	name := j.functionName(c)
	return name == "fmt.Scan" || name == "fmt.Scanln"
}

func scannable(t types.Type) bool {
	b, ok := types.Unalias(t).(*types.Basic)
	return ok && b.Kind() != types.Uintptr && b.Info()&(types.IsInteger|types.IsFloat|types.IsBoolean|types.IsString) != 0
}

func (j *judge) scanAddress(x *ast.UnaryExpr) bool {
	c, ok := j.parents[x].(*ast.CallExpr)
	if !ok || x.Op != token.AND || !j.typedInput(c) {
		return false
	}
	v, ok := j.object(x.X).(*types.Var)
	return ok && v.Parent() != j.Types.Scope() && scannable(v.Type())
}

func (j *judge) checkScan(c *ast.CallExpr) {
	filled := map[types.Object]bool{}
	for _, arg := range c.Args {
		x, ok := arg.(*ast.UnaryExpr)
		if !ok || !j.scanAddress(x) || j.owners[j.object(x.X)] {
			j.no(arg, "this scan fills something other than a local number, text or bool")
			return
		}
		if filled[j.object(x.X)] {
			j.no(arg, "this scan fills one variable twice")
			return
		}
		filled[j.object(x.X)] = true
	}
}

type scanMode uint8

const (
	scanIgnored scanMode = iota
	scanTested
	scanKept
)

func (j *judge) scanUse(c *ast.CallExpr) scanMode {
	set, ok := j.parents[c].(*ast.AssignStmt)
	if !ok {
		if _, ignored := j.parents[c].(*ast.ExprStmt); ignored {
			return scanIgnored
		}
		return scanKept
	}
	if set.Tok != token.DEFINE || len(set.Lhs) != 2 || set.Lhs[0].(*ast.Ident).Name != "_" {
		return scanKept
	}
	err := j.object(set.Lhs[1])
	block, ok := j.parents[set].(*ast.BlockStmt)
	if !ok || err == nil || !failure(err.Type()) {
		return scanKept
	}
	for n := range ast.Preorder(block) {
		if id, ok := n.(*ast.Ident); ok && j.TypesInfo.Uses[id] == err && !j.testsScan(id, err) {
			return scanKept
		}
	}
	return scanTested
}

func (j *judge) testsScan(id *ast.Ident, err types.Object) bool {
	switch use := j.parents[id].(type) {
	case *ast.BinaryExpr:
		return j.TypesInfo.Types[use.X].IsNil() || j.TypesInfo.Types[use.Y].IsNil()
	case *ast.CallExpr:
		if name := j.functionName(use); name != "fmt.Println" && name != "fmt.Printf" {
			return false
		}
		body := j.parents[j.parents[use]]
		branch, ok := j.parents[body].(*ast.IfStmt)
		return ok && body == branch.Body && j.messageGuard(branch) == err
	}
	return false
}

func forbidScanComparisons(judges []*judge) {
	kept := false
	var comparisons []func()
	for _, j := range judges {
		for _, file := range j.Syntax {
			for n := range ast.Preorder(file) {
				c, ok := n.(*ast.CallExpr)
				if !ok {
					continue
				}
				kept = kept || j.typedInput(c) && j.scanUse(c) == scanKept
				if j.functionName(c) != "errors.Is" {
					continue
				}
				for _, arg := range c.Args {
					if sel, ok := ast.Unparen(arg).(*ast.SelectorExpr); ok {
						if target := j.TypesInfo.Uses[sel.Sel]; target != nil && target.Pkg() != nil && target.Pkg().Path() == "strconv" {
							comparisons = append(comparisons, func() { j.no(c, "an error from typed input can't be compared with strconv's") })
						}
					}
				}
			}
		}
	}
	if kept {
		for _, refuse := range comparisons {
			refuse()
		}
	}
}

func (e *writer) scanBinding(s *ast.AssignStmt) string {
	if len(s.Rhs) != 1 {
		return ""
	}
	c, ok := s.Rhs[0].(*ast.CallExpr)
	if !ok || !e.typedInput(c) || e.scanUse(c) != scanTested {
		return ""
	}
	return "let " + e.name(e.object(s.Lhs[1])) + " = " + e.scanInput(c) + ".err();\n"
}

func (e *writer) scannedUntyped(x types.Object) bool {
	if x == nil {
		return false
	}
	scanned, returned, plain := false, false, true
	for id, obj := range e.TypesInfo.Uses {
		if obj != x {
			continue
		}
		switch use := e.parents[id].(type) {
		case *ast.UnaryExpr:
			address := e.scanAddress(use)
			scanned = scanned || address
			plain = plain && address
		case *ast.ReturnStmt:
			returned = true
		case *ast.BinaryExpr:
			plain = plain && isComparison(use.Op.String())
		case *ast.CallExpr:
			plain = plain && slices.Contains([]string{"fmt.Print", "fmt.Println", "fmt.Printf"}, e.functionName(use))
		default:
			plain = false
		}
	}
	return scanned && (is(x.Type(), types.IsString|types.IsBoolean) || returned && plain)
}

func (e *writer) scanInput(c *ast.CallExpr) string {
	e.goInput = true
	name := "scan_like_go"
	if e.functionName(c) == "fmt.Scanln" {
		name = "scan_line_like_go"
	}
	var filled []string
	for _, arg := range c.Args {
		filled = append(filled, "&mut "+e.name(e.object(arg.(*ast.UnaryExpr).X)))
	}
	call := "go_input::" + name + "(&mut [" + strings.Join(filled, ", ") + "])"
	switch e.scanUse(c) {
	case scanIgnored:
		return "let _ = " + call
	case scanTested:
		return call
	case scanKept:
		e.failureType()
		e.helpers["scan_result"] = scanResult
		return "scan_result(" + call + ")"
	}
	panic("a scan with no known use")
}

const scanResult = `
pub(super) fn scan_result(read: Result<usize, go_input::Error>) -> (isize, Option<Failure>) {
    match read {
        Ok(count) => (count as isize, None),
        Err(error) => (error.count() as isize, Some(std::sync::Arc::new(error))),
    }
}
`
