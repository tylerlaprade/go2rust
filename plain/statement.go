package plain

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"strings"

	"go2rust/facts"
	"go2rust/rules"
)

func (e *writer) body(b *ast.BlockStmt) string {
	return e.statements(b.List) + rules.CommentMark(b.Rbrace)
}

func (e *writer) statements(list []ast.Stmt) string {
	var b strings.Builder
	for i := 0; i < len(list); i++ {
		s := list[i]
		b.WriteString(rules.CommentMark(s.Pos()))
		if assign, ok := s.(*ast.AssignStmt); ok {
			if read, ok := e.reads[assign]; ok {
				bind := "let Ok(" + e.name(read.value) + ") = " + e.expr(assign.Rhs[0]) + " else " + rules.CommentMark(read.test.Pos()) + e.stmt(read.test.Body) + ";\n"
				b.WriteString(bind + rules.TrailingMark(read.test.Pos(), read.test.End()))
				i++
				continue
			}
			if branch, ok := e.results.calls[assign]; ok {
				b.WriteString(e.resultBranch(assign, branch))
				i++
				continue
			}
		}
		b.WriteString(e.stmt(s))
		b.WriteString(rules.TrailingMark(s.Pos(), s.End()))
	}
	return b.String()
}

func (e *writer) target(s ast.Stmt) facts.Target {
	if t := e.Targets[s]; t != nil {
		return *t
	}
	return facts.Target{}
}

func label(s string) string {
	if s == "" {
		return ""
	}
	return s + ": "
}

func (e *writer) withInit(init ast.Stmt, body string) string {
	if init == nil {
		return body
	}
	return "{\n" + e.stmt(init) + body + "}\n"
}

func (e *writer) stmt(s ast.Stmt) string {
	switch v := s.(type) {
	case nil, *ast.EmptyStmt:
		return ""
	case *ast.LabeledStmt:
		return e.stmt(v.Stmt)
	case *ast.DeclStmt:
		return e.declaration(v.Decl)
	case *ast.AssignStmt:
		return e.assignment(v)
	case *ast.IncDecStmt:
		op := token.ADD_ASSIGN
		if v.Tok == token.DEC {
			op = token.SUB_ASSIGN
		}
		return e.store(v.X, op, "1", nil)
	case *ast.ExprStmt:
		value := e.expr(v.X)
		if value == "" {
			return ""
		}
		return value + ";\n"
	case *ast.ReturnStmt:
		if e.results.functions[e.fn.Sig] {
			if e.TypesInfo.Types[v.Results[1]].IsNil() {
				return "return Ok(" + e.value(v.Results[0]) + ");\n"
			}
			c := v.Results[1].(*ast.CallExpr)
			return "return Err(" + e.newCause(c) + ");\n"
		}
		if len(v.Results) == 1 {
			x := v.Results[0]
			if obj, ok := e.object(x).(*types.Var); ok && is(obj.Type(), types.IsString) && obj.Parent() != e.Package.Types.Scope() && e.borrowed(x) == owned {
				return "return " + e.expr(x) + ";\n"
			}
		}
		if len(v.Results) == 1 && borrowedList(e.typ(v.Results[0])) != nil {
			return "return " + e.expr(v.Results[0]) + ";\n"
		}
		values := e.values(v.Results)
		if len(values) == 0 {
			for r := range e.fn.Sig.Results().Variables() {
				if r.Name() == "_" {
					values = append(values, e.zero(r.Type()))
				} else {
					values = append(values, e.name(r))
				}
			}
		}
		if len(values) == 0 {
			return "return;\n"
		}
		return "return " + tuple(values) + ";\n"
	case *ast.BlockStmt:
		return "{\n" + e.body(v) + "}\n"
	case *ast.IfStmt:
		cond := e.expr(v.Cond)
		guard := e.messageGuard(v)
		if guard != nil {
			cond = "let Some(" + e.name(guard) + ") = " + e.name(guard) + ".as_ref()"
			e.borrows[guard] = byRef
		}
		code := "if " + cond + " " + e.stmt(v.Body)
		if guard != nil {
			delete(e.borrows, guard)
		}
		if v.Else != nil {
			code += "else " + e.stmt(v.Else)
		}
		return e.withInit(v.Init, code)
	case *ast.ForStmt:
		if obj := e.ranges[v]; obj != nil {
			return e.counted(v, obj)
		}
		t := e.target(v)
		head := "loop"
		if v.Cond != nil {
			if value := e.expr(v.Cond); value != "true" {
				head = "while " + value
			}
		}
		body := e.body(v.Body)
		if t.BodyLabel != "" {
			body = label(t.BodyLabel) + "{\n" + body + "}\n"
		}
		return e.withInit(v.Init, label(t.Label)+head+" {\n"+body+e.stmt(v.Post)+"}\n")
	case *ast.RangeStmt:
		return e.loop(v)
	case *ast.BranchStmt:
		br := e.Branches[v]
		if br.Label != "" {
			return br.Keyword + " " + br.Label + ";\n"
		}
		return br.Keyword + ";\n"
	case *ast.SwitchStmt:
		return e.cases(v)
	}
	panic(fmt.Sprintf("plain: unchecked statement %T", s))
}

