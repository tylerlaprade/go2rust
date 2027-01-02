package plain

import (
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
)

func (j *judge) givesLine(c *ast.CallExpr) bool {
	fn := j.callee(c)
	return fn != nil && fn.Signature().Results().Len() == 1 && j.byteResults[fn.Signature().Results().At(0)]
}

func (j *judge) lineVariable(s *ast.AssignStmt, x ast.Expr) *types.Var {
	if len(s.Lhs) != 1 || s.Tok != token.DEFINE && s.Tok != token.ASSIGN && s.Tok != token.ADD_ASSIGN {
		return nil
	}
	return j.holdsLine(s.Lhs[0])
}

func (j *judge) holdsLine(x ast.Expr) *types.Var {
	v, _ := j.object(x).(*types.Var)
	if v == nil || v.Kind() == types.ResultVar || v.Parent() == j.Types.Scope() || !types.Identical(v.Type(), types.Typ[types.String]) {
		return nil
	}
	return v
}

func (j *judge) handlesLines(obj types.Object, caller *judge) bool {
	fn, ok := obj.(*types.Func)
	if !ok {
		return false
	}
	for v := range fn.Signature().Params().Variables() {
		if j.byteText[v] && !caller.byteText[v] || j.lineLists[v] {
			return true
		}
	}
	for v := range fn.Signature().Results().Variables() {
		if j.byteResults[v] || j.lineLists[v] {
			return true
		}
	}
	return false
}

func (j *judge) lineResult(r *ast.ReturnStmt, x ast.Expr) *types.Var {
	d, ok := j.enclosing(r).(*ast.FuncDecl)
	if !ok || d.Recv != nil {
		return nil
	}
	results := j.TypesInfo.Defs[d.Name].(*types.Func).Signature().Results()
	if len(r.Results) != results.Len() {
		return nil
	}
	boxed := j.boxes.functions[j.TypesInfo.Defs[d.Name].(*types.Func)]
	for v := range results.Variables() {
		if v.Name() != "" || failure(v.Type()) && !boxed {
			return nil
		}
	}
	if v := results.At(slices.Index(r.Results, x)); types.Identical(v.Type(), types.Typ[types.String]) {
		return v
	}
	return nil
}

func (j *judge) linesReturned(result *types.Var, r *ast.ReturnStmt, uses map[types.Object][]ast.Expr) []ast.Expr {
	d := j.enclosing(r).(*ast.FuncDecl)
	fn := j.TypesInfo.Defs[d.Name].(*types.Func)
	results := fn.Signature().Results()
	at := slices.Index(slices.Collect(results.Variables()), result)
	var found []ast.Expr
	for id, obj := range j.TypesInfo.Uses {
		if obj != fn {
			continue
		}
		c, ok := j.parents[id].(*ast.CallExpr)
		if !ok || c.Fun != id {
			j.no(id, "a function that returns file text is used as a value")
			continue
		}
		if results.Len() == 1 {
			found = append(found, c)
			continue
		}
		switch p := j.parents[c].(type) {
		case *ast.ExprStmt:
			continue
		case *ast.ReturnStmt:
			if outer := j.handedOn(p); outer != nil && !j.lineLists[result] {
				if !j.byteResults[outer.At(at)] {
					j.byteResults[outer.At(at)] = true
					found = append(found, j.linesReturned(outer.At(at), p, uses)...)
				}
				continue
			}
		case *ast.AssignStmt:
			to, ok := p.Lhs[at].(*ast.Ident)
			if ok && to.Name == "_" {
				continue
			}
			if j.lineLists[result] && ok && j.TypesInfo.Defs[to] != nil {
				found = append(found, j.markLines(to, uses)...)
				continue
			}
			if v := j.holdsLine(p.Lhs[at]); ok && v != nil {
				if !j.byteText[v] {
					j.byteText[v] = true
					found = append(found, uses[v]...)
				}
				continue
			}
		}
		j.no(c, "file text may contain bytes outside UTF-8 here")
	}
	return found
}

func (j *judge) handedOn(r *ast.ReturnStmt) *types.Tuple {
	d, ok := j.enclosing(r).(*ast.FuncDecl)
	if !ok || d.Recv != nil || len(r.Results) != 1 {
		return nil
	}
	results := j.TypesInfo.Defs[d.Name].(*types.Func).Signature().Results()
	given, ok := j.TypesInfo.TypeOf(r.Results[0]).(*types.Tuple)
	if !ok || results.At(0).Name() != "" || !types.Identical(given, results) {
		return nil
	}
	return results
}

