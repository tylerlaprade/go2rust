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

func (e *writer) typ(x ast.Expr) types.Type { return e.TypesInfo.TypeOf(x) }

func (e *writer) values(xs []ast.Expr) []string {
	var args []string
	for _, x := range xs {
		args = append(args, e.value(x))
	}
	return args
}

func (e *writer) value(x ast.Expr) string {
	if e.singleError(e.typ(x)) && e.errorDestination(x) {
		return "Some(" + e.plainValue(x) + ")"
	}
	return e.wrapped(x, e.plainValue(x))
}

func (e *writer) plainValue(x ast.Expr) string {
	if star, ok := ast.Unparen(x).(*ast.StarExpr); ok && e.refers(star.X) && !e.hasMethod(e.typ(x), "clone") {
		return e.certain(star.X, e.expr(star.X)) + ".clone()"
	}
	s := e.expr(x)
	tv := e.TypesInfo.Types[x]
	if tv.Value != nil && e.textOf(tv.Type) != nil {
		return s
	}
	if tv.Value != nil && tv.Value.Kind() == constant.String {
		if constant.StringVal(tv.Value) == "" {
			return "String::new()"
		}
		return s + ".to_string()"
	}
	if e.holding(x).form == fixed {
		return s + ".to_string()"
	}
	if e.lastUse(x) {
		return s
	}
	if at := e.boundAt(x); at != nil {
		return e.passBound(x, at, s)
	}
	if e.lentPointer(tv.Type) || e.refers(x) {
		return s
	}
	if tv.Addressable() && e.pathKind(x) != notPath {
		return s + ".clone()"
	}
	if tv.Addressable() && e.clone(tv.Type) && !e.byteValue(x) && !e.isArgIndex(x) {
		return e.cloned(tv.Type, s, e.ref(x))
	}
	if e.holding(x).form == guarded {
		return "*" + s
	}
	return s
}

func (e *writer) cloned(t types.Type, place, ref string) string {
	if e.hasMethod(t, "clone") {
		return "Clone::clone(" + ref + ")"
	}
	return place + ".clone()"
}

func (e *writer) ref(x ast.Expr) string {
	if name := e.kept(x); name != "" {
		return "&" + name
	}
	if words, text := e.wordsOf(x); words != "" {
		switch {
		case !text.built:
			return words
		case text.named:
			return "&*" + words
		}
		return "&" + words
	}
	s := e.expr(x)
	if tv := e.TypesInfo.Types[x]; tv.Value != nil && tv.Value.Kind() == constant.String {
		return s
	}
	switch h := e.holding(x); {
	case h.form == guarded:
		return "&*" + s
	case h.lent():
		return s
	}
	return "&" + s
}

func (e *writer) numberInContext(x ast.Expr) bool {
	if e.startsStatic(x) {
		return true
	}
	switch p := e.parents[x].(type) {
	case *ast.BinaryExpr:
		if loop, ok := e.parents[p].(*ast.ForStmt); ok && p == loop.Cond && e.ranges[loop] != nil {
			return false
		}
		if p.Op == token.SHL || p.Op == token.SHR {
			return p.Y == x && fits(e.TypesInfo.Types[x].Value, types.Typ[types.Int32])
		}
		if p.X == x && (p.Op == token.QUO || p.Op == token.REM) {
			return false
		}
		return e.TypesInfo.Types[p.X].Value == nil || e.TypesInfo.Types[p.Y].Value == nil
	case *ast.CaseClause:
		return true
	case *ast.AssignStmt:
		if loop, ok := e.parents[p].(*ast.ForStmt); ok && e.ranges[loop] != nil && loop.Init == p {
			return false
		}
		if len(p.Lhs) != 1 && (p.Tok != token.DEFINE || !e.apart(p.Lhs, p.Rhs)) || p.Tok == token.SHL_ASSIGN || p.Tok == token.SHR_ASSIGN {
			return false
		}
		id, ok := p.Lhs[0].(*ast.Ident)
		return !ok || id.Name != "_"
	case *ast.CompositeLit:
		switch e.typ(p).Underlying().(type) {
		case *types.Struct:
			return true
		}
		switch to := e.parents[p].(type) {
		case *ast.AssignStmt, *ast.ValueSpec, *ast.ReturnStmt:
			return true
		case *ast.CallExpr:
			return e.ownFunction(e.callee(to))
		}
	case *ast.KeyValueExpr:
		lit, ok := e.parents[p].(*ast.CompositeLit)
		if !ok {
			return false
		}
		switch e.typ(lit).Underlying().(type) {
		case *types.Struct:
			return true
		case *types.Map:
			switch e.parents[lit].(type) {
			case *ast.AssignStmt, *ast.ValueSpec, *ast.ReturnStmt:
				return true
			}
		}
	case *ast.ValueSpec, *ast.ReturnStmt:
		return true
	case *ast.CallExpr:
		if e.builtin(p) == "append" || e.functionName(p) == "math/rand.Intn" || e.functionName(p) == "math/rand.Rand.Intn" {
			return true
		}
		if e.ownFunction(e.callee(p)) {
			return true
		}
	}
	return false
}