func (e *writer) counter(x ast.Expr) string {
	if x == nil || x.(*ast.Ident).Name == "_" {
		return "_"
	}
	return "mut " + e.name(e.TypesInfo.ObjectOf(x.(*ast.Ident)))
}

func (e *writer) loop(v *ast.RangeStmt) string {
	if scan, ok := e.scans[v]; ok {
		return e.eachItem(v, v.Body, e.object(v.Key), scan)
	}
	k, a := e.counter(v.Key), e.counter(v.Value)
	pattern := k
	s := e.expr(v.X)
	var over, initial string
	switch t := e.typ(v.X).Underlying().(type) {
	case *types.Basic:
		if t.Info()&types.IsInteger != 0 {
			over = "0.." + s
			break
		}
		switch {
		case a == "_" && k == "_":
			over = s + ".chars()"
		case a == "_":
			over = s + ".char_indices().map(|(i, _)| i as isize)"
		case k == "_":
			pattern = a
			over = s + ".chars().map(|c| c as i32)"
		default:
			pattern = tuple([]string{k, a})
			over = s + ".char_indices().map(|(i, c)| (i as isize, c as i32))"
		}
	case *types.Slice, *types.Array:
		if a == "_" {
			over = "0.." + s + ".len()"
			if k != "_" && !e.unsigned[e.object(v.Key)] {
				over += " as isize"
			}
			break
		}
		over = e.value(v.X)
		if _, ok := t.(*types.Slice); ok {
			over = e.sliceLoop(v, s, t.(*types.Slice))
			obj := e.object(v.Value)
			if mode := e.borrows[obj]; mode != owned {
				a = strings.TrimPrefix(a, "mut ")
				if e.changesWhatItReads(v, obj) {
					copy := ".clone()"
					if mode == textLiteral {
						copy = ".to_string()"
					}
					initial = "let mut " + a + " = " + a + copy + ";\n"
					e.borrows[obj] = owned
				}
			}
		}
		pattern = a
		if k != "_" {
			pattern = tuple([]string{k, a})
			if e.unsigned[e.object(v.Key)] {
				if strings.HasPrefix(over, "&") {
					over = over[1:] + ".iter()"
				} else if e.loans[e.object(v.X)] && over == s {
					over += ".iter()"
				} else if !strings.Contains(over, ".iter()") && !strings.HasPrefix(over, "split_after(") {
					over += ".into_iter()"
				}
				over += ".enumerate()"
			} else {
				over = "(0isize..).zip(" + over + ")"
			}
		}
	case *types.Map:
		bind := func(x ast.Expr, part string, typ types.Type) string {
			if part == "_" {
				return part
			}
			if !needsClone(typ) {
				return "&" + part
			}
			name := strings.TrimPrefix(part, "mut ")
			if e.changesWhatItReads(v, e.object(x)) {
				initial += "let mut " + name + " = " + name + ".clone();\n"
			} else {
				e.borrows[e.object(x)] = byRef
			}
			return name
		}
		key, value := bind(v.Key, k, t.Key()), bind(v.Value, a, t.Elem())
		pattern = tuple([]string{key, value})
		over = s
		if !e.loans[e.object(v.X)] {
			over = "&" + s
		}
		switch {
		case e.picksEntry(v):
			e.helpers["entries"] = entries
			e.helpers["draw"] = draw
			over = "entries(" + over + ")"
		case k == "_" && a != "_":
			pattern = value
			over = s + ".values()"
		case a == "_":
			pattern = key
			over = s + ".keys()"
		}
	}
	return label(e.target(v).Label) + "for " + pattern + " in " + over + " {\n" + initial + e.body(v.Body) + "}\n"
}

