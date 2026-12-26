package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"slices"

	"go2rust/facts"

	"golang.org/x/tools/go/packages"
)

type pointerRead struct {
	pointer string
	typ     types.Type
	at      token.Pos
}

type lastBlock struct {
	info      *types.Info
	line      func(token.Pos) int
	stores    bool
	reads     []pointerRead
	unsettled []pointerRead
	early     []pointerRead
	ended     bool
	checks    bool
}

func linesOfReads(p *packages.Package) map[token.Pos]token.Pos {
	line := func(at token.Pos) int { return p.Fset.PositionFor(at, false).Line }
	placer := readPlacer{line, map[token.Pos]token.Pos{}}
	for _, file := range p.Syntax {
		ast.Inspect(file, func(n ast.Node) bool {
			if s, ok := n.(*ast.AssignStmt); ok && s.Tok != token.DEFINE && line(s.Pos()) != line(s.End()) {
				placer.assignment(p.TypesInfo, s)
			}
			return true
		})
	}
	return placer.lines
}

type readPlacer struct {
	line  func(token.Pos) int
	lines map[token.Pos]token.Pos
}

func (p readPlacer) place(read, at token.Pos) {
	if at.IsValid() && p.line(at) == p.line(read) {
		at = read
	}
	if before, placed := p.lines[read]; placed && before != at {
		at = token.NoPos
	}
	p.lines[read] = at
}

func (p readPlacer) assignment(info *types.Info, s *ast.AssignStmt) {
	stored := lastBlock{info: info, line: p.line, stores: true}
	for _, l := range s.Lhs {
		stored.expr(l)
	}
	value := lastBlock{info: info, line: p.line}
	if slice, added := stored.appended(s); slice != nil {
		grown := lastBlock{info: info, line: p.line, stores: true}
		grown.expr(slice)
		if types.ExprString(ast.Unparen(slice)) == types.ExprString(ast.Unparen(s.Lhs[0])) {
			for i, r := range stored.reads {
				p.place(r.at, grown.reads[i].at)
			}
		}
		for _, x := range added {
			value.expr(x)
		}
		p.disagree(grown.reads, value.reads)
		return
	}
	if len(stored.reads) == 0 {
		return
	}
	if s.Tok != token.ASSIGN {
		value.expr(s.Rhs[0])
		for _, r := range stored.reads {
			if p.elsewhere(r, value.unsettled) {
				p.place(r.at, token.NoPos)
			}
		}
		if stored.checks {
			p.disagree(stored.reads, append(value.unsettled, value.early...))
		}
		return
	}
	for i, r := range s.Rhs {
		value.expr(r)
		if l := s.Lhs[i]; len(s.Lhs) == len(s.Rhs) && info.TypeOf(l) != nil && types.IsInterface(info.TypeOf(l)) {
			value.boxed(info.TypeOf(r))
		}
	}
	several := len(s.Lhs) > 1
	p.reads(&stored, &value, several, !several && len(stored.reads) == 1 && !stored.checks)
}

func (p readPlacer) reads(stored, value *lastBlock, several, onlyStores bool) {
	first := stored.reads[0].at
	for _, r := range value.unsettled {
		if p.line(r.at) != p.line(first) {
			p.place(r.at, token.NoPos)
		}
	}
	others := false
	for _, r := range value.reads {
		_, same := stored.at(r)
		others = others || !same && p.line(r.at) != p.line(first)
	}
	for _, r := range value.reads {
		at, same := stored.at(r)
		switch {
		case !same && onlyStores && !stored.mayHold(r):
			at = r.at
		case same && !others && !several && p.line(at) == p.line(r.at):
		case !same, !onlyStores && others, stored.checks, value.ended && several, several && r.pointer != stored.reads[0].pointer:
			at = token.NoPos
		}
		p.place(r.at, at)
	}
	if !onlyStores && others {
		for _, r := range stored.reads {
			p.place(r.at, token.NoPos)
		}
	}
	if stored.checks && len(value.reads) > 0 {
		for _, r := range value.early {
			if _, same := stored.at(r); !same && p.line(r.at) != p.line(first) {
				p.place(r.at, token.NoPos)
			}
		}
	}
}