func (e *writer) namedConstant(x ast.Expr) *types.Const {
	var id *ast.Ident
	switch x := x.(type) {
	case *ast.Ident:
		id = x
	case *ast.SelectorExpr:
		id = x.Sel
	default:
		return nil
	}
	c, ok := e.TypesInfo.Uses[id].(*types.Const)
	if !ok || c.Pkg() == nil || c.Pkg() != e.Package.Types && e.local[c.Pkg().Path()] == "" || !representable(c) {
		return nil
	}
	return c
}

func (e *writer) constantNameAs(x ast.Expr, t types.Type) string {
	c := e.namedConstant(ast.Unparen(x))
	if c == nil || !types.Identical(types.Default(c.Type()), t) && (!is(c.Type(), types.IsInteger) || !fits(c.Val(), t)) {
		return ""
	}
	e.constants[c] = true
	return e.constantAs(x, c, t)
}

func (e *writer) constantName(x ast.Expr) string {
	c := e.namedConstant(x)
	if c == nil || !types.Identical(types.Default(c.Type()), types.Default(e.typ(x))) {
		return ""
	}
	e.constants[c] = true
	return e.name(c)
}

func (e *writer) expr(x ast.Expr) string {
	if name := e.kept(x); name != "" {
		return name
	}
	tv := e.TypesInfo.Types[x]
	if tv.Value != nil {
		if e.durations && duration(tv.Type) {
			return e.constantWait(x)
		}
		if name := e.constantNameAs(x, types.Default(tv.Type)); name != "" {
			return name
		}
		if lit, ok := ast.Unparen(x).(*ast.BasicLit); ok && lit.Kind == token.CHAR {
			if text := e.characterValue(lit); text != "" {
				return text
			}
		}
		if e.textOf(tv.Type) != nil {
			return e.textLiteral(tv.Type, constant.StringVal(tv.Value))
		}
		if text := e.constantOperation(x, types.Default(tv.Type), e.numberInContext(x)); text != "" {
			return text
		}
		if is(tv.Type, types.IsInteger|types.IsFloat) && e.numberInContext(x) {
			return bareNumber(tv.Value, tv.Type)
		}
		if tv.Value.Kind() == constant.String && writtenOnLines(x) {
			return linesLiteral(constant.StringVal(tv.Value))
		}
		return literal(tv.Value, tv.Type)
	}
	switch v := x.(type) {
	case *ast.Ident:
		if at := e.bound[v]; at != nil {
			return e.boundName(at)
		}
		if tv.IsNil() && e.sharedPointer(tv.Type) {
			return "None"
		}
		if tv.IsNil() {
			return e.nilValue(v)
		}
		if obj := e.TypesInfo.ObjectOf(v); isSentinel(obj) {
			return "Some(" + e.name(obj) + "())"
		}
		obj := e.TypesInfo.ObjectOf(v)
		if e.shared(obj) || e.startUp.late[obj] {
			return "(*" + e.name(obj) + ")"
		}
		return e.name(obj)
	case *ast.ParenExpr:
		if e.lentWhole(v) {
			return e.expr(v.X)
		}
		return "(" + e.expr(v.X) + ")"
	case *ast.SliceExpr:
		return e.sliced(v)
	case *ast.IndexExpr:
		if e.isArgList(v.X) {
			return e.library("env") + "::args_os().nth(" + e.index(v.Index) + ").unwrap()"
		}
		if item := e.items[v]; item != "" {
			return item
		}
		if e.view(v.X) {
			return e.expr(v.X) + "[" + e.index(v.Index) + "].get()"
		}
		if e.slotAt(v) != nil {
			return e.expr(v.X) + "[" + e.ref(v.Index) + "]"
		}
		if m, ok := e.typ(v.X).Underlying().(*types.Map); ok {
			copy := "copied"
			if e.needsClone(m.Elem()) {
				copy = "cloned"
			}
			read := e.expr(v.X) + ".get(" + e.ref(v.Index) + ")." + copy + "()"
			if _, pair := tv.Type.(*types.Tuple); pair {
				return read + ".map_or_else(Default::default, |v| (v, true))"
			}
			return read + ".unwrap_or_default()"
		}
		return e.expr(v.X) + "[" + e.index(v.Index) + "]"
	case *ast.SelectorExpr:
		if obj := e.TypesInfo.Uses[v.Sel]; isSentinel(obj) {
			if e.local[obj.Pkg().Path()] != "" {
				return "Some(" + e.name(obj) + "())"
			}
			return "Some(" + e.parseCause(obj.Name()) + ")"
		}
		if obj := e.variable(v); obj != nil {
			if e.startUp.late[obj] {
				return "(*" + e.name(obj) + ")"
			}
			return e.name(obj)
		}
		if at := e.bound[v]; at != nil {
			return e.boundName(at)
		}
		if at := e.locks.through[v]; at != nil {
			return e.lockedPlace(at)
		}
		if e.projectedField(v) != nil {
			return e.recordPlace(v) + ".get()"
		}
		sel := e.TypesInfo.Selections[v]
		return e.fields(e.base(v.X), sel.Recv(), sel.Index())
	case *ast.CompositeLit:
		if e.sharedPointer(tv.Type) {
			return e.newShared(e.composite(v))
		}
		return e.composite(v)
	case *ast.CallExpr:
		if e.used.reads[v] {
			return e.cellRead(v.Fun.(*ast.SelectorExpr))
		}
		return e.apply(v)
	case *ast.StarExpr:
		if e.lentPointer(e.typ(v.X)) {
			return e.whole(v.X)
		}
		if e.record(e.typ(v)) || e.sharedPointer(e.typ(v.X)) {
			return "(" + e.starred(v.X) + ")"
		}
		return e.expr(v.X) + ".get()"
	case *ast.UnaryExpr:
		if v.Op == token.AND {
			if e.sharedPointer(tv.Type) {
				return e.newPointer(v)
			}
			if e.lentPointer(tv.Type) {
				if e.holding(v.X).form == reference {
					return e.cloned(e.typ(v.X), e.expr(v.X), e.expr(v.X))
				}
				return e.expr(v.X)
			}
			switch x := ast.Unparen(v.X).(type) {
			case *ast.IndexExpr:
				e.methods.pointer = true
				return e.expr(x.X) + ".pointer(" + e.index(x.Index) + ")"
			case *ast.Ident:
				return e.name(e.TypesInfo.ObjectOf(x)) + ".clone()"
			case *ast.SelectorExpr:
				return e.recordPlace(x) + ".clone()"
			}
		}
		a := e.expr(v.X)
		switch v.Op {
		case token.ADD:
			return a
		case token.SUB:
			if is(tv.Type, types.IsUnsigned) {
				return a + ".wrapping_neg()"
			}
			return e.grouped(v, token.NOT, "-"+a)
		case token.XOR, token.NOT:
			return e.grouped(v, token.NOT, "!"+a)
		}
	case *ast.BinaryExpr:
		if e.comparesFileText(v) {
			return e.comparedBytes(v)
		}
		if e.byteValue(v) {
			return "&" + joinedBytes(e.byteParts(v, asSlice))
		}
		if tested := e.provenChain(v); tested != "" {
			return tested
		}
		if at := e.slotAt(besideNil(e.TypesInfo, v)); at != nil {
			if v.Op == token.EQL {
				return "(!" + e.membership(at) + ")"
			}
			return e.membership(at)
		}
		if e.sharedPointer(e.typ(v.X)) || e.sharedPointer(e.typ(v.Y)) {
			return e.comparePointers(v)
		}
		if e.pointer(e.typ(v.X)) && (!e.elementPointers || e.record(e.typ(v.X))) {
			prefix := ""
			if v.Op == token.NEQ {
				prefix = "!"
			}
			return prefix + "Rc::ptr_eq(&" + e.expr(v.X) + ", &" + e.expr(v.Y) + ")"
		}
		if err := e.errorCheck(v); err != "" {
			return err
		}
		if err := e.compareFailures(v); err != "" {
			return err
		}
		if e.textOf(e.typ(v.X)) != nil {
			return e.infix(v, e.bare(v.X), e.bare(v.Y), nil)
		}
		if e.unsigned[e.object(v.X)] || e.unsigned[e.object(v.Y)] {
			return e.grouped(v, v.Op, e.index(v.X)+" "+v.Op.String()+" "+e.index(v.Y))
		}
		if length := e.compareLength(v); length != "" {
			return length
		}
		if is(e.typ(v.X), types.IsString) {
			if v.Op == token.ADD {
				return e.sum(v)
			}
			if empty := e.emptyComparison(v); empty != "" {
				return empty
			}
			if words := e.compareWords(v); words != "" {
				return words
			}
		}
		if !is(e.typ(v.X), types.IsString) {
			return e.infix(v, e.bare(v.X), e.bare(v.Y), e.TypesInfo.Types[v.Y].Value)
		}
		left, right := e.expr(v.X), e.expr(v.Y)
		if one, two := e.holding(v.X).form, e.holding(v.Y).form; one != two && !e.comparesSystemText(v) {
			if one != fixed {
				left += ".as_str()"
			}
			if two != fixed {
				right += ".as_str()"
			}
		}
		return e.infix(v, left, right, e.TypesInfo.Types[v.Y].Value)
	}
	panic(fmt.Sprintf("plain: unchecked expression %T", x))
}

