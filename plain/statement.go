package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"slices"
	"strings"
	"unicode/utf8"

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
			if k := e.lookups[assign]; k != nil {
				b.WriteString(e.lookupStatement(k) + rules.TrailingMark(assign.Pos(), assign.End()))
				if k.test != nil {
					b.WriteString(rules.TrailingMark(k.test.Pos(), k.test.End()))
					i++
				}
				continue
			}
			if i+1 < len(list) {
				if loop, ok := list[i+1].(*ast.ForStmt); ok {
					if e.scansOnly(assign, loop) {
						b.WriteString(rules.TrailingMark(assign.Pos(), assign.End()))
						continue
					}
					if rows := e.repeatedRows(assign, loop); rows != "" {
						b.WriteString(rows + rules.TrailingMark(assign.Pos(), assign.End()) + rules.TrailingMark(loop.Pos(), loop.End()))
						i++
						continue
					}
				}
				if test, ok := list[i+1].(*ast.IfStmt); ok {
					if code := e.testResult(assign, test); code != "" {
						b.WriteString(rules.TrailingMark(assign.Pos(), assign.End()))
						b.WriteString(rules.CommentMark(test.Pos()) + code + rules.TrailingMark(test.Pos(), test.End()))
						i++
						continue
					}
				}
			}
			if e.testedNext[assign] {
				b.WriteString(rules.TrailingMark(assign.Pos(), assign.End()))
				continue
			}
			if read, ok := e.reads[assign]; ok {
				b.WriteString(e.keepPath(read.value))
				if read.used {
					b.WriteString(e.resultBranch(assign, read))
					i++
					continue
				}
				success := "Ok"
				if network(read.value.Type()) {
					success = "Some"
				}
				bind := "let " + success + "(" + e.changeable(read.value) + e.name(read.value) + ") = " + e.expr(assign.Rhs[0]).code + " else " + rules.CommentMark(read.test.Pos()) + e.stmt(read.test.Body) + ";\n"
				b.WriteString(bind + rules.TrailingMark(read.test.Pos(), read.test.End()))
				i++
				continue
			}
			if check, ok := e.boxes.checks[assign]; ok {
				b.WriteString(rules.CommentMark(check.test.Pos()) + e.boxCheck(check))
				b.WriteString(rules.TrailingMark(assign.Pos(), assign.End()) + rules.TrailingMark(check.test.Pos(), check.test.End()))
				i++
				continue
			}
			if branch, ok := e.results.calls[assign]; ok {
				b.WriteString(e.resultBranch(assign, branch))
				i++
				continue
			}
		}
		b.WriteString(e.led(s))
		b.WriteString(rules.TrailingMark(s.Pos(), s.End()))
	}
	return b.String()
}

func (e *writer) testResult(set *ast.AssignStmt, test *ast.IfStmt) string {
	if set.Tok != token.DEFINE || len(set.Lhs) != 2 || len(set.Rhs) != 1 || set.Lhs[0].(*ast.Ident).Name != "_" || test.Init != nil || test.Else != nil {
		return ""
	}
	result := e.object(set.Lhs[1])
	if result == nil {
		return ""
	}
	guard := e.messageGuard(test)
	for n := range ast.Preorder(e.parents[set]) {
		id, ok := n.(*ast.Ident)
		if !ok || e.TypesInfo.Uses[id] != result {
			continue
		}
		if id.Pos() < test.Cond.Pos() || id.Pos() >= test.Cond.End() && (guard != result || id.Pos() >= test.End()) {
			return ""
		}
	}
	var condition string
	switch rhs := set.Rhs[0].(type) {
	case *ast.IndexExpr:
		if !e.isMap(rhs.X) {
			return ""
		}
		check := ast.Unparen(test.Cond)
		if negate, ok := check.(*ast.UnaryExpr); ok && negate.Op == token.NOT {
			condition = "!"
			check = negate.X
		}
		if e.object(check) != result {
			return ""
		}
		if condition == "!" {
			if insert := e.insertAbsent(rhs, test.Body); insert != "" {
				return insert
			}
		}
		condition += e.membership(rhs)
	case *ast.CallExpr:
		if !e.typedInput(rhs) || e.scanUse(rhs) != scanTested {
			return ""
		}
		check, ok := test.Cond.(*ast.BinaryExpr)
		if !ok || e.object(check.X) != result || !e.TypesInfo.Types[check.Y].IsNil() {
			return ""
		}
		call := e.scanInput(rhs)
		switch {
		case guard == result:
			condition = "let Err(" + e.name(result) + ") = " + call
			e.borrows[result] = byRef
			defer delete(e.borrows, result)
		case check.Op == token.NEQ:
			condition = call + ".is_err()"
		case check.Op == token.EQL:
			condition = call + ".is_ok()"
		default:
			return ""
		}
	default:
		return ""
	}
	return "if " + condition + " " + e.stmt(test.Body)
}