func (e *writer) cases(v *ast.SwitchStmt) string {
	var pre, chain strings.Builder
	if v.Init != nil {
		pre.WriteString(e.stmt(v.Init))
	}
	tag := ""
	if v.Tag != nil {
		tag = e.temp("tag")
		fmt.Fprintf(&pre, "let %s = %s;\n", tag, e.value(v.Tag))
	}
	var fallback string
	for i, s := range v.Body.List {
		c := s.(*ast.CaseClause)
		var choices []string
		for _, x := range c.List {
			value := e.expr(x)
			if tag != "" {
				value = tag + " == " + value
			}
			choices = append(choices, value)
		}
		body := "{\n"
		for j := i; ; j++ {
			list := v.Body.List[j].(*ast.CaseClause).Body
			if len(list) > 0 {
				if br, ok := list[len(list)-1].(*ast.BranchStmt); ok && br.Tok == token.FALLTHROUGH {
					body += "{\n" + e.statements(list[:len(list)-1]) + "}\n"
					continue
				}
			}
			body += e.statements(list) + "}\n"
			break
		}
		if c.List == nil {
			fallback = body
			continue
		}
		if chain.Len() != 0 {
			chain.WriteString("else ")
		}
		chain.WriteString("if " + strings.Join(choices, " || ") + " " + body)
	}
	if fallback != "" {
		if chain.Len() > 0 {
			chain.WriteString("else ")
		}
		chain.WriteString(fallback)
	}
	return label(e.target(v).Label) + "{\n" + pre.String() + chain.String() + "}\n"
}

type borrow int

const (
	owned borrow = iota
	byRef
	textLiteral
)

func (e *writer) borrowed(x ast.Expr) borrow {
	if idx, ok := ast.Unparen(x).(*ast.IndexExpr); ok && e.items[idx] != "" && needsClone(e.typ(idx)) {
		return byRef
	}
	if id, ok := ast.Unparen(x).(*ast.Ident); ok {
		return e.borrows[e.TypesInfo.ObjectOf(id)]
	}
	return owned
}

func (e *writer) sliceLoop(loop *ast.RangeStmt, s string, t *types.Slice) string {
	obj := e.TypesInfo.ObjectOf(loop.Value.(*ast.Ident))
	if e.raw[obj] {
		e.borrows[obj] = byRef
		return s
	}
	if e.view(loop.X) {
		return s + ".iter().map(Cell::get)"
	}
	if !needsClone(t.Elem()) {
		return s + ".iter().copied()"
	}

	if list, ok := loop.X.(*ast.CompositeLit); ok && is(t.Elem(), types.IsString) && len(list.Elts) > 0 {
		var values []string
		for _, el := range list.Elts {
			if e.TypesInfo.Types[el].Value == nil {
				break
			}
			values = append(values, e.expr(el))
		}
		if len(values) == len(list.Elts) {
			e.borrows[obj] = textLiteral
			if len(values) == 1 {
				return "std::iter::once(" + values[0] + ")"
			}
			return "[" + strings.Join(values, ", ") + "]"
		}
	}
	e.borrows[obj] = byRef
	if e.loans[e.object(loop.X)] || e.borrowed(loop.X) == byRef {
		return s
	}
	return "&" + s
}