func (e *writer) infix(v *ast.BinaryExpr, left, right string, k constant.Value) string {
	t := e.typ(v.X)
	text := binary(v.Op, t, left, right, k)
	if wrapsDivision(v.Op, t, k) {
		return text
	}
	return e.grouped(v, v.Op, text)
}

func binary(op token.Token, t types.Type, left, right string, k constant.Value) string {
	if wrapsDivision(op, t, k) {
		if strings.HasPrefix(left, "*") {
			left = "(" + left + ")"
		}
		if op == token.QUO {
			return left + ".wrapping_div(" + right + ")"
		}
		return left + ".wrapping_rem(" + right + ")"
	}
	if op == token.AND_NOT {
		return left + " & !" + right
	}
	return left + " " + op.String() + " " + right
}

func (e *writer) fields(s string, t types.Type, path []int) string {
	for _, i := range path {
		if p, ok := t.Underlying().(*types.Pointer); ok {
			t = p.Elem()
		}
		field := t.Underlying().(*types.Struct).Field(i)
		s += "." + e.name(field)
		t = field.Type()
	}
	return s
}

func (e *writer) index(x ast.Expr) string {
	cast := func(text string) string {
		if e.beforeAngle(x) {
			return "(" + text + " as usize)"
		}
		return text + " as usize"
	}
	if k := e.TypesInfo.Types[x].Value; k != nil {
		text := e.constantNameAs(x, types.Default(e.typ(x)))
		if text == "" {
			text = e.constantOperation(x, types.Default(e.typ(x)), true)
		}
		switch {
		case text == "":
			return constant.ToInt(k).ExactString()
		case is(e.typ(x), types.IsInteger) && types.Identical(types.Default(e.typ(x)), types.Typ[types.Uint]) || !e.namesAConstant(x):
			return text
		}
		return cast(text)
	}
	if e.unsigned[e.object(x)] {
		return e.expr(x)
	}
	if name := e.kept(x); name != "" && !types.Identical(e.typ(x), types.Typ[types.Uint]) {
		return cast(name)
	}
	if sub, ok := ast.Unparen(x).(*ast.BinaryExpr); ok && sub.Op == token.SUB && e.builtin(sub.X) == "len" && e.between(sub.Y, 1, 1) {
		return e.index(sub.X) + " - 1"
	}
	if e.builtin(x) == "len" {
		return e.lengthOf(x.(*ast.CallExpr).Args[0])
	}
	if e.builtin(x) == "cap" {
		e.methods.capacity = true
		return e.expr(x.(*ast.CallExpr).Args[0]) + ".capacity()"
	}
	a := e.expr(x)
	if types.Identical(e.typ(x), types.Typ[types.Uint]) {
		return a
	}
	return cast(a)
}

