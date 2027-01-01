package plain

import (
	"go/ast"
	"go/types"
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

func (j *judge) standardError() map[types.Object]bool {
	settled := map[types.Object]bool{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			if s, ok := n.(*ast.SelectorExpr); ok && j.isStderr(s) {
				settled[j.TypesInfo.Uses[s.Sel]] = true
			}
		}
	}
	return settled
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
	return printsTo(name) || j.logs(c) || j.builtin(c) == "panic" || slices.Contains([]string{"fmt.Print", "fmt.Println", "fmt.Printf"}, name)
}

func (e *writer) printError(c *ast.CallExpr) string {
	args := c.Args[1:]
	if e.functionName(c) != "fmt.Fprintf" {
		return e.errorWords(args, e.functionName(c) == "fmt.Fprintln")
	}
	if slices.ContainsFunc(args, e.byteValue) {
		return e.writeBytes(e.patternBytes(args), true)
	}
	d := e.pattern(args)
	line, ended := strings.CutSuffix(d.String(), "\n")
	d.Reset()
	d.WriteString(line)
	return d.writeError(ended)
}

func (e *writer) errorWords(args []ast.Expr, line bool) string {
	if slices.ContainsFunc(args, e.byteValue) {
		return e.writeBytes(e.bytePrint(args, line), true)
	}
	var d display
	for i, x := range args {
		if i > 0 && line {
			d.WriteString(" ")
		}
		d.show(e, x, "{}")
	}
	return d.writeError(line)
}

func (d *display) writeError(line bool) string {
	if line {
		return d.write("eprintln")
	}
	if d.Len() == 0 {
		return ""
	}
	return d.write("eprint")
}
