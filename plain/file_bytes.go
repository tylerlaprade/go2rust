package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"

	"go2rust/rules"
)

func (j *judge) byteValue(x ast.Expr) bool {
	return j.pathKind(x) != notPath || j.fileText(x)
}

func (j *judge) fileText(x ast.Expr) bool {
	switch v := ast.Unparen(x).(type) {
	case *ast.Ident:
		obj := j.object(v)
		return j.byteText[obj] || j.pathErrors[obj] || j.raw[obj]
	case *ast.CallExpr:
		return j.handles[v] && j.functionName(v) == "bufio.Text"
	case *ast.SliceExpr:
		return j.fileText(v.X)
	case *ast.BinaryExpr:
		return v.Op == token.ADD && (j.fileText(v.X) || j.fileText(v.Y))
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
				if j.fileText(v) {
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
			if j.comparesFileText(p) {
				continue
			}
		case *ast.AssignStmt:
			target = j.newLocal(x)
		case *ast.CallExpr:
			if j.textToWrite(p) != nil || j.builtin(p) == "len" || j.printsText(p) || slices.Contains(writesText, j.functionName(p)) {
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

func (j *judge) followMovedBytes() {
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			set, ok := n.(*ast.AssignStmt)
			if !ok || j.parents[set] != nil || set.Tok != token.DEFINE || len(set.Lhs) != 1 || len(set.Rhs) != 1 {
				continue
			}
			v, kind := j.object(set.Lhs[0]), j.pathKind(set.Rhs[0])
			if kind != notPath {
				j.pathValues[v] = kind
			} else if j.fileText(set.Rhs[0]) {
				j.byteText[v] = true
			}
		}
	}
}

func (j *judge) comparesFileText(b *ast.BinaryExpr) bool {
	return (b.Op == token.EQL || b.Op == token.NEQ) && j.fileText(b.X) && j.TypesInfo.Types[b.Y].Value != nil
}

func (e *writer) comparedBytes(b *ast.BinaryExpr) string {
	text := constant.StringVal(e.TypesInfo.Types[b.Y].Value)
	if text != "" {
		return e.expr(b.X) + " " + b.Op.String() + " " + bytesLiteral(text)
	}
	empty := strings.TrimPrefix(e.expr(b.X), "&") + ".is_empty()"
	if b.Op == token.NEQ {
		return "!" + empty
	}
	return empty
}

func (e *writer) ownsBytes(x ast.Expr) bool {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	return e.pathErrors[e.object(x)] || e.ownedBytes[e.object(x)] || ok && e.functionName(c) == "bufio.Text"
}

func (e *writer) byteParts(x ast.Expr, borrow string) []string {
	if sum, ok := ast.Unparen(x).(*ast.BinaryExpr); ok && sum.Op == token.ADD && e.byteValue(x) {
		return append(e.byteParts(sum.X, borrow), e.byteParts(sum.Y, borrow)...)
	}
	s := e.expr(x)
	switch {
	case e.pathKind(x) == systemText:
		s += ".as_encoded_bytes()"
	case e.pathKind(x) != notPath:
		s += ".as_os_str().as_encoded_bytes()"
	case e.scannersError(e.object(x)):
	case e.ownsBytes(x):
		s = fmt.Sprintf(borrow, s)
	case e.byteValue(x):
	case is(e.typ(x), types.IsString):
		if strings.HasPrefix(s, `"`) {
			s = textBytes(s)
		} else {
			s += ".as_bytes()"
		}
	case !failure(e.typ(x)):
		s += ".to_string().as_bytes()"
	default:
		var d display
		d.show(e, x, "{}")
		s = d.write("format") + ".as_bytes()"
	}
	return []string{s}
}

func bytesLiteral(text string) string { return textBytes(rules.TextLiteral(text)) }

func textBytes(quoted string) string {
	if ascii(quoted) && !strings.Contains(quoted, `\u{`) {
		return "b" + quoted
	}
	return quoted + ".as_bytes()"
}

func (e *writer) writeBytes(parts []string, stderr bool) string {
	name, source := "write_bytes", writeBytes
	if stderr {
		name, source = "write_error", strings.NewReplacer("write_bytes", "write_error", "stdout", "stderr", ".and_then(|()| out.flush())", "").Replace(writeBytes)
	}
	e.helpers[name] = source
	return name + "(&[" + strings.Join(parts, ", ") + "])"
}

func (e *writer) bytePrint(args []ast.Expr, line bool) []string {
	if !slices.ContainsFunc(args, e.byteValue) {
		return nil
	}
	var parts []string
	for i, x := range args {
		if line && i > 0 {
			last := len(parts) - 1
			if strings.HasPrefix(parts[last], `b"`) && strings.HasSuffix(parts[last], `"`) {
				parts[last] = strings.TrimSuffix(parts[last], `"`) + ` "`
			} else {
				parts = append(parts, `b" "`)
			}
		}
		parts = append(parts, e.byteParts(x, "&%s")...)
	}
	if line {
		parts = append(parts, `b"\n"`)
	}
	return parts
}