func (e *writer) composite(x *ast.CompositeLit) string {
	t := e.typ(x)
	if p, ok := t.(*types.Pointer); ok {
		t = p.Elem()
	}
	var items []string
	switch v := t.Underlying().(type) {
	case *types.Struct:
		value, left := e.locks.lockOf(t), v.NumFields()
		if value != nil {
			left--
		}
		for i, expr := range x.Elts {
			if e.locks.covered[expr] {
				continue
			}
			field := v.Field(i)
			if kv, ok := expr.(*ast.KeyValueExpr); ok {
				field = e.TypesInfo.Uses[kv.Key.(*ast.Ident)].(*types.Var)
				expr = kv.Value
			}
			val := e.value(expr)
			if value != nil {
				e.uses("Mutex")
				val = "Mutex::new(" + val + ")"
			} else if e.record(t) {
				val = e.cell(field, val)
			} else if e.cells[field.Origin()] {
				val = e.cellKind(field.Origin().Type()) + "::new(" + val + ")"
			}
			items = append(items, e.name(field)+": "+val)
		}
		if len(items) < left && len(e.ownLinks(t))+len(e.ownBranches(t)) > 0 {
			items = e.everyField(t, items)
		}
		if len(items) < left {
			items = append(items, "..Default::default()")
		}
		return e.grouped(x, token.STRUCT, e.literalPath(x, t)+" { "+strings.Join(items, ", ")+" }")
	case *types.Map:
		e.maps = true
		if len(x.Elts) == 0 {
			return "HashMap::new()"
		}
		for _, expr := range x.Elts {
			kv := expr.(*ast.KeyValueExpr)
			items = append(items, "("+e.value(kv.Key)+", "+e.value(kv.Value)+")")
		}
		return "HashMap::from([" + strings.Join(items, ", ") + "])"
	case *types.Array:
		if len(x.Elts) == 0 {
			if e.startsStatic(x) && !e.needsClone(t) {
				return e.fixedZero(t)
			}
			if !long(t) {
				return "<" + e.rust(t) + ">::default()"
			}
			return e.zero(t)
		}
		return e.elements(x, v.Elem(), v.Len())
	case *types.Slice:
		return e.elements(x, v.Elem(), e.length(x))
	}
	panic(fmt.Sprintf("plain: unchecked literal %s", t))
}