func (e *writer) insertAbsent(lookup *ast.IndexExpr, body *ast.BlockStmt) string {
	if len(body.List) == 0 || e.object(lookup.X) == nil || e.object(lookup.Index) == nil {
		return ""
	}
	insert, ok := body.List[0].(*ast.AssignStmt)
	if !ok || insert.Tok != token.ASSIGN || len(insert.Lhs) != 1 || e.TypesInfo.Types[insert.Rhs[0]].Value == nil {
		return ""
	}
	slot, ok := insert.Lhs[0].(*ast.IndexExpr)
	if !ok || e.object(slot.X) != e.object(lookup.X) || e.object(slot.Index) != e.object(lookup.Index) {
		return ""
	}
	if e.sets[e.object(lookup.X)] {
		return e.insertNew(lookup, body, insert)
	}
	if len(body.List) != 1 {
		return ""
	}
	entry := e.expr(lookup.X).method("entry", e.value(lookup.Index).code).code
	return rules.CommentMark(insert.Pos()) + entry + ".or_insert(" + e.value(insert.Rhs[0]).code + ");\n" + rules.TrailingMark(insert.Pos(), insert.End()) + rules.CommentMark(body.Rbrace)
}

func (e *writer) countedJumps(loop *ast.ForStmt) {
	t := e.Targets[loop]
	if t == nil || t.BodyLabel == "" {
		return
	}
	label := ""
	for n := range ast.Preorder(loop.Body) {
		b, ok := n.(*ast.BranchStmt)
		if !ok || b.Tok != token.CONTINUE || e.Branches[b].Target != loop {
			continue
		}
		for parent := e.parents[b]; parent != loop; parent = e.parents[parent] {
			switch parent.(type) {
			case *ast.RangeStmt, *ast.ForStmt, *ast.SwitchStmt:
				if b.Label == nil {
					return
				}
				label = strings.TrimSuffix(t.BodyLabel, "_body")
			}
		}
	}
	if label != "" {
		t.Label = label
	}
	t.BodyLabel = ""
	for b, branch := range e.Branches {
		if b.Tok == token.CONTINUE && branch.Target == loop {
			branch.Keyword, branch.Label = "continue", label
		}
	}
}

func (e *writer) target(s ast.Stmt) facts.Target {
	if t := e.Targets[s]; t != nil {
		return *t
	}
	return facts.Target{}
}

func (e *writer) label(s string) string {
	if s == "" {
		return ""
	}
	return e.labelName(s) + ": "
}

func (e *writer) withInit(s, init ast.Stmt, rest func() string) string {
	code := e.stmt(init)
	code += rest()
	if outer, ok := e.parents[s].(*ast.IfStmt); init != nil && (ok && outer.Else == s || e.hidesNames(init, e.fn.Node, s)) {
		return "{\n" + code + "}\n"
	}
	return code
}