func (j *judge) handsOnOtherText(r *ast.ReturnStmt) bool {
	results := j.handedOn(r)
	if results == nil {
		return false
	}
	c, ok := ast.Unparen(r.Results[0]).(*ast.CallExpr)
	if !ok || j.callee(c) == nil {
		return false
	}
	given := j.callee(c).Signature().Results()
	for i := range results.Len() {
		if j.byteResults[results.At(i)] != j.byteResults[given.At(i)] {
			return true
		}
	}
	return false
}

func (j *judge) testsLineEnd(c *ast.CallExpr) bool {
	name := j.functionName(c)
	return (name == "strings.HasPrefix" || name == "strings.HasSuffix") && j.TypesInfo.Types[c.Args[1]].Value != nil
}

func (j *judge) checkLineWrites() {
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			switch s := n.(type) {
			case *ast.AssignStmt:
				for i, x := range s.Lhs {
					if v, _ := j.object(x).(*types.Var); v != nil && j.byteText[v] && !j.writesLine(s, i, v) {
						j.no(x, "no rule covers this change to text from a file")
					}
				}
				if len(s.Lhs) == 1 && j.byteText[j.object(s.Lhs[0])] && j.pathKind(s.Rhs[0]) != notPath {
					j.no(s.Rhs[0], "no rule covers this change to text from a file")
				}
			case *ast.ReturnStmt:
				if j.handsOnOtherText(s) {
					j.no(s, "no rule covers this change to text from a file")
				}
				for i, x := range s.Results {
					d, ok := j.enclosing(s).(*ast.FuncDecl)
					if !ok || j.pathKind(x) == notPath {
						continue
					}
					results := j.TypesInfo.Defs[d.Name].(*types.Func).Signature().Results()
					if len(s.Results) == results.Len() && j.byteResults[results.At(i)] {
						j.no(x, "no rule covers this change to text from a file")
					}
				}
			case *ast.RangeStmt:
				if j.lineLists[j.object(s.X)] && s.Tok == token.DEFINE {
					continue
				}
				for _, x := range []ast.Expr{s.Key, s.Value} {
					if x != nil && j.byteText[j.object(x)] {
						j.no(x, "no rule covers this change to text from a file")
					}
				}
			}
		}
	}
}

func (j *judge) writesLine(s *ast.AssignStmt, i int, v *types.Var) bool {
	id, ok := s.Lhs[i].(*ast.Ident)
	if !ok {
		return false
	}
	parameter := j.lineParameter(v)
	if len(s.Rhs) != len(s.Lhs) {
		c, ok := s.Rhs[0].(*ast.CallExpr)
		if !ok || parameter {
			return false
		}
		fn := j.callee(c)
		if fn == nil || !j.byteResults[fn.Signature().Results().At(i)] {
			return false
		}
	} else if len(s.Lhs) != 1 {
		return false
	}
	if j.TypesInfo.Defs[id] != nil {
		return true
	}
	if s.Tok == token.DEFINE || !j.keepsToOneFunction(v) {
		return false
	}
	if s.Tok == token.ADD_ASSIGN {
		return !parameter && j.usesIn(s.Rhs[0], v) == 0
	}
	return !parameter || j.TypesInfo.Types[s.Rhs[0]].Value != nil || j.object(j.partOf(s.Rhs[0])) == v
}

func (j *judge) lineParameter(v *types.Var) bool { return v.Kind() == types.ParamVar }

func (j *judge) keepsToOneFunction(v *types.Var) bool {
	var home ast.Node
	for id, obj := range j.TypesInfo.Defs {
		if obj == v {
			home = j.enclosing(id)
		}
	}
	for id, obj := range j.TypesInfo.Uses {
		if obj == v && j.enclosing(id) != home {
			return false
		}
	}
	return true
}

func (j *judge) partOf(x ast.Expr) ast.Expr {
	for {
		switch v := ast.Unparen(x).(type) {
		case *ast.SliceExpr:
			x = v.X
		case *ast.CallExpr:
			if j.functionName(v) != "strings.TrimSpace" {
				return v
			}
			x = v.Args[0]
		default:
			return v
		}
	}
}

func (e *writer) bindLine(left, right []ast.Expr) string {
	if len(left) != 1 {
		return ""
	}
	v, _ := e.object(left[0]).(*types.Var)
	if v == nil || !e.byteText[v] && (len(right) == 0 || !e.madeLine(right[0])) {
		return ""
	}
	e.byteText[v] = true
	value := "vec![]"
	switch {
	case len(right) == 0:
		e.ownedBytes[v] = true
	case e.assigns(e.fn.Node, v) || !e.outlives(right[0]):
		e.ownedBytes[v] = true
		value = e.ownLine(right[0])
	default:
		value = e.asBytes(right[0], asSlice)
	}
	return "let " + e.changeable(v) + e.name(v) + " = " + value + ";\n"
}