func (e *writer) elements(x *ast.CompositeLit, elem types.Type, length int64) string {
	items := make([]string, length)
	reordered := false
	next := 0
	for _, el := range x.Elts {
		if pair, ok := el.(*ast.KeyValueExpr); ok {
			pos, _ := constant.Int64Val(constant.ToInt(e.TypesInfo.Types[pair.Key].Value))
			if int(pos) < next {
				reordered = true
				break
			}
			next = int(pos)
		}
		next++
	}
	i := 0
	var pre strings.Builder
	for _, expr := range x.Elts {
		if kv, ok := expr.(*ast.KeyValueExpr); ok {
			n, _ := constant.Int64Val(constant.ToInt(e.TypesInfo.Types[kv.Key].Value))
			i = int(n)
			expr = kv.Value
		}
		s := e.value(expr)
		if reordered && e.TypesInfo.Types[expr].Value == nil && !e.startsStatic(expr) {
			name := e.temp("element", "item", "value")
			fmt.Fprintf(&pre, "let %s = %s;\n", name, s)
			s = name
		}
		items[i] = rules.CommentMark(expr.Pos()) + s + ",\n" + rules.TrailingMark(expr.Pos(), expr.End())
		i++
	}
	for i, v := range items {
		if v == "" {
			zero := e.zero(elem)
			if e.startsStatic(x) {
				zero = e.fixedZero(elem)
			}
			items[i] = zero + ", "
		}
	}
	array := "[" + strings.Join(items, "") + "]"
	if _, ok := e.typ(x).Underlying().(*types.Slice); ok {
		array = "vec!" + array
	}
	if pre.Len() > 0 {
		return "{ " + pre.String() + array + " }"
	}
	return array
}