func (e *writer) stmt(s ast.Stmt) string {
	if e.flag != nil {
		switch s {
		case e.flag.register:
			return ""
		case e.flag.parse:
			return e.parseDurationFlag()
		}
	}
	if e.joins[s] {
		return "});\n"
	}
	if e.vanishes[s] {
		return ""
	}
	if c := e.boxes.dropped[s]; c != nil {
		return "let _ = " + e.expr(c).code + ";\n"
	}
	switch v := s.(type) {
	case nil, *ast.EmptyStmt:
		return ""
	case *ast.DeferStmt:
		return e.deferred(v)
	case *ast.GoStmt:
		return e.starts(v)
	case *ast.LabeledStmt:
		return e.stmt(v.Stmt)
	case *ast.DeclStmt:
		return e.declaration(v.Decl)
	case *ast.AssignStmt:
		if e.lineReads[v] {
			return e.lineBinding(v)
		}
		return e.assignment(v)
	case *ast.IncDecStmt:
		op := token.ADD_ASSIGN
		if v.Tok == token.DEC {
			op = token.SUB_ASSIGN
		}
		return e.store(v.X, op, atom("1"), nil)
	case *ast.ExprStmt:
		if at := e.locks.taken[v]; at != nil {
			return e.takeLock(at)
		}
		if c, ok := v.X.(*ast.CallExpr); ok && e.calledAtOnce(c.Fun) {
			return e.once(c.Fun.(*ast.FuncLit))
		}
		value := e.expr(v.X).code
		if value == "" {
			return ""
		}
		return value + ";\n"
	case *ast.ReturnStmt:
		if label := e.leaves[v]; label != "" {
			return "break " + label + ";\n"
		}
		if lines := e.returnedLines(v); lines != "" {
			return lines
		}
		if d, ok := e.fn.Node.(*ast.FuncDecl); ok && e.boxes.functions[e.TypesInfo.Defs[d.Name].(*types.Func)] {
			return e.boxedReturn(v)
		}
		if e.results.functions[e.fn.Sig] {
			if e.TypesInfo.Types[v.Results[1]].IsNil() {
				return e.give(v, "Ok("+e.returned(v, v.Results[0], nil)+")")
			}
			c := v.Results[1].(*ast.CallExpr)
			return e.give(v, "Err("+e.newCause(c)+")")
		}
		if len(v.Results) == 1 {
			x := v.Results[0]
			if pointer := e.handsBack(x); pointer != "" {
				return e.give(v, pointer)
			}
		}
		if len(v.Results) > 0 && borrowedList(e.typ(v.Results[0])) != nil {
			var lists []string
			for _, x := range v.Results {
				lists = append(lists, e.expr(x).code)
			}
			return e.give(v, tuple(lists))
		}
		if d, ok := e.fn.Node.(*ast.FuncDecl); ok {
			if fn, ok := e.TypesInfo.Defs[d.Name].(*types.Func); ok && e.fixed[fn] {
				return e.give(v, e.expr(v.Results[0]).code)
			}
		}
		values := e.returnedValues(v)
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
			return e.give(v, "")
		}
		return e.give(v, tuple(values))
	case *ast.BlockStmt:
		return "{\n" + e.body(v) + "}\n"
	case *ast.IfStmt:
		if check, ok := e.boxes.checks[v]; ok {
			if outer, ok := e.parents[v].(*ast.IfStmt); ok && outer.Else == s {
				return "{\n" + e.boxCheck(check) + "}\n"
			}
			return e.boxCheck(check)
		}
		if value := e.ifs[v]; value != nil {
			read := e.expr(v.Init.(*ast.AssignStmt).Rhs[0]).code
			code := "if let Ok(" + e.changeable(value) + e.name(value) + ") = " + read
			_, rest := tests(v.Cond)
			for _, test := range rest {
				code += " && " + e.expr(test).operand(token.LAND, true).condition()
			}
			code += " " + e.stmt(v.Body)
			if v.Else != nil {
				code += "else " + e.stmt(v.Else)
			}
			return code
		}
		if e.guards[v] != nil {
			return e.guard(v)
		}
		if k := e.lookups[v]; k != nil {
			return e.lookupStatement(k)
		}
		_, scanned := e.scanTests[v]
		_, changed := e.fileTests[v]
		if scanned || changed {
			code := ""
			if scanned {
				code = e.scanFailure(v)
			} else {
				code = e.fileFailure(v)
			}
			if v.Else != nil {
				code += "else " + e.stmt(v.Else)
			}
			return code
		}
		defer e.forgetPresent(v.Cond)
		if found := e.foundFirst(v); found != "" {
			return found
		}
		return e.withInit(v, v.Init, func() string {
			cond := e.condition(v.Cond)
			guard := e.messageGuard(v)
			if guard != nil {
				cond = "let Some(" + e.name(guard) + ") = " + e.name(guard)
				if !e.copies(guard.Type()) {
					cond += ".as_ref()"
				}
				e.borrows[guard] = byRef
			}
			code := "if " + cond + " " + e.stmt(v.Body)
			if guard != nil {
				delete(e.borrows, guard)
			}
			if v.Else != nil {
				code += "else " + e.stmt(v.Else)
			}
			return code
		})
	case *ast.ForStmt:
		if obj := e.ranges[v]; obj != nil {
			return e.counted(v, obj)
		}
		return e.withInit(v, v.Init, func() string {
			t := e.target(v)
			head := "loop"
			if v.Cond != nil && e.scannerOf(v) == nil {
				defer e.forgetPresent(v.Cond)
				if value := e.condition(v.Cond); value != "true" {
					head = "while " + value
				}
			}
			var body string
			if scanner := e.scannerOf(v); scanner != nil {
				head, body = e.lineLoop(v, scanner)
			} else {
				body = e.body(v.Body)
			}
			if t.BodyLabel != "" || e.hidesNames(v.Body, v.Post, nil) {
				body = e.label(t.BodyLabel) + "{\n" + body + "}\n"
			}
			return e.label(t.Label) + head + " {\n" + body + e.stmt(v.Post) + "}\n"
		})
	case *ast.RangeStmt:
		return e.loop(v)
	case *ast.BranchStmt:
		br := e.Branches[v]
		if br.Label != "" {
			return br.Keyword + " " + e.labelName(br.Label) + ";\n"
		}
		return br.Keyword + ";\n"
	case *ast.SwitchStmt:
		return e.cases(v)
	}
	panic(fmt.Sprintf("plain: unchecked statement %T", s))
}