func (p readPlacer) elsewhere(r pointerRead, others []pointerRead) bool {
	return slices.ContainsFunc(others, func(o pointerRead) bool {
		return r.pointer != "" && o.pointer == r.pointer && p.line(o.at) != p.line(r.at)
	})
}

func (p readPlacer) disagree(a, b []pointerRead) {
	for _, r := range a {
		if p.elsewhere(r, b) {
			p.place(r.at, token.NoPos)
		}
	}
	for _, r := range b {
		if p.elsewhere(r, a) {
			p.place(r.at, token.NoPos)
		}
	}
}

func (b *lastBlock) at(r pointerRead) (token.Pos, bool) {
	for _, w := range b.reads {
		if w.pointer == r.pointer && r.pointer != "" {
			return w.at, true
		}
	}
	return token.NoPos, false
}

func (b *lastBlock) mayHold(r pointerRead) bool {
	return slices.ContainsFunc(b.reads, func(w pointerRead) bool { return types.Identical(w.typ, r.typ) })
}

func (b *lastBlock) appended(s *ast.AssignStmt) (ast.Expr, []ast.Expr) {
	if len(s.Lhs) != 1 {
		return nil, nil
	}
	call, ok := ast.Unparen(s.Rhs[0]).(*ast.CallExpr)
	if !ok || b.builtin(call) != "append" {
		return nil, nil
	}
	return call.Args[0], call.Args[1:]
}

func (b *lastBlock) builtin(call *ast.CallExpr) string {
	if name := calledName(call); name != nil {
		if f, ok := b.info.Uses[name].(*types.Builtin); ok {
			return f.Name()
		}
	}
	return ""
}

func (b *lastBlock) end() {
	b.ended, b.checks = true, true
	if !b.stores {
		b.reads = nil
	}
}

func (b *lastBlock) mayEnd() {
	if !b.stores {
		b.unsettled = append(b.unsettled, b.reads...)
	}
	b.end()
}

func (b *lastBlock) earlier(settled, ends bool, parts ...ast.Expr) {
	before := lastBlock{info: b.info, line: b.line}
	for _, x := range parts {
		before.expr(x)
	}
	b.early = append(append(b.early, before.early...), before.reads...)
	if !settled {
		before.mayEnd()
	}
	b.unsettled = append(b.unsettled, before.unsettled...)
	b.ended = b.ended || ends
}

func (b *lastBlock) read(pointer string, t types.Type, at token.Pos) {
	if b.stores && b.ended {
		b.checks = true
		return
	}
	b.reads = append(b.reads, pointerRead{pointer, t, at})
}

func (b *lastBlock) expr(x ast.Expr) {
	x = ast.Unparen(x)
	if tv := b.info.Types[x]; tv.Value != nil || tv.IsType() || tv.IsNil() {
		return
	}
	switch x := x.(type) {
	case *ast.Ident, *ast.BasicLit:
	case *ast.SelectorExpr:
		b.selector(x)
	case *ast.StarExpr:
		b.expr(x.X)
		b.read(b.path(x.X), b.info.TypeOf(x.X), x.Star)
	case *ast.IndexExpr:
		b.index(x)
	case *ast.SliceExpr:
		for _, part := range []ast.Expr{x.X, x.Low, x.High, x.Max} {
			if part != nil {
				b.expr(part)
			}
		}
		b.end()
	case *ast.TypeAssertExpr:
		if !isPointer(b.info.TypeOf(x)) {
			b.earlier(true, true, x.X)
			return
		}
		b.expr(x.X)
		b.end()
	case *ast.UnaryExpr:
		b.unary(x)
	case *ast.BinaryExpr:
		b.binary(x)
	case *ast.CompositeLit:
		b.literal(x, false)
	case *ast.CallExpr:
		b.call(x)
	default:
		b.mayEnd()
	}
}