func (e *writer) apply(c *ast.CallExpr) string {
	if e.TypesInfo.Types[c.Fun].IsType() {
		x := c.Args[0]
		if converted := e.textConversion(c); converted != "" {
			return converted
		}
		if types.Identical(e.typ(x).Underlying(), e.typ(c).Underlying()) {
			return e.value(x)
		}
		if e.byteLetter(c) {
			return e.letter(c) + ".to_string()"
		}
		return e.grouped(c, token.TYPE, e.value(x)+" as "+e.rust(e.typ(c)))
	}
	if name := e.builtin(c); name != "" {
		switch name {
		case "cap":
			e.methods.capacity = true
			return e.grouped(c, token.TYPE, e.expr(c.Args[0])+".capacity() as isize")
		case "len":
			return e.grouped(c, token.TYPE, e.lengthOf(c.Args[0])+" as isize")
		case "make":
			switch t := e.typ(c).Underlying().(type) {
			case *types.Map:
				e.maps = true
				return "HashMap::new()"
			case *types.Slice:
				if len(c.Args) == 3 {
					return "Vec::with_capacity(" + e.index(c.Args[2]) + ")"
				}
				if e.between(c.Args[1], 0, 0) {
					return "vec![]"
				}
				return "vec![" + e.zero(t.Elem()) + "; " + e.index(c.Args[1]) + "]"
			}
		case "panic":
			return e.panic(c)
		case "print", "println":
			return e.errorWords(c)
		case "delete":
			return e.expr(c.Args[0]) + ".remove(" + e.ref(c.Args[1]) + ")"
		}
	}
	if err := e.boxes.words[c]; err != nil && e.failure != nil {
		return e.failureText(e.expr(err))
	} else if err != nil {
		return e.expr(err) + ".to_string()"
	}
	var name, first string
	switch f := calledName(c).(type) {
	case *ast.Ident:
		name = e.name(e.TypesInfo.Uses[f]) + e.chosenTypes(c)
	case *ast.SelectorExpr:
		obj := e.TypesInfo.Uses[f.Sel]
		if e.handles[c] {
			return e.libraryCall(e.functionName(c), c)
		}
		if sel := e.TypesInfo.Selections[f]; sel != nil {
			if sel.Kind() == types.MethodExpr {
				name = e.typePath(sel.Recv()) + "::" + e.name(obj)
			} else {
				fn := declared(obj).(*types.Func)
				receiver := e.receiverOf(c, f)
				if e.hiddenByRust(f, fn) {
					name, first = e.typePath(receiverType(fn))+"::"+e.name(obj), receiver.exact
				} else {
					name = receiver.place + "." + e.name(obj)
				}
			}
		} else {
			if e.local[obj.Pkg().Path()] == "" {
				return e.libraryCall(e.functionName(c), c)
			}
			name = e.name(obj) + e.chosenTypes(c)
		}
	default:
		panic(fmt.Sprintf("plain: unchecked call %T", f))
	}
	if c == e.leading.call && e.leading.code != "" {
		return e.leading.code
	}
	before, args := e.heldArguments(c)
	if first != "" {
		args = strings.TrimSuffix(first+", "+args, ", ")
	}
	call := name + "(" + args + ")"
	if c == e.leading.call {
		e.leading.before, e.leading.code = before, call
		return call
	}
	if _, alone := e.parents[c].(*ast.ExprStmt); alone || before == "" {
		return before + call
	}
	return "{ " + before + call + " }"
}