func (e *writer) madeLine(x ast.Expr) bool {
	_, call := ast.Unparen(x).(*ast.CallExpr)
	return call && e.fileText(x)
}

func (e *writer) outlives(x ast.Expr) bool {
	switch root := e.partOf(x).(type) {
	case *ast.Ident:
		return !e.assigns(e.fn.Node, e.object(root))
	case *ast.CallExpr:
		return e.functionName(root) == "bufio.Scanner.Text"
	}
	return false
}

func (e *writer) ownLine(x ast.Expr) string {
	x = ast.Unparen(x)
	if value := e.TypesInfo.Types[x].Value; value != nil {
		if text := constant.StringVal(value); text != "" {
			return bytesLiteral(text) + ".to_vec()"
		}
		return "vec![]"
	}
	if !e.fileText(x) {
		return e.value(x).method("into_bytes").code
	}
	place, form := e.bytePlace(x)
	if form != byteList {
		return place + ".to_vec()"
	}
	if c, ok := x.(*ast.CallExpr); ok && !e.givesLine(c) && !e.bytesOnlyRead[c] || e.object(x) != nil && !e.lastUse(x) {
		return place + ".clone()"
	}
	return place
}

func (e *writer) storeLine(s *ast.AssignStmt) string {
	v, x := e.object(s.Lhs[0]).(*types.Var), s.Rhs[0]
	if s.Tok == token.ADD_ASSIGN {
		var added strings.Builder
		for _, part := range e.byteParts(x, asReference) {
			added.WriteString(e.name(v) + ".extend_from_slice(" + part + ");\n")
		}
		return added.String()
	}
	if !e.lineParameter(v) {
		return e.name(v) + " = " + e.ownLine(x) + ";\n"
	}
	if value := e.TypesInfo.Types[x].Value; value != nil {
		return e.name(v) + " = " + bytesLiteral(constant.StringVal(value)) + ";\n"
	}
	return e.name(v) + " = " + e.asBytes(x, asSlice) + ";\n"
}

func (e *writer) returnedLines(r *ast.ReturnStmt) string {
	results := e.fn.Sig.Results()
	if len(r.Results) != results.Len() || len(r.Results) == 0 || failure(results.At(results.Len()-1).Type()) || !slices.ContainsFunc(slices.Collect(results.Variables()), func(v *types.Var) bool { return e.byteResults[v] }) {
		return ""
	}
	values := make([]string, len(r.Results))
	for i, x := range r.Results {
		switch {
		case !e.byteResults[results.At(i)]:
			values[i] = e.value(x).code
		case len(r.Results) == 1:
			values[i] = e.lastLine(x)
		default:
			values[i] = e.ownLine(x)
		}
	}
	return e.give(r, tuple(values))
}

func (e *writer) lastLine(x ast.Expr) string {
	if e.ownedBytes[e.object(x)] {
		return e.expr(x).code
	}
	return e.ownLine(x)
}

func (e *writer) trimSpace(c *ast.CallExpr) string {
	if !e.fileText(c.Args[0]) {
		return methodCall("trim")(e, c)
	}
	e.helpers["trim_space"] = trimSpace
	return "trim_space(" + e.asBytes(c.Args[0], asReference) + ")"
}

func (e *writer) startsWith(c *ast.CallExpr) string { return e.testEnd(c, "starts_with") }

func (e *writer) endsWith(c *ast.CallExpr) string { return e.testEnd(c, "ends_with") }

func (e *writer) testEnd(c *ast.CallExpr, method string) string {
	if !e.fileText(c.Args[0]) {
		return predicate(method)(e, c)
	}
	text, _ := e.bytePlace(c.Args[0])
	return text + "." + method + "(" + bytesLiteral(constant.StringVal(e.TypesInfo.Types[c.Args[1]].Value)) + ")"
}

const trimSpace = `
pub(super) fn trim_space(text: &[u8]) -> &[u8] {
    let first = text.utf8_chunks().next().map_or("", |part| part.valid());
    let text = &text[first.len() - first.trim_start().len()..];
    match text.utf8_chunks().last() {
        Some(part) if part.invalid().is_empty() => {
            let spaces = part.valid().len() - part.valid().trim_end().len();
            &text[..text.len() - spaces]
        }
        _ => text,
    }
}
`
