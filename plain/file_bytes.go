package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (j *judge) byteValue(x ast.Expr) bool {
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		obj := j.object(v)
		return j.byteText[obj] || j.pathErrors[obj] || j.raw[obj]
	case *ast.CallExpr:
		return j.handles[v] && j.functionName(v) == "bufio.Text"
	case *ast.SliceExpr:
		return j.byteValue(v.X)
	case *ast.BinaryExpr:
		return v.Op == token.ADD && (j.byteValue(v.X) || j.byteValue(v.Y))
	}
	return false
}

func (j *judge) textParameter(c *ast.CallExpr, x ast.Expr) *types.Var {
	fn := j.callee(c)
	if fn == nil || fn.Pkg() != j.Types || fn.Signature().Recv() != nil {
		return nil
	}
	params := fn.Signature().Params()
	i := slices.Index(c.Args, x)
	if i >= 0 && i < params.Len() && types.Identical(params.At(i).Type(), types.Typ[types.String]) {
		return params.At(i)
	}
	return nil
}

func (j *judge) planBytes() {
	var todo []ast.Expr
	uses := map[types.Object][]ast.Expr{}
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch v := n.(type) {
			case *ast.CallExpr:
				if j.byteValue(v) {
					todo = append(todo, v)
				}
			case *ast.Ident:
				if obj := j.TypesInfo.Uses[v]; obj != nil && types.Identical(obj.Type(), types.Typ[types.String]) {
					uses[obj] = append(uses[obj], v)
				}
			}
		}
	}
	for len(todo) > 0 {
		x := todo[len(todo)-1]
		todo = todo[:len(todo)-1]
		var target *types.Var
		switch p := j.parents[x].(type) {
		case *ast.ParenExpr:
			todo = append(todo, p)
			continue
		case *ast.SliceExpr:
			if p.X == x && !p.Slice3 {
				todo = append(todo, p)
				continue
			}
		case *ast.BinaryExpr:
			if p.Op == token.ADD {
				todo = append(todo, p)
				continue
			}
		case *ast.AssignStmt:
			target = j.newLocal(x)
		case *ast.CallExpr:
			if j.builtin(p) == "len" || j.functionName(p) == "fmt.Print" || j.functionName(p) == "fmt.Println" {
				continue
			}
			target = j.textParameter(p, x)
		}
		if target == nil {
			j.no(x, "file text may contain bytes outside UTF-8 here")
			continue
		}
		if !j.byteText[target] {
			j.byteText[target] = true
			todo = append(todo, uses[target]...)
		}
	}
}

func (e *writer) byteParts(x ast.Expr) []string {
	if sum, ok := ast.Unparen(x).(*ast.BinaryExpr); ok && sum.Op == token.ADD && e.byteValue(x) {
		return append(e.byteParts(sum.X), e.byteParts(sum.Y)...)
	}
	s := e.expr(x)
	switch {
	case e.pathErrors[e.object(x)]:
		s += ".as_slice()"
	case e.byteValue(x):
	case is(e.typ(x), types.IsString):
		s += ".as_bytes()"
	case !failure(e.typ(x)):
		s += ".to_string().as_bytes()"
	default:
		var d display
		d.show(e, x, "{}")
		s = d.write("format") + ".as_bytes()"
	}
	return []string{s}
}

func (e *writer) bytePrint(c *ast.CallExpr, line bool) string {
	if !slices.ContainsFunc(c.Args, e.byteValue) {
		return ""
	}
	var parts []string
	for i, x := range c.Args {
		if line && i > 0 {
			parts = append(parts, `" ".as_bytes()`)
		}
		parts = append(parts, e.byteParts(x)...)
	}
	if line {
		parts = append(parts, `"\n".as_bytes()`)
	}
	bytes := parts[0]
	if len(parts) > 1 {
		bytes = "&[" + strings.Join(parts, ", ") + "].concat()"
	}
	e.helpers["write_bytes"] = writeBytes
	return "write_bytes(" + bytes + ")"
}