func (e *writer) give(r *ast.ReturnStmt, value string) string {
	if e.endsFunction(r) {
		return value + "\n"
	}
	if value == "" {
		return "return;\n"
	}
	return "return " + value + ";\n"
}

func (e *writer) endsFunction(s ast.Stmt) bool {
	for {
		switch p := e.parents[s].(type) {
		case *ast.BlockStmt:
			if p.List[len(p.List)-1] != s {
				return false
			}
			s = p
		case *ast.FuncDecl:
			return p.Body == s
		case *ast.IfStmt:
			if p.Else == nil || p.Init == s {
				return false
			}
			s = p
		case *ast.CaseClause:
			if p.Body[len(p.Body)-1] != s {
				return false
			}
			block := e.parents[p].(*ast.BlockStmt)
			sw, ok := e.parents[block].(*ast.SwitchStmt)
			if !ok || e.target(sw).Label != "" {
				return false
			}
			s = sw
		default:
			return false
		}
	}
}

func (e *writer) counter(x ast.Expr) string {
	if x == nil || x.(*ast.Ident).Name == "_" {
		return "_"
	}
	obj := e.TypesInfo.ObjectOf(x.(*ast.Ident))
	return e.changeable(obj) + e.name(obj)
}

func (e *writer) loop(v *ast.RangeStmt) string {
	if plan, ok := e.parallel[v]; ok {
		return e.parallelRows(plan)
	}
	if scan, ok := e.scans[v]; ok {
		return e.eachItem(v, v.Body, e.object(v.Key), scan)
	}
	k, a := e.counter(v.Key), e.counter(v.Value)
	pattern := k
	source := e.expr(v.X)
	s := source.postfix()
	var over, initial string
	switch t := e.typ(v.X).Underlying().(type) {
	case *types.Basic:
		if t.Info()&types.IsInteger != 0 {
			over = atom("0").span(source, "..").code
			break
		}
		switch {
		case e.fileText(v.X):
			pattern = a
			over = s + `.utf8_chunks().flat_map(|chunk| chunk.valid().chars().chain(std::iter::repeat_n('\u{fffd}', chunk.invalid().len())))`
			if a != "_" && !e.characters[e.object(v.Value)] {
				over += ".map(|c| c as i32)"
			}
		case a == "_" && k == "_":
			over = s + ".chars()"
		case a == "_":
			over = s + ".char_indices().map(|(i, _)| i as isize)"
		case k == "_":
			pattern = a
			over = s + ".chars()"
			if !e.characters[e.object(v.Value)] {
				over += ".map(|c| c as i32)"
			}
		default:
			pattern = tuple([]string{k, a})
			value := "c as i32"
			if e.characters[e.object(v.Value)] {
				value = "c"
			}
			over = s + ".char_indices().map(|(i, c)| (i as isize, " + value + "))"
		}
	case *types.Slice, *types.Array:
		if a == "_" {
			end := atom(e.lengthOf(v.X))
			if k != "_" && !e.unsigned[e.object(v.Key)] {
				end = end.cast("isize")
			}
			over = atom("0").span(end, "..").code
			break
		}
		over = e.value(v.X).code
		form := rangeCollection
		if list, ok := t.(*types.Slice); ok {
			over, form = e.sliceLoop(v, s, list)
			obj := e.object(v.Value)
			if mode := e.borrows[obj]; mode != owned {
				a = unchanging(a)
				if e.copiesItem(v, obj) {
					copy := e.cloned(obj.Type(), a, a)
					if mode == textLiteral {
						copy = a + ".to_string()"
					}
					initial = "let " + e.changeable(obj) + a + " = " + copy + ";\n"
					e.borrows[obj] = owned
				}
			}
		}
		numbered := k != "_" && e.unsigned[e.object(v.Key)]
		switch form {
		case rangeIterator:
		case rangeCollection:
			if numbered {
				over += ".into_iter()"
			}
		case rangeBorrowed:
			if numbered {
				over += ".iter()"
			} else {
				over = e.contents(v.X, over)
			}
		case rangeCopied:
			over += ".iter()"
			if numbered && !e.changesPart(v.Body, e.object(v.Value)) {
				a = "&" + unchanging(a)
			} else {
				over += ".copied()"
			}
		default:
			panic("unknown list iteration")
		}
		pattern = a
		if k != "_" {
			pattern = tuple([]string{k, a})
			if numbered {
				over += ".enumerate()"
			} else {
				over = "(0isize..).zip(" + over + ")"
			}
		}
	case *types.Map:
		changes := false
		bind := func(x ast.Expr, part string, typ types.Type) string {
			if part == "_" {
				return part
			}
			name := unchanging(part)
			if item := e.variable(x); e.found[item] != nil {
				changes = e.mutable[item]
				return name
			}
			if !e.needsClone(typ) {
				if e.changesPart(v.Body, e.object(x)) {
					initial += "let mut " + name + " = *" + name + ";\n"
					return name
				}
				return "&" + name
			}
			if e.copiesItem(v, e.object(x)) {
				initial += "let " + e.changeable(e.object(x)) + name + " = " + e.cloned(typ, name, name) + ";\n"
			} else {
				e.borrows[e.object(x)] = byRef
			}
			return name
		}
		key, value := bind(v.Key, k, t.Key()), bind(v.Value, a, t.Elem())
		pattern = tuple([]string{key, value})
		over = e.contents(v.X, s)
		if changes {
			s = e.changedMap(v.X)
			over = "&mut " + s
		}
		switch {
		case changes && e.picksEntry(v):
			e.no(v, "a loop that can stop early changes the records of its map")
		case changes && k == "_":
			pattern = value
			over = s + ".values_mut()"
		case e.picksEntry(v):
			e.helpers["entries"] = entries
			e.random = true
			if packageVariable(e.variable(v.X)) {
				over = "&" + s
			}
			over = "entries(" + over + ")"
		case k == "_" && a != "_":
			pattern = value
			over = s + ".values()"
		case a == "_":
			pattern = key
			over = s + ".keys()"
		}
	}
	return e.label(e.target(v).Label) + "for " + pattern + " in " + over + " {\n" + initial + e.body(v.Body) + "}\n"
}

