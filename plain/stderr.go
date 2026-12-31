package plain

import (
	"go/ast"
	"slices"
	"strings"
)

func (j *judge) isStderr(x ast.Expr) bool {
	s, ok := ast.Unparen(x).(*ast.SelectorExpr)
	if !ok {
		return false
	}
	o := j.TypesInfo.Uses[s.Sel]
	return o != nil && o.Pkg() != nil && o.Pkg().Path() == "os" && o.Name() == "Stderr"
}

func printsTo(name string) bool {
	return slices.Contains([]string{"fmt.Fprint", "fmt.Fprintln", "fmt.Fprintf"}, name)
}

func (j *judge) namesStderr(id *ast.Ident) bool {
	s, ok := j.parents[id].(*ast.SelectorExpr)
	if !ok || !j.isStderr(s) {
		return false
	}
	c, ok := j.parents[s].(*ast.CallExpr)
	return ok && c.Fun != s && c.Args[0] == s && printsTo(j.functionName(c))
}

func (j *judge) printsText(c ast.Expr) bool {
	name := j.functionName(c)
	return printsTo(name) || slices.Contains([]string{"fmt.Print", "fmt.Println", "fmt.Printf"}, name)
}

func (e *writer) printError(c *ast.CallExpr) string {
	args, macro := c.Args[1:], "eprint"
	if slices.ContainsFunc(args, e.byteValue) {
		if e.functionName(c) == "fmt.Fprintf" {
			return e.writeBytes(e.patternBytes(args), true)
		}
		return e.writeBytes(e.bytePrint(args, e.functionName(c) == "fmt.Fprintln"), true)
	}
	var d *display
	if e.functionName(c) == "fmt.Fprintf" {
		d = e.pattern(args)
		if line, ok := strings.CutSuffix(d.String(), "\n"); ok {
			d.Reset()
			d.WriteString(line)
			macro = "eprintln"
		}
	} else {
		d = &display{}
		for i, x := range args {
			if i > 0 && e.functionName(c) == "fmt.Fprintln" {
				d.WriteString(" ")
			}
			d.show(e, x, "{}")
		}
		if e.functionName(c) == "fmt.Fprintln" {
			macro = "eprintln"
		}
	}
	if d.Len() == 0 && macro == "eprint" {
		return ""
	}
	return d.write(macro)
}
