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
		return j.handles[v] && j.functionName(v) == "bufio.Scanner.Text" || j.functionName(v) == "strings.TrimSpace" && j.fileText(v.Args[0]) || j.givesLine(v)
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

func planInputText(judges []*judge) {
	for _, j := range judges {
		for v := range j.data {
			value, ok := v.(*types.Var)
			if !ok {
				continue
			}
			for _, use := range j.reader.uses[value] {
				x, ok := j.parents[use].(*ast.CallExpr)
				if !ok || !j.rawConversion(x) || !plainText(j.TypesInfo.TypeOf(x)) {
					continue
				}
				call, ok := j.parents[x].(*ast.CallExpr)
				if !ok {
					continue
				}
				switch j.parents[call].(type) {
				case *ast.GoStmt, *ast.DeferStmt:
					continue
				}
				to := j.parameter(call, x)
				if to == nil || !plainText(to.Type()) || j.callee(call).Signature().Recv() != nil {
					continue
				}
				for _, other := range judges {
					if len(other.Syntax) > 0 {
						other.byteText[to] = true
					}
				}
			}
		}
	}
	for _, j := range judges {
		if len(j.scanners) > 0 || len(j.byteText) > 0 {
			j.planBytes()
		}
	}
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
				if obj, ok := j.TypesInfo.Uses[v].(*types.Var); ok && (types.Identical(obj.Type(), types.Typ[types.String]) || lineList(obj.Type())) {
					if j.byteText[obj] {
						todo = append(todo, v)
					}
					uses[obj] = append(uses[obj], v)
				}
			}
		}
	}
	for len(todo) > 0 {
		x := todo[len(todo)-1]
		todo = todo[:len(todo)-1]
		if j.lineLists[j.object(x)] {
			todo = append(todo, j.lineListUse(x, uses)...)
			continue
		}
		var target *types.Var
		switch p := j.parents[x].(type) {
		case *ast.ParenExpr:
			todo = append(todo, p)
			continue
		case *ast.RangeStmt:
			if p.X == x && (p.Key == nil || isBlank(p.Key)) && j.object(x) != nil && !j.assigns(p.Body, j.object(x)) {
				continue
			}
		case *ast.IndexExpr:
			if p.X == x {
				continue
			}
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
		case *ast.ExprStmt:
			continue
		case *ast.AssignStmt:
			if slices.Contains(p.Lhs, x) {
				continue
			}
			target = j.lineVariable(p, x)
		case *ast.ReturnStmt:
			if j.boxes.unread[x] {
				continue
			}
			if result := j.lineResult(p, x); result != nil {
				if !j.byteResults[result] {
					j.byteResults[result] = true
					todo = append(todo, j.linesReturned(result, p, uses)...)
				}
				continue
			}
		case *ast.CallExpr:
			if j.builtin(p) == "append" && p.Args[0] != x && lineList(j.TypesInfo.TypeOf(p)) {
				todo = append(todo, j.markLines(p.Args[0], uses)...)
				continue
			}
			if j.splits(p) && p.Args[0] == x && j.byteSplit(p) {
				if set, ok := j.parents[p].(*ast.AssignStmt); ok && j.newLocal(p) != nil {
					todo = append(todo, j.markLines(set.Lhs[0], uses)...)
					continue
				}
			}
			if j.functionName(p) == "strings.TrimSpace" {
				todo = append(todo, p)
				continue
			}
			if j.functionName(p) == "net.ParseCIDR" || j.testsLineEnd(p) {
				continue
			}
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
	j.checkLineWrites()
	j.checkLineLists()
}

func (j *judge) comparesFileText(b *ast.BinaryExpr) bool {
	return (b.Op == token.EQL || b.Op == token.NEQ) && j.fileText(b.X) && j.TypesInfo.Types[b.Y].Value != nil
}

func (e *writer) comparedBytes(b *ast.BinaryExpr) rustExpr {
	text := constant.StringVal(e.TypesInfo.Types[b.Y].Value)
	if text != "" {
		return e.expr(b.X).combine(b.Op, atom(bytesLiteral(text)))
	}
	place, _ := e.bytePlace(b.X)
	if b.Op == token.NEQ {
		return atom("!" + place + ".is_empty()")
	}
	return atom(place + ".is_empty()")
}

func (e *writer) ownsBytes(x ast.Expr) bool {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	return e.pathErrors[e.object(x)] || e.ownedBytes[e.object(x)] || ok && (e.functionName(c) == "bufio.Scanner.Text" || e.givesLine(c))
}

type byteForm int

const (
	byteSlice byteForm = iota
	byteList
	bytePart
)

const asReference, asSlice = "&%s", "%s.as_slice()"

func (e *writer) bytePlace(x ast.Expr) (string, byteForm) {
	x = ast.Unparen(x)
	switch v := x.(type) {
	case *ast.SliceExpr:
		low, high := "", ""
		if v.Low != nil {
			low = e.index(v.Low)
		}
		if v.High != nil {
			high = e.index(v.High)
		}
		whole, _ := e.bytePlace(v.X)
		return atom(whole).at(atom(low).span(atom(high), "..").code).code, bytePart
	case *ast.BinaryExpr:
		return joinedBytes(e.byteParts(v, asSlice)), byteList
	}
	if e.ownsBytes(x) && !e.scannersError(e.object(x)) {
		return e.expr(x).code, byteList
	}
	return e.expr(x).code, byteSlice
}

func (e *writer) textBytesAt(x ast.Expr) rustExpr {
	if e.fileText(x) {
		place, _ := e.bytePlace(x)
		return atom(place)
	}
	if e.textOf(e.typ(x)) != nil {
		return e.expr(x).field("0").method("as_bytes")
	}
	return atom(e.asBytes(x, asSlice))
}

func (e *writer) measured(x ast.Expr) string {
	if e.fileText(x) {
		place, _ := e.bytePlace(x)
		return place
	}
	return e.listBase(x, e.expr(x)).postfix()
}

func bytesOfText(rust string) bool { return strings.HasPrefix(rust, "b") && isText(rust[1:]) }

func joinedBytes(parts []string) string {
	if len(parts) > 1 && bytesOfText(parts[0]) && bytesOfText(parts[1]) {
		parts[0] += ".as_slice()"
	}
	return "[" + strings.Join(parts, ", ") + "].concat()"
}

func (e *writer) byteParts(x ast.Expr, borrow string) []string {
	if sum, ok := ast.Unparen(x).(*ast.BinaryExpr); ok && sum.Op == token.ADD && e.byteValue(x) {
		return append(e.byteParts(sum.X, borrow), e.byteParts(sum.Y, borrow)...)
	}
	return []string{e.asBytes(x, borrow)}
}

func (e *writer) asBytes(x ast.Expr, borrow string) string {
	if e.fileText(x) {
		place, form := e.bytePlace(x)
		switch form {
		case byteList:
			return fmt.Sprintf(borrow, place)
		case bytePart:
			return "&" + place
		case byteSlice:
			if v := e.object(x); borrow == asSlice && e.byteText[v] && e.borrows[v] == byRef {
				return place + ".as_slice()"
			}
			return place
		}
	}
	s := e.expr(x).postfix()
	switch {
	case e.pathKind(x) == systemText:
		return s + ".as_encoded_bytes()"
	case e.pathKind(x) != notPath:
		return s + ".as_os_str().as_encoded_bytes()"
	case e.byteValue(x):
		return s
	case is(e.typ(x), types.IsString):
		if e.TypesInfo.Types[x].Value != nil && isText(s) {
			return textBytes(s)
		}
		return s + ".as_bytes()"
	case !failure(e.typ(x)):
		return s + ".to_string().as_bytes()"
	}
	var d display
	d.show(e, x, "{}")
	return d.write("format") + ".as_bytes()"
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

func (e *writer) bytePrint(c *ast.CallExpr) []string {
	args := e.printed(c)
	if !slices.ContainsFunc(args, e.byteValue) {
		return nil
	}
	var parts []string
	for i, x := range args {
		if e.spaceBefore(c, i) {
			last := len(parts) - 1
			if strings.HasPrefix(parts[last], `b"`) && strings.HasSuffix(parts[last], `"`) {
				parts[last] = strings.TrimSuffix(parts[last], `"`) + ` "`
			} else {
				parts = append(parts, `b" "`)
			}
		}
		parts = append(parts, e.byteParts(x, asReference)...)
	}
	if e.endsLine(c) {
		parts = append(parts, `b"\n"`)
	}
	return parts
}