func unchanging(name string) string { return strings.ReplaceAll(name, "mut ", "") }

func (e *writer) cases(v *ast.SwitchStmt) string {
	code := e.withInit(v, v.Init, func() string {
		if e.matches(v) {
			return e.matched(v)
		}
		return e.chained(v)
	})
	if name := e.target(v).Label; name != "" {
		return e.label(name) + "{\n" + code + "}\n"
	}
	return code
}

func (e *writer) matches(v *ast.SwitchStmt) bool {
	if v.Tag == nil || len(v.Body.List) < 2 || !is(e.typ(v.Tag), types.IsInteger|types.IsString) || e.TypesInfo.Types[v.Tag].Value != nil || e.textOf(e.typ(v.Tag)) != nil && e.textOf(e.typ(v.Tag)).built {
		return false
	}
	for i, s := range v.Body.List {
		c := s.(*ast.CaseClause)
		if fallsThrough(c) || c.List == nil && i != len(v.Body.List)-1 || slices.ContainsFunc(c.List, func(x ast.Expr) bool { return e.TypesInfo.Types[x].Value == nil }) {
			return false
		}
	}
	return true
}

func (e *writer) matched(v *ast.SwitchStmt) string {
	var arms strings.Builder
	fallback := "_ => {}\n"
	for _, s := range v.Body.List {
		c := s.(*ast.CaseClause)
		if c.List == nil {
			fallback = rules.CommentMark(c.Pos()) + "_ => {\n" + e.statements(c.Body) + "}\n"
			continue
		}
		var patterns []string
		for _, x := range c.List {
			patterns = append(patterns, e.casePattern(x))
		}
		arms.WriteString(rules.CommentMark(c.Pos()) + strings.Join(patterns, " | ") + " => {\n" + e.statements(c.Body) + "}\n")
	}
	return "match " + e.tagText(v.Tag) + " {\n" + arms.String() + fallback + rules.CommentMark(v.Body.Rbrace) + "}\n"
}