func (b *lastBlock) selector(x *ast.SelectorExpr) {
	sel := b.info.Selections[x]
	if sel == nil {
		return
	}
	b.expr(x.X)
	if sel.Kind() != types.FieldVal {
		b.end()
		return
	}
	path, t := b.path(x.X), b.info.TypeOf(x.X)
	for _, i := range sel.Index() {
		if pointer, ok := t.Underlying().(*types.Pointer); ok {
			b.read(path, t, x.X.End())
			t = pointer.Elem()
		}
		structure, ok := t.Underlying().(*types.Struct)
		if !ok {
			b.mayEnd()
			return
		}
		path, t = inPath(path, i), structure.Field(i).Type()
	}
}

func inPath(path string, i any) string {
	if path == "" {
		return ""
	}
	return fmt.Sprint(path, ".", i)
}

func (b *lastBlock) path(x ast.Expr) string {
	switch x := ast.Unparen(x).(type) {
	case *ast.Ident:
		if v, ok := b.info.ObjectOf(x).(*types.Var); ok {
			return fmt.Sprintf("%p", v)
		}
	case *ast.StarExpr:
		return inPath(b.path(x.X), "*")
	case *ast.SelectorExpr:
		sel := b.info.Selections[x]
		if sel == nil {
			return b.path(x.Sel)
		}
		if sel.Kind() != types.FieldVal {
			return ""
		}
		path := b.path(x.X)
		for _, i := range sel.Index() {
			path = inPath(path, i)
		}
		return path
	case *ast.IndexExpr:
		if i := b.info.Types[x.Index].Value; i != nil && facts.MayBeArray(b.info.TypeOf(x.X)) {
			return inPath(b.path(x.X), i)
		}
	}
	return ""
}

func (b *lastBlock) index(x *ast.IndexExpr) {
	t := b.info.TypeOf(x.X)
	b.expr(x.X)
	if isPointer(t) {
		b.read(b.path(x.X), t, x.X.End())
		t = t.Underlying().(*types.Pointer).Elem()
	}
	if _, function := t.Underlying().(*types.Signature); function {
		return
	}
	array := slices.Clone(b.reads)
	b.expr(x.Index)
	_, entry := t.Underlying().(*types.Map)
	switch {
	case entry && b.stores:
		b.ended = true
	case !facts.MayBeArray(t):
		b.end()
	case b.info.Types[x.Index].Value != nil:
	case b.mayNeedNoCheck(x.Index):
		b.mayEnd()
	default:
		for _, r := range array {
			if !b.stores && r.at >= x.Pos() && b.line(r.at) != b.line(x.End()) {
				b.unsettled = append(b.unsettled, r)
			}
		}
		b.end()
	}
}

func (b *lastBlock) mayNeedNoCheck(index ast.Expr) bool {
	switch t := b.info.TypeOf(index).Underlying().(type) {
	case *types.Basic:
		if t.Info()&types.IsUnsigned != 0 {
			return true
		}
	default:
		return true
	}
	x, ok := ast.Unparen(index).(*ast.BinaryExpr)
	return ok && (x.Op == token.AND || x.Op == token.AND_NOT)
}

func (b *lastBlock) unary(x *ast.UnaryExpr) {
	switch x.Op {
	case token.ARROW:
		b.earlier(true, false, x.X)
	case token.AND:
		if lit, ok := ast.Unparen(x.X).(*ast.CompositeLit); ok {
			b.literal(lit, true)
			return
		}
		b.expr(x.X)
	default:
		b.expr(x.X)
	}
}

