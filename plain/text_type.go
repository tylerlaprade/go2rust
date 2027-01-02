package plain

import (
	"go/ast"
	"go/token"
	"go/types"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

type textType struct {
	built, named, outside, compared, switched, zeroed bool
}

type programPlan struct {
	*lending
	*sharing
	used     *cellUse
	reader   *lender
	texts    map[*types.Named]*textType
	displays map[types.Type]*types.Func
	failure  *types.Named
}

func planProgram(pkgs []*packages.Package) *programPlan {
	reader := planLending(pkgs)
	plan := &programPlan{lending: reader.lending, sharing: reader.planSharing(pkgs), used: newCellUse(), reader: reader, texts: map[*types.Named]*textType{}, displays: map[types.Type]*types.Func{}}
	local := map[*types.Package]bool{}
	for _, p := range pkgs {
		local[p.Types] = true
		for _, name := range p.Types.Scope().Names() {
			obj, ok := p.Types.Scope().Lookup(name).(*types.TypeName)
			if !ok || obj.IsAlias() {
				continue
			}
			if t, ok := obj.Type().(*types.Named); ok && t.TypeParams().Len() == 0 && is(t, types.IsString) && t.NumMethods() > 0 && valueMethods(t) {
				plan.texts[t] = &textType{}
			}
		}
	}
	for _, p := range pkgs {
		for _, obj := range p.TypesInfo.Defs {
			switch v := obj.(type) {
			case *types.Const:
				if t := plan.textOf(v.Type()); t != nil {
					t.named = true
				}
			case *types.Var:
				plan.holds(v)
			}
		}
		for _, f := range p.Syntax {
			for n := range ast.Preorder(f) {
				plan.traceText(p, n)
			}
		}
	}
	if !plan.libraryErrors(pkgs, local) {
		plan.failure = plan.onlyError()
	}
	return plan
}

func valueMethods(t *types.Named) bool {
	for m := range t.Methods() {
		if _, pointer := types.Unalias(m.Signature().Recv().Type()).(*types.Pointer); pointer {
			return false
		}
	}
	return true
}

func (p *programPlan) textOf(t types.Type) *textType {
	if t == nil {
		return nil
	}
	named, _ := types.Unalias(t).(*types.Named)
	return p.texts[named]
}

func (p *programPlan) holds(v *types.Var) {
	t := v.Type()
	if t == nil {
		return
	}
	if array, ok := t.Underlying().(*types.Array); ok {
		p.zeroes(array)
	}
	if !v.IsField() {
		return
	}
	p.zeroes(t)
	searchTypes(t, func(t types.Type, visit func(types.Type) bool) bool {
		switch inner := t.Underlying().(type) {
		case *types.Array:
			return visit(inner.Elem())
		case *types.Slice:
			return visit(inner.Elem())
		case *types.Map:
			if text := p.textOf(inner.Key()); text != nil {
				text.compared = true
			}
			return visit(inner.Elem())
		}
		if text := p.textOf(t); text != nil {
			text.compared = true
			return true
		}
		return false
	})
}

func (p *programPlan) zeroes(t types.Type) {
	for {
		array, ok := t.Underlying().(*types.Array)
		if !ok {
			break
		}
		t = array.Elem()
	}
	if text := p.textOf(t); text != nil {
		text.zeroed = true
	}
}

func (p *programPlan) usesTextField(pkg *types.Package, t types.Type) {
	if text := p.textOf(t); text != nil && types.Unalias(t).(*types.Named).Obj().Pkg() != pkg {
		text.outside = true
	}
}

func (p *programPlan) traceText(pkg *packages.Package, n ast.Node) {
	info := pkg.TypesInfo
	switch v := n.(type) {
	case *ast.IndexExpr:
		p.usesTextField(pkg.Types, info.TypeOf(v.X))
		if m, ok := info.TypeOf(v.X).Underlying().(*types.Map); ok {
			p.zeroes(m.Elem())
		}
	case *ast.CompositeLit:
		if array, ok := info.TypeOf(v).Underlying().(*types.Array); ok {
			p.zeroes(array)
		}
		if list, ok := info.TypeOf(v).Underlying().(*types.Slice); ok && slices.ContainsFunc(v.Elts, func(x ast.Expr) bool { _, keyed := x.(*ast.KeyValueExpr); return keyed }) {
			p.zeroes(list.Elem())
		}
	case *ast.CallExpr:
		p.printedRows(pkg.Types, v)
		if list, ok := info.TypeOf(v).Underlying().(*types.Slice); ok && info.Types[v.Fun].IsBuiltin() && len(v.Args) > 1 && info.Types[v.Args[0]].IsType() {
			p.zeroes(list.Elem())
		}
		if len(v.Args) != 1 || !info.Types[v.Fun].IsType() {
			return
		}
		to, from := info.TypeOf(v.Fun), info.TypeOf(v.Args[0])
		if text := p.textOf(to); text != nil && !types.Identical(to, from) {
			text.built = text.built || info.Types[v.Args[0]].Value == nil
		}
		if !types.Identical(to, from) {
			p.usesTextField(pkg.Types, to)
			p.usesTextField(pkg.Types, from)
		}
	case *ast.BinaryExpr:
		if v.Op == token.EQL || v.Op == token.NEQ {
			p.compares(info, v.X)
			p.compares(info, v.Y)
		}
	case *ast.SwitchStmt:
		if v.Tag != nil {
			if text := p.textOf(info.TypeOf(v.Tag)); text != nil {
				text.switched = true
			}
		}
		for _, test := range caseTests(v) {
			p.compares(info, test.X)
			p.compares(info, test.Y)
		}
	case *ast.ValueSpec:
		if text := p.textOf(info.TypeOf(v.Names[0])); text != nil && len(v.Values) == 0 {
			text.zeroed = true
		}
	case *ast.FuncType:
		if v.Results == nil {
			return
		}
		for _, result := range v.Results.List {
			if text := p.textOf(info.TypeOf(result.Type)); text != nil && len(result.Names) > 0 {
				text.zeroed = true
			}
		}
	case ast.Expr:
		if text := p.textOf(info.TypeOf(v)); text != nil && info.Types[v].Value != nil {
			text.outside = text.outside || types.Unalias(info.TypeOf(v)).(*types.Named).Obj().Pkg() != pkg.Types
		}
	}
}

func (p *programPlan) compares(info *types.Info, x ast.Expr) {
	t := info.TypeOf(x)
	for list, ok := t.Underlying().(*types.Array); ok; list, ok = t.Underlying().(*types.Array) {
		t = list.Elem()
	}
	if text := p.textOf(t); text != nil {
		text.compared = true
	}
	if failure(t) {
		for _, text := range p.texts {
			text.compared = true
		}
	}
}

func (p *programPlan) onlyError() *types.Named {
	var only *types.Named
	for t := range p.texts {
		if types.Implements(t, types.Universe.Lookup("error").Type().Underlying().(*types.Interface)) {
			if only != nil {
				return nil
			}
			only = t
		}
	}
	return only
}

func (p *programPlan) libraryErrors(pkgs []*packages.Package, local map[*types.Package]bool) bool {
	for _, pkg := range pkgs {
		dropped := map[ast.Expr]bool{}
		for _, f := range pkg.Syntax {
			for n := range ast.Preorder(f) {
				switch v := n.(type) {
				case *ast.ExprStmt:
					dropped[v.X] = true
				case *ast.DeferStmt:
					dropped[v.Call] = true
				case *ast.CallExpr:
					fn := (&judge{Package: pkg}).callee(v)
					if fn == nil || fn.Pkg() == nil || local[fn.Pkg()] || dropped[v] {
						continue
					}
					for result := range fn.Signature().Results().Variables() {
						if failure(result.Type()) {
							return true
						}
					}
				case *ast.Ident:
					if o := pkg.TypesInfo.Uses[v]; isSentinel(o) && !local[o.Pkg()] {
						return true
					}
				}
			}
		}
	}
	return false
}

func (j *judge) showErrors(visible map[types.Object]bool) {
	if j.failure == nil || j.failure.Obj().Pkg() == j.Types {
		return
	}
	for x, tv := range j.TypesInfo.Types {
		if tv.Type == nil || tv.IsNil() {
			continue
		}
		results, many := tv.Type.(*types.Tuple)
		if failure(tv.Type) || many && slices.ContainsFunc(slices.Collect(results.Variables()), func(v *types.Var) bool { return failure(v.Type()) }) {
			visible[j.failure.Obj()] = true
		}
		if c, ok := x.(*ast.CallExpr); ok && j.showsError(c) {
			method, _, _ := types.LookupFieldOrMethod(j.failure, true, j.failure.Obj().Pkg(), "Error")
			visible[method] = true
		}
	}
}

func (j *judge) showsError(c *ast.CallExpr) bool {
	if s, ok := c.Fun.(*ast.SelectorExpr); ok && s.Sel.Name == "Error" && failure(j.TypesInfo.TypeOf(s.X)) {
		return true
	}
	fn := j.callee(c)
	outside := fn != nil && fn.Pkg() != nil && fn.Pkg() != j.Types && j.local[fn.Pkg().Path()] == ""
	return (outside || j.builtin(c) == "panic") && slices.ContainsFunc(c.Args, func(x ast.Expr) bool { return failure(j.TypesInfo.TypeOf(x)) })
}

func (j *judge) singleError(t types.Type) bool {
	named, _ := types.Unalias(t).(*types.Named)
	return named != nil && named == j.failure
}

func (j *judge) textMethod(d *ast.FuncDecl) {
	if d.Name.Name == "Error" && d.Body != nil && !j.calm(d.Body) {
		j.no(d, "an Error method may panic, and fmt would carry on")
	}
	if obj := j.TypesInfo.Defs[d.Name]; obj.Name() == "Format" {
		j.no(d, "a Format method changes how fmt prints it")
	}
}

func (j *judge) calm(body ast.Node) bool {
	for n := range ast.Preorder(body) {
		switch v := n.(type) {
		case *ast.IndexExpr, *ast.SliceExpr, *ast.StarExpr, *ast.TypeAssertExpr, *ast.ForStmt, *ast.FuncLit, *ast.GoStmt, *ast.DeferStmt:
			return false
		case *ast.SelectorExpr:
			if sel := j.TypesInfo.Selections[v]; sel != nil && sel.Indirect() {
				return false
			}
		case *ast.AssignStmt:
			if v.Tok == token.QUO_ASSIGN || v.Tok == token.REM_ASSIGN {
				return false
			}
		case *ast.BinaryExpr:
			if v.Op == token.QUO || v.Op == token.REM {
				return false
			}
		case *ast.CallExpr:
			if j.TypesInfo.Types[v.Fun].IsType() || j.builtin(v) == "len" {
				continue
			}
			switch j.functionName(v) {
			case "fmt.Sprintf", "strconv.Itoa":
			default:
				return false
			}
		}
	}
	return true
}

func (j *judge) textUse(x ast.Expr) {
	t := j.TypesInfo.TypeOf(x)
	switch p := j.parents[x].(type) {
	case *ast.IndexExpr:
		if p.X == x {
			return
		}
	case *ast.ParenExpr, *ast.ValueSpec, *ast.ReturnStmt, *ast.Field, *ast.CompositeLit, *ast.KeyValueExpr, *ast.CaseClause, *ast.SwitchStmt:
		return
	case *ast.AssignStmt:
		if p.Tok == token.ASSIGN || p.Tok == token.DEFINE {
			return
		}
	case *ast.BinaryExpr:
		if p.Op == token.EQL || p.Op == token.NEQ {
			return
		}
	case *ast.SelectorExpr:
		if p.Sel == x {
			return
		}
		if sel := j.TypesInfo.Selections[p]; sel != nil && sel.Kind() == types.MethodVal && j.isFunction(p) {
			return
		}
	case *ast.CallExpr:
		if j.TypesInfo.Types[p.Fun].IsType() {
			return
		}
		if fn := j.callee(p); fn != nil && fn.Pkg() != nil && (fn.Pkg() == j.Types || j.local[fn.Pkg().Path()] != "") {
			return
		}
	}
	j.no(x, "a text type with methods is used as plain text, "+t.String())
}

func (j *judge) singleErrorIs(c *ast.CallExpr) {
	for m := range j.failure.Methods() {
		if m.Name() == "Is" || m.Name() == "Unwrap" {
			j.no(c, "errors.Is may call a method of the program's own error")
		}
	}
}

func (j *judge) tupleStore(c *ast.CallExpr, tuple *types.Tuple) {
	var to []types.Type
	switch p := j.parents[c].(type) {
	case *ast.AssignStmt:
		for _, x := range p.Lhs {
			to = append(to, j.TypesInfo.TypeOf(x))
		}
	case *ast.ReturnStmt:
		for n := j.parents[p]; n != nil; n = j.parents[n] {
			if f, ok := n.(*ast.FuncDecl); ok {
				for v := range j.TypesInfo.Defs[f.Name].(*types.Func).Signature().Results().Variables() {
					to = append(to, v.Type())
				}
			}
		}
	}
	for i, t := range to {
		if failure(t) && i < tuple.Len() && !failure(tuple.At(i).Type()) {
			j.no(c, "a call's result becomes an error on the way out")
		}
	}
}

func (j *judge) copies(t types.Type) bool {
	text := j.textOf(t)
	if j.failure != nil && failure(t) {
		text = j.textOf(j.failure)
	}
	return text != nil && !text.built
}

func (e *writer) textDeclaration(name, prefix string, text *textType) string {
	derives := []string{"Clone"}
	inner := "String"
	switch {
	case !text.built:
		derives = append(derives, "Copy")
		inner = "&'static str"
	case text.named:
		inner = "std::borrow::Cow<'static, str>"
	}
	if text.zeroed {
		derives = append(derives, "Default")
	}
	if text.compared {
		derives = append(derives, "PartialEq")
	}
	if text.switched && !text.built {
		derives = append(derives, "Eq")
	}
	if text.outside {
		inner = "pub " + inner
	}
	return "#[derive(" + strings.Join(derives, ", ") + ")]\n" + prefix + "struct " + name + "(" + inner + ");\n"
}

func (e *writer) textLiteral(t types.Type, value string) string {
	literal, text := rules.TextLiteral(value), e.textOf(t)
	switch {
	case !text.built:
	case text.named:
		literal = "std::borrow::Cow::Borrowed(" + literal + ")"
	default:
		literal += ".to_string()"
	}
	return e.rust(t) + "(" + literal + ")"
}

func (e *writer) textConversion(c *ast.CallExpr) string {
	to, from := e.typ(c), e.typ(c.Args[0])
	source, target := e.textOf(from), e.textOf(to)
	if types.Identical(to, from) || source == nil && target == nil {
		return ""
	}
	var value rustExpr
	if source != nil {
		value = e.expr(c.Args[0]).field("0")
		if source.built && !source.named {
			value = value.method("clone")
		} else {
			value = value.method("to_string")
		}
	} else {
		value = e.value(c.Args[0])
	}
	if target == nil {
		return value.code
	}
	if target.named {
		value = value.method("into")
	}
	return e.rust(to) + "(" + value.code + ")"
}

func (e *writer) wordsOf(x ast.Expr) (string, *textType) {
	c, ok := ast.Unparen(x).(*ast.CallExpr)
	if !ok || e.kept(x) != "" || !e.TypesInfo.Types[c.Fun].IsType() || e.TypesInfo.Types[c].Value != nil || e.textOf(e.typ(c)) != nil {
		return "", nil
	}
	text := e.textOf(e.typ(c.Args[0]))
	if text == nil {
		return "", nil
	}
	return e.expr(c.Args[0]).field("0").code, text
}

func (e *writer) compareWords(v *ast.BinaryExpr) rustExpr {
	side := func(x ast.Expr) (rustExpr, bool) {
		if words, _ := e.wordsOf(x); words != "" {
			return atom(words), true
		}
		if form := e.holding(x).form; form == reference || form == guarded {
			return e.expr(x).prefix("*"), false
		}
		return e.expr(x), false
	}
	left, one := side(v.X)
	right, two := side(v.Y)
	if !one && !two {
		return rustExpr{}
	}
	return left.combine(v.Op, right)
}

func (e *writer) receiver(v *types.Var) string {
	if namedRows(v.Type()) {
		return e.reference(v) + "self"
	}
	if text := e.textOf(v.Type()); text != nil {
		if text.built {
			if e.assigns(e.fn.Node, v) {
				e.no(v, "a method replaces the text it is called on")
			}
			e.borrows[v] = byRef
			return "&self"
		}
		return e.changeable(v) + "self"
	}
	if e.lentPointer(v.Type()) {
		return e.reference(v) + "self"
	}
	if e.lent[v] || e.lendsShared(v) || e.sharedPointer(v.Type()) && e.pointsInside(v) {
		return "&self"
	}
	if e.sharedPointer(v.Type()) {
		e.uses("Rc")
		return e.changeable(v) + "self: Rc<Self>"
	}
	return e.changeable(v) + "self"
}

func (e *writer) compareFailures(v *ast.BinaryExpr) rustExpr {
	if e.failure == nil || !failure(e.typ(v.X)) && !failure(e.typ(v.Y)) {
		return rustExpr{}
	}
	borrows := e.holding(v.X).form == reference || e.holding(v.Y).form == reference
	side := func(x ast.Expr) rustExpr {
		s := e.expr(x)
		switch {
		case e.holding(x).form == reference:
			return atom("Some(" + s.code + ")")
		case !failure(e.typ(x)) && borrows:
			return atom("Some(" + s.prefix("&").code + ")")
		case !failure(e.typ(x)):
			return atom("Some(" + e.plainValue(x).code + ")")
		case borrows:
			return s.method("as_ref")
		}
		return s
	}
	return side(v.X).combine(v.Op, side(v.Y))
}

func (e *writer) describeOnly(x ast.Expr) string {
	s := e.expr(x).code
	if !e.copies(e.failure) {
		s += ".as_ref()"
	}
	return s + `.map_or("<nil>".to_string(), |err| ` + e.failureText("err") + ")"
}

func (e *writer) failureText(s string) string {
	method, _, _ := types.LookupFieldOrMethod(e.failure, true, e.failure.Obj().Pkg(), "Error")
	return s + "." + e.rustName(method) + "()"
}