func (e *writer) tagText(tag ast.Expr) string {
	if e.textOf(e.typ(tag)) != nil {
		return e.bare(tag).code
	}
	text := e.expr(tag)
	if e.TypesInfo.Types[tag].Value == nil && is(e.typ(tag), types.IsString) && e.holding(tag).form != fixed {
		return text.method("as_str").code
	}
	return text.condition()
}

func caseTests(v *ast.SwitchStmt) []*ast.BinaryExpr {
	if v.Tag == nil {
		return nil
	}
	var tests []*ast.BinaryExpr
	for _, s := range v.Body.List {
		for _, x := range s.(*ast.CaseClause).List {
			tests = append(tests, &ast.BinaryExpr{X: v.Tag, OpPos: x.Pos(), Op: token.EQL, Y: x})
		}
	}
	return tests
}

func (e *writer) readsTagInPlace(v *ast.SwitchStmt) bool {
	tests := caseTests(v)
	if len(tests) == 1 && !e.callsTheProgram(tests[0].Y) {
		return true
	}
	return e.TypesInfo.Types[v.Tag].Value != nil || e.steady(v.Tag) && !slices.ContainsFunc(tests, func(test *ast.BinaryExpr) bool { return e.callsTheProgram(test.Y) })
}

func (e *writer) casePattern(x ast.Expr) string {
	if name := e.constantName(x); name != "" {
		return name
	}
	tv := e.TypesInfo.Types[x]
	if e.textOf(tv.Type) != nil {
		return e.textLiteral(tv.Type, constant.StringVal(tv.Value))
	}
	if r, ok := e.character(x); ok && (e.besideACharacter(x) || r < utf8.RuneSelf && types.Identical(tv.Type.Underlying(), types.Typ[types.Uint8])) {
		return e.characterValue(ast.Unparen(x).(*ast.BasicLit)).code
	}
	if is(tv.Type, types.IsInteger) {
		return constant.ToInt(tv.Value).ExactString()
	}
	return literal(tv.Value, tv.Type)
}