func (b *lastBlock) binary(x *ast.BinaryExpr) {
	if x.Op == token.LAND || x.Op == token.LOR {
		b.earlier(true, true, x.X, x.Y)
		return
	}
	b.expr(x.X)
	b.expr(x.Y)
	t, basic := b.info.TypeOf(x.X).Underlying().(*types.Basic)
	by, byBasic := b.info.TypeOf(x.Y).Underlying().(*types.Basic)
	constant := b.info.Types[x.Y].Value != nil
	switch x.Op {
	case token.EQL, token.NEQ, token.LSS, token.LEQ, token.GTR, token.GEQ:
		alone := b.info.Types[x.X].IsNil() || b.info.Types[x.Y].IsNil() || isPointer(b.info.TypeOf(x.X))
		if !alone && (!basic || t.Info()&types.IsString != 0) {
			b.mayEnd()
		}
	case token.ADD:
		switch {
		case !basic:
			b.mayEnd()
		case t.Info()&types.IsString != 0:
			b.end()
		}
	case token.QUO, token.REM:
		switch {
		case !basic || t.Info()&types.IsComplex != 0:
			b.mayEnd()
		case t.Info()&types.IsInteger != 0 && !constant:
			b.end()
		}
	case token.SHL, token.SHR:
		switch {
		case constant || byBasic && by.Info()&types.IsUnsigned != 0:
		case !byBasic || b.mayNeedNoCheck(x.Y):
			b.mayEnd()
		default:
			b.end()
		}
	}
}

func (b *lastBlock) literal(x *ast.CompositeLit, allocated bool) {
	var parts []ast.Expr
	_, structure := b.info.TypeOf(x).Underlying().(*types.Struct)
	for _, part := range x.Elts {
		if pair, ok := part.(*ast.KeyValueExpr); ok {
			if !structure {
				parts = append(parts, pair.Key)
			}
			part = pair.Value
		}
		parts = append(parts, part)
	}
	_, array := b.info.TypeOf(x).Underlying().(*types.Array)
	b.earlier(allocated || !structure && !array, true, parts...)
}

func (b *lastBlock) call(x *ast.CallExpr) {
	if b.info.Types[x.Fun].IsType() {
		b.conversion(x)
		return
	}
	switch b.builtin(x) {
	case "":
		parts := x.Args
		if fun, ok := ast.Unparen(x.Fun).(*ast.SelectorExpr); ok {
			parts = append([]ast.Expr{fun.X}, parts...)
		}
		b.earlier(false, false, parts...)
	case "len", "cap":
		b.expr(x.Args[0])
		switch b.info.TypeOf(x.Args[0]).Underlying().(type) {
		case *types.Slice, *types.Basic:
		default:
			b.end()
		}
	default:
		for _, arg := range x.Args {
			b.expr(arg)
		}
		b.mayEnd()
	}
}

func (b *lastBlock) boxed(t types.Type) {
	switch t := t.Underlying().(type) {
	case *types.Interface, *types.Pointer, *types.Chan, *types.Map, *types.Signature:
	case *types.Slice:
		b.end()
	case *types.Basic:
		switch t.Kind() {
		case types.String, types.Int, types.Int64, types.Uint, types.Uint64, types.Int32, types.Uint32, types.Float64, types.Float32:
			b.end()
		case types.UntypedNil:
		default:
			b.mayEnd()
		}
	default:
		b.mayEnd()
	}
}

func (b *lastBlock) conversion(x *ast.CallExpr) {
	b.expr(x.Args[0])
	from, to := b.info.TypeOf(x.Args[0]), b.info.TypeOf(x)
	if types.IsInterface(to) {
		b.boxed(from)
		return
	}
	if types.Identical(from.Underlying(), to.Underlying()) {
		return
	}
	f, numeric := from.Underlying().(*types.Basic)
	g, both := to.Underlying().(*types.Basic)
	const signed = types.IsInteger | types.IsFloat
	if numeric && both && f.Info()&signed != 0 && g.Info()&signed != 0 && (f.Info()|g.Info())&types.IsUnsigned == 0 {
		return
	}
	if numeric && both && f.Info()&types.IsInteger != 0 && g.Info()&types.IsInteger != 0 {
		return
	}
	b.mayEnd()
}