func (e *writer) compareLength(v *ast.BinaryExpr) string {
	if !slices.Contains([]token.Token{token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ}, v.Op) {
		return ""
	}
	x, y, op := v.X, v.Y, v.Op
	if e.builtin(y) == "len" && e.builtin(x) != "len" {
		x, y = y, x
		switch op {
		case token.GTR:
			op = token.LSS
		case token.LSS:
			op = token.GTR
		case token.LEQ:
			op = token.GEQ
		case token.GEQ:
			op = token.LEQ
		}
	}
	if e.builtin(x) != "len" || e.kept(x) != "" || e.TypesInfo.Types[x].Value != nil {
		return ""
	}
	if e.isArgList(x.(*ast.CallExpr).Args[0]) {
		if e.positiveBound(y) {
			return e.grouped(v, v.Op, e.index(x)+" "+op.String()+" "+e.index(y))
		}
		return ""
	}
	list, length := e.measured(x.(*ast.CallExpr).Args[0]), e.lengthOf(x.(*ast.CallExpr).Args[0])
	if e.builtin(y) == "len" && e.TypesInfo.Types[y].Value == nil {
		if e.isArgList(y.(*ast.CallExpr).Args[0]) {
			return ""
		}
		return e.grouped(v, v.Op, length+" "+op.String()+" "+e.lengthOf(y.(*ast.CallExpr).Args[0]))
	}
	k := e.TypesInfo.Types[y].Value
	if k == nil || constant.Sign(k) < 0 {
		return ""
	}
	n := constant.ToInt(k).ExactString()
	if n == "0" {
		switch op {
		case token.EQL, token.LEQ:
			return list + ".is_empty()"
		case token.NEQ, token.GTR:
			return "!" + list + ".is_empty()"
		}
	}
	if n == "1" {
		switch op {
		case token.LSS:
			return list + ".is_empty()"
		case token.GEQ:
			return "!" + list + ".is_empty()"
		}
	}
	return e.grouped(v, v.Op, length+" "+op.String()+" "+n)
}

func (e *writer) nilValue(x ast.Expr) string {
	if wanted := e.wanted(x); wanted != nil {
		switch wanted.Underlying().(type) {
		case *types.Slice:
			return "vec![]"
		case *types.Map:
			return "Default::default()"
		}
	}
	return "None"
}

func (e *writer) wanted(x ast.Expr) types.Type {
	at := e.parents[x]
	for {
		group, ok := at.(*ast.ParenExpr)
		if !ok {
			break
		}
		x, at = group, e.parents[group]
	}
	beside := func(to, from []ast.Expr) types.Type {
		if i := slices.Index(from, x); i >= 0 && len(to) == len(from) {
			return e.typ(to[i])
		}
		return nil
	}
	switch at := at.(type) {
	case *ast.AssignStmt:
		return beside(at.Lhs, at.Rhs)
	case *ast.ValueSpec:
		return beside(identsOf(at.Names), at.Values)
	case *ast.CompositeLit:
		return e.partType(at, slices.Index(at.Elts, x), nil)
	case *ast.KeyValueExpr:
		if literal, ok := e.parents[at].(*ast.CompositeLit); ok && at.Value == x {
			return e.partType(literal, -1, at.Key)
		}
	case *ast.CallExpr:
		if e.builtin(at) == "append" {
			if list := borrowedList(e.typ(at)); list != nil {
				return list.Elem()
			}
		}
		if fn := e.callee(at); fn != nil {
			if i := slices.Index(at.Args, x); i >= 0 && i < fn.Signature().Params().Len() {
				return fn.Signature().Params().At(i).Type()
			}
		}
	case *ast.ReturnStmt:
		if rs := e.fn.Sig.Results(); len(at.Results) == rs.Len() {
			return rs.At(slices.Index(at.Results, x)).Type()
		}
	}
	return nil
}

func (e *writer) partType(literal *ast.CompositeLit, i int, key ast.Expr) types.Type {
	t := e.typ(literal).Underlying()
	if p, ok := t.(*types.Pointer); ok {
		t = p.Elem().Underlying()
	}
	switch v := t.(type) {
	case *types.Struct:
		if key != nil {
			return e.TypesInfo.Uses[key.(*ast.Ident)].Type()
		}
		return v.Field(i).Type()
	case *types.Slice:
		return v.Elem()
	case *types.Array:
		return v.Elem()
	case *types.Map:
		return v.Elem()
	}
	return nil
}