func fallsThrough(c *ast.CaseClause) bool {
	if len(c.Body) == 0 {
		return false
	}
	last, ok := c.Body[len(c.Body)-1].(*ast.BranchStmt)
	return ok && last.Tok == token.FALLTHROUGH
}

func (e *writer) chained(v *ast.SwitchStmt) string {
	var pre, chain strings.Builder
	if v.Tag != nil && !e.readsTagInPlace(v) {
		tag, value := e.temp("tag", "choice"), ""
		if e.refers(v.Tag) {
			value = e.expr(v.Tag).code
		} else {
			value = e.value(v.Tag).code
		}
		fmt.Fprintf(&pre, "let %s = %s;\n", tag, value)
		defer e.keep(v.Tag, atom(tag))()
	}
	tests := caseTests(v)
	bodies := make([]string, len(v.Body.List))
	body := func(i int) string {
		c := v.Body.List[i].(*ast.CaseClause)
		if bodies[i] == "" && fallsThrough(c) {
			bodies[i] = "{\n" + e.statements(c.Body[:len(c.Body)-1]) + "}\n"
		} else if bodies[i] == "" {
			bodies[i] = e.statements(c.Body)
		}
		return bodies[i]
	}
	var fallback string
	for i, s := range v.Body.List {
		c := s.(*ast.CaseClause)
		var choices []string
		for _, x := range c.List {
			if v.Tag != nil {
				x, tests = tests[0], tests[1:]
			}
			choices = append(choices, e.expr(x).operand(token.LOR, false).condition())
		}
		code := "{\n"
		for j := i; ; j++ {
			code += body(j)
			if !fallsThrough(v.Body.List[j].(*ast.CaseClause)) {
				break
			}
		}
		code += "}\n"
		if c.List == nil {
			fallback = code
			continue
		}
		if chain.Len() != 0 {
			chain.WriteString("else ")
		}
		chain.WriteString("if " + strings.Join(choices, " || ") + " " + code)
	}
	if fallback != "" {
		if chain.Len() > 0 {
			chain.WriteString("else ")
		}
		chain.WriteString(fallback)
	}
	return pre.String() + chain.String()
}

type borrow int

const (
	owned borrow = iota
	byRef
	textLiteral
)

type rangeForm int

const (
	rangeCollection rangeForm = iota
	rangeIterator
	rangeBorrowed
	rangeCopied
)

func (e *writer) sliceLoop(loop *ast.RangeStmt, s string, t *types.Slice) (string, rangeForm) {
	obj := e.TypesInfo.ObjectOf(loop.Value.(*ast.Ident))
	if e.raw[obj] {
		e.borrows[obj] = byRef
		return s, rangeIterator
	}
	if e.splits(loop.X) {
		return e.splitLoop(loop), rangeIterator
	}
	if e.view(loop.X) {
		return s + ".iter().map(std::cell::Cell::get)", rangeIterator
	}
	if e.lendsList(loop.X) {
		return e.eachReference(loop, s)
	}
	if !e.needsClone(t.Elem()) {
		return s, rangeCopied
	}

	if list, ok := loop.X.(*ast.CompositeLit); ok && is(t.Elem(), types.IsString) && len(list.Elts) > 0 {
		var values []string
		for _, el := range list.Elts {
			if e.TypesInfo.Types[el].Value == nil {
				break
			}
			values = append(values, e.expr(el).code)
		}
		if len(values) == len(list.Elts) {
			e.borrows[obj] = textLiteral
			if len(values) == 1 {
				return "std::iter::once(" + values[0] + ")", rangeIterator
			}
			return "[" + strings.Join(values, ", ") + "]", rangeCollection
		}
	}
	e.borrows[obj] = byRef
	return s, rangeBorrowed
}

func (e *writer) contents(x ast.Expr, text string) string {
	switch {
	case packageVariable(e.variable(x)):
		return text + ".iter()"
	case e.lentWhole(x) && e.mutable[e.variable(pointee(x))]:
		return text + ".iter()"
	case e.loans[e.object(x)] || e.holding(x).form == reference:
		return text
	case e.locked(x):
		return "&*" + text
	}
	return "&" + text
}
