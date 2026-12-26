package order

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"

	"go2rust/facts"
)

type sequence []*step

type step struct {
	slot   *ast.Expr
	typ    types.Type
	name   string
	spread *ast.CallExpr
	hold   func(pre *[]ast.Stmt)
	effect bool
	reads  bool
	fault  fault
	moves  bool
	splits bool
	stores bool
	at     int
	parts  sequence
}

type fault struct {
	kind faultKind
	line int
}

type faultKind int

const (
	neverFaults faultKind = iota
	nilPointer
	divide
	unlikeOthers
)

var (
	never    = fault{}
	distinct = fault{kind: unlikeOthers}
)

func (p *pass) faultAt(kind faultKind, pos token.Pos) fault {
	return fault{kind, p.fset.PositionFor(pos, false).Line}
}

const severalLines = -1

func (f fault) and(g fault) fault {
	switch {
	case f == never || f == g:
		return g
	case g == never:
		return f
	case f.kind == nilPointer && g.kind == nilPointer:
		return fault{nilPointer, severalLines}
	}
	return distinct
}

func (f fault) sameAs(g fault) bool {
	return f == g && f != distinct && f.line != severalLines
}

func (st *step) endsBlock() bool {
	return st.splits || st.effect || st.fault.kind == divide || st.fault.kind == unlikeOthers
}

func conflict(a, b *step, blockEnds bool) bool {
	seen := func(s *step) bool { return s.effect || s.reads || s.fault != never }
	if a.effect && seen(b) || b.effect && seen(a) {
		return true
	}
	if a.fault == never || b.fault == never || a.fault.sameAs(b.fault) {
		return false
	}
	if a.fault.kind == nilPointer && b.fault.kind == nilPointer {
		return blockEnds || b.stores || a.at < b.at
	}
	return true
}

func inverted(a, b *step, blockEnds bool) bool {
	for _, x := range a.each() {
		for _, y := range b.each() {
			if y.at < x.at && conflict(x, y, blockEnds) {
				return true
			}
		}
	}
	return false
}

func (seq sequence) storing() sequence {
	for _, st := range seq {
		for _, part := range st.each() {
			part.stores = true
		}
	}
	return seq
}

func (st *step) each() sequence {
	if st.parts == nil {
		return sequence{st}
	}
	return st.parts
}

func (st *step) include(others sequence) {
	own := *st
	own.parts = nil
	parts := sequence{}
	for _, o := range others {
		parts = append(parts, o.each()...)
		st.effect = st.effect || o.effect
		st.reads = st.reads || o.reads
		st.fault = st.fault.and(o.fault)
		st.splits = st.splits || o.splits
	}
	st.parts = append(parts, &own)
}

func (seq sequence) moved() sequence {
	var out sequence
	for i := len(seq) - 1; i >= 0; i-- {
		must, blockEnds := seq[i].moves, seq[i].endsBlock()
		for _, b := range seq[i+1:] {
			must = must || inverted(seq[i], b, blockEnds) || out.has(b) && conflict(seq[i], b, blockEnds)
			blockEnds = blockEnds || b.endsBlock()
		}
		if must {
			out = append(sequence{seq[i]}, out...)
		}
	}
	return out
}

type operand struct {
	early, mid, late sequence
	copied           sequence
	safe             bool
}

func (o operand) rest() sequence {
	var out sequence
	for _, s := range o.late {
		if !o.copied.has(s) {
			out = append(out, s)
		}
	}
	return out
}

func (seq sequence) has(s *step) bool {
	for _, t := range seq {
		if t == s {
			return true
		}
	}
	return false
}

func (seq sequence) faults() bool {
	for _, s := range seq {
		if s.fault != never {
			return true
		}
	}
	return false
}

func join(parts ...sequence) sequence {
	var out sequence
	for _, p := range parts {
		out = append(out, p...)
	}
	return out
}

func (o operand) all() sequence {
	return join(o.early, o.mid, o.late)
}

func (o operand) run() sequence {
	return join(o.mid, o.late)
}

type scan struct {
	p       *pass
	clock   int
	indexed ast.Expr
}

func (p *pass) newScan() *scan {
	return &scan{p: p}
}

func (s *scan) step(slot *ast.Expr, typ types.Type) *step {
	s.clock++
	st := &step{slot: slot, typ: typ, at: s.clock}
	if slot != nil {
		st.name = s.p.nameFor(*slot)
	}
	return st
}

func fuse(operands sequence, own *step) sequence {
	all := append(append(sequence{}, operands...), own)
	moves := own.moves
	own.moves = false
	reorders := len(all.moved()) > 0
	own.moves = moves
	if reorders {
		return all
	}
	own.include(operands)
	return sequence{own}
}

func (s *scan) expr(slot *ast.Expr, target types.Type) operand {
	p := s.p
	x := *slot
	if x == nil {
		return operand{safe: true}
	}
	if par, ok := x.(*ast.ParenExpr); ok {
		return s.expr(&par.X, target)
	}
	tv, ok := p.info.Types[x]
	if ok && (tv.Value != nil || tv.IsType() || tv.IsNil()) {
		return operand{safe: true}
	}
	w := p.when(x, nil)
	o, own := s.operation(slot)
	if w == late {
		if own != nil {
			if len(o.copied) == 0 {
				o.late = fuse(o.late, own)
			} else {
				o.late = append(o.late, own)
			}
		}
		if !o.safe {
			o.copied = o.late
		}
	} else {
		if own == nil {
			own = s.step(slot, nil)
		}
		own.effect = own.effect || w == effects
		own.reads = true
		own.typ = p.valueType(x, target)
		o = operand{early: append(o.early, fuse(o.run(), own)...), safe: true}
	}
	if !isIface(target) || !ok || isIface(tv.Type) || isTuple(tv.Type) {
		return o
	}
	if p.convertsEarly(x) {
		if w == late {
			own := s.step(slot, p.valueType(x, nil))
			own.reads = len(o.late) > 0
			o.early = append(o.early, fuse(o.run(), own)...)
			o.mid, o.late = nil, nil
		}
	} else if !directIface(tv.Type) {
		o.mid, o.late = o.run(), nil
	}
	o.copied, o.safe = o.late, false
	return o
}

func (p *pass) valueType(x ast.Expr, target types.Type) types.Type {
	t := p.info.TypeOf(x)
	if b, ok := t.(*types.Basic); ok && b.Info()&types.IsUntyped != 0 {
		if target != nil && !isIface(target) && !isTypeParam(target) {
			return target
		}
		return types.Default(t)
	}
	return t
}

func (s *scan) operation(slot *ast.Expr) (operand, *step) {
	p := s.p
	switch x := (*slot).(type) {
	case *ast.Ident, *ast.FuncLit:
		id, ok := x.(*ast.Ident)
		if !ok || !p.changeable(id) {
			return operand{safe: ok}, nil
		}
		own := s.step(slot, p.info.TypeOf(id))
		own.reads = true
		return operand{safe: true}, own
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		if sel == nil {
			if !p.changeable(x.Sel) {
				return operand{safe: true}, nil
			}
			own := s.step(slot, p.info.TypeOf(x))
			own.reads = true
			return operand{safe: true}, own
		}
		switch sel.Kind() {
		case types.FieldVal:
			return s.place(slot, reading)
		case types.MethodVal:
			o, own := s.receiver(x, slot)
			o.safe, o.copied = false, nil
			return o, own
		}
		return operand{}, nil
	case *ast.IndexExpr:
		if _, isFunc := underCore(p.info.TypeOf(x.X)).(*types.Signature); isFunc {
			return operand{safe: true}, nil
		}
		return s.place(slot, reading)
	case *ast.StarExpr:
		return s.place(slot, reading)
	case *ast.SliceExpr:
		return s.slicing(slot, x)
	case *ast.UnaryExpr:
		if x.Op == token.AND {
			if _, isLit := ast.Unparen(x.X).(*ast.CompositeLit); isLit {
				o := s.expr(&x.X, nil)
				o.safe = false
				return o, nil
			}
			o, own := s.place(&x.X, addressing)
			if own != nil {
				own.slot, own.typ, own.hold = slot, p.info.TypeOf(x), nil
			}
			o.safe, o.copied = false, nil
			return o, own
		}
		o := s.expr(&x.X, nil)
		o.safe, o.copied = false, nil
		if x.Op == token.ARROW {
			return o, s.step(slot, p.info.TypeOf(x))
		}
		return o, nil
	case *ast.TypeAssertExpr:
		o := s.expr(&x.X, nil)
		o.safe, o.copied = false, nil
		own := s.step(slot, p.info.TypeOf(x))
		own.fault = distinct
		return o, own
	case *ast.BinaryExpr:
		return s.binary(slot, x)
	case *ast.CompositeLit:
		return s.literal(slot, x)
	case *ast.CallExpr:
		return s.call(slot, x)
	case *ast.IndexListExpr, *ast.ArrayType, *ast.StructType, *ast.FuncType, *ast.InterfaceType, *ast.MapType, *ast.ChanType, *ast.BasicLit:
		return operand{safe: true}, nil
	default:
		panic(fmt.Sprintf("order: no rule for %T", x))
	}
}

func (s *scan) slicing(slot *ast.Expr, x *ast.SliceExpr) (operand, *step) {
	p := s.p
	var base operand
	if facts.MayBeArray(p.info.TypeOf(x.X)) {
		o, own := s.place(&x.X, addressing)
		if own != nil {
			o.late = append(o.late, own)
		}
		base = o
	} else {
		base = s.expr(&x.X, nil)
	}
	var early, reads sequence
	early = append(early, base.early...)
	for _, bound := range []*ast.Expr{&x.Low, &x.High, &x.Max} {
		o := s.expr(bound, nil)
		early = append(early, o.early...)
		if *bound == nil {
			continue
		}
		if _, isVar := ast.Unparen(*bound).(*ast.Ident); isVar {
			reads = append(reads, o.late...)
			continue
		}
		early = append(early, o.run()...)
	}
	own := s.step(slot, p.info.TypeOf(x))
	own.fault = distinct
	return operand{early: early, mid: base.mid, late: append(base.late, reads...)}, own
}

func (s *scan) binary(slot *ast.Expr, x *ast.BinaryExpr) (operand, *step) {
	p := s.p
	if x.Op == token.LAND || x.Op == token.LOR {
		return s.shortCircuit(slot, x)
	}
	lt, rt := p.info.TypeOf(x.X), p.info.TypeOf(x.Y)
	basic, _ := underCore(lt).(*types.Basic)
	isString := basic != nil && basic.Info()&types.IsString != 0
	if x.Op == token.ADD && isString {
		var o operand
		var values sequence
		for _, part := range p.concatenated(x) {
			po := s.expr(part, nil)
			o.early = append(o.early, po.early...)
			o.mid = append(o.mid, po.mid...)
			values = append(values, po.late...)
		}
		o.mid = append(o.mid, values...)
		return o, nil
	}
	var tx, ty types.Type
	compares := x.Op == token.EQL || x.Op == token.NEQ
	if compares {
		if isIface(lt) && !isIface(rt) {
			ty = lt
		} else if isIface(rt) && !isIface(lt) {
			tx = rt
		}
	}
	l, r := s.expr(&x.X, tx), s.expr(&x.Y, ty)
	o := operand{early: join(l.early, r.early), mid: join(l.mid, r.mid)}
	switch {
	case compares && (isIface(lt) || isIface(rt)):
		o.mid = join(r.run(), l.run())
		if p.isNil(x.X) || p.isNil(x.Y) {
			return o, nil
		}
		own := s.step(slot, types.Typ[types.Bool])
		own.fault = distinct
		return o, own
	case isString:
		o.mid = join(o.mid, l.late, r.late)
		return o, nil
	case compares && isAggregate(lt):
		o.mid = nil
		o.early = append(o.early, s.addressed(&x.X, l)...)
		o.early = append(o.early, s.addressed(&x.Y, r)...)
		if p.addressable(x.X) {
			o.late = append(o.late, l.late...)
		}
		if p.addressable(x.Y) {
			o.late = append(o.late, r.late...)
		}
		return o, nil
	}
	o.late = join(l.late, r.late)
	constant := p.info.Types[x.Y].Value != nil
	switch x.Op {
	case token.QUO, token.REM:
		if basic != nil && basic.Info()&types.IsInteger == 0 || constant {
			return o, nil
		}
		own := s.step(slot, p.info.TypeOf(x))
		own.fault = p.faultAt(divide, x.OpPos)
		return o, own
	case token.SHL, token.SHR:
		if n, ok := underCore(rt).(*types.Basic); constant || ok && n.Info()&types.IsUnsigned != 0 {
			return o, nil
		}
		own := s.step(slot, p.info.TypeOf(x))
		own.fault = distinct
		return o, own
	}
	return o, nil
}

func (s *scan) addressed(slot *ast.Expr, o operand) sequence {
	if s.p.addressable(*slot) {
		return o.mid
	}
	return o.run()
}

func (p *pass) concatenated(x *ast.BinaryExpr) []*ast.Expr {
	var out []*ast.Expr
	for _, slot := range []*ast.Expr{&x.X, &x.Y} {
		inner := slot
		for {
			par, ok := (*inner).(*ast.ParenExpr)
			if !ok {
				break
			}
			inner = &par.X
		}
		if b, ok := (*inner).(*ast.BinaryExpr); ok && b.Op == token.ADD && p.info.Types[b].Value == nil {
			out = append(out, p.concatenated(b)...)
		} else {
			out = append(out, inner)
		}
	}
	return out
}

func (s *scan) shortCircuit(slot *ast.Expr, x *ast.BinaryExpr) (operand, *step) {
	p := s.p
	l := s.expr(&x.X, nil)
	right := s.expr(&x.Y, nil).all()
	own := s.step(slot, nil)
	own.splits = true
	own.include(right)
	if own.moves = len(right.moved()) > 0; own.moves {
		own.hold = func(pre *[]ast.Stmt) {
			v := p.newVar(x.Pos(), "cond", p.valueType(x, nil))
			*pre = append(*pre, p.define(v, x.X))
			var cond ast.Expr = p.use(v)
			if x.Op == token.LOR {
				cond = p.not(cond)
			}
			var body []ast.Stmt
			p.move(right.moved(), &body)
			body = append(body, p.store(p.use(v), x.Y))
			*pre = append(*pre, &ast.IfStmt{If: x.Pos(), Cond: cond, Body: &ast.BlockStmt{Lbrace: x.Pos(), List: body, Rbrace: x.End()}})
			*slot = p.inPlaceOf(x, v)
		}
	}
	return operand{early: l.early, mid: l.mid, late: l.late}, own
}

func (s *scan) literal(slot *ast.Expr, x *ast.CompositeLit) (operand, *step) {
	p := s.p
	t := underCore(p.info.TypeOf(x))
	if ptr, ok := t.(*types.Pointer); ok {
		t = underCore(ptr.Elem())
	}
	if m, ok := t.(*types.Map); ok {
		var entries sequence
		moves := false
		for i := range x.Elts {
			kv := x.Elts[i].(*ast.KeyValueExpr)
			key := s.key(&kv.Key, m)
			value := s.expr(&kv.Value, m.Elem())
			entry := join(key.early, value.early, value.run(), key.run())
			moves = moves || len(entry.moved()) > 0
			entries = append(entries, entry...)
		}
		own := s.step(slot, nil)
		own.splits = true
		own.include(entries)
		if own.moves = moves; moves {
			own.hold = func(pre *[]ast.Stmt) { p.holdMap(slot, x, m, pre) }
		}
		return operand{}, own
	}
	var o operand
	for _, v := range inSource(p.written(x, t), p.elements(x, t), func(el target) operand { return s.expr(el.slot, el.typ) }) {
		o.early = append(o.early, v.early...)
		o.mid = append(o.mid, v.run()...)
	}
	if _, isSlice := t.(*types.Slice); isSlice && s.indexed != x {
		for _, st := range o.mid {
			st.splits = true
		}
	}
	return o, nil
}

type target struct {
	slot *ast.Expr
	typ  types.Type
}

// inSource scans a literal's elements in the order Rust writes them, which
// is when it runs them, and gives what each scan gave in the source's
// order, which is when gc runs them. The two differ when the promoted
// fields of one embedded field are apart.
func inSource[T any](written, source []target, scan func(target) T) []T {
	scanned := map[*ast.Expr]T{}
	for _, el := range written {
		scanned[el.slot] = scan(el)
	}
	var out []T
	for _, el := range source {
		out = append(out, scanned[el.slot])
	}
	return out
}

// written are a literal's elements in the order Rust writes them.
func (p *pass) written(x *ast.CompositeLit, t types.Type) []target {
	st, ok := t.(*types.Struct)
	if !ok {
		return p.elements(x, t)
	}
	nested := &ast.CompositeLit{Elts: facts.NestedElts(x, st, p.pkg)}
	var out []target
	for i, el := range p.elements(nested, t) {
		if in, ok := (*el.slot).(*ast.CompositeLit); ok && p.info.Types[in].Type == nil {
			key := nested.Elts[i].(*ast.KeyValueExpr).Key.(*ast.Ident)
			out = append(out, p.written(in, underCore(field(st, key.Name).Type()))...)
			continue
		}
		out = append(out, el)
	}
	return out
}

func field(st *types.Struct, name string) *types.Var {
	for f := range st.Fields() {
		if f.Name() == name {
			return f
		}
	}
	return nil
}

func (p *pass) elements(x *ast.CompositeLit, t types.Type) []target {
	var out []target
	for i := range x.Elts {
		el := target{slot: &x.Elts[i]}
		kv, keyed := x.Elts[i].(*ast.KeyValueExpr)
		if keyed {
			el.slot = &kv.Value
		}
		switch t := t.(type) {
		case *types.Struct:
			if !keyed {
				el.typ = t.Field(i).Type()
			} else if f := p.info.Uses[kv.Key.(*ast.Ident)]; f != nil {
				el.typ = f.Type()
			}
		case *types.Slice:
			el.typ = t.Elem()
		case *types.Array:
			el.typ = t.Elem()
		}
		out = append(out, el)
	}
	return out
}

// valuesOf are the values a literal's elements give, those of literals in
// it included, in the order elements gives a literal's.
func (p *pass) valuesOf(v target, elements func(*ast.CompositeLit, types.Type) []target) []target {
	x, ok := ast.Unparen(*v.slot).(*ast.CompositeLit)
	if !ok || isIface(v.typ) {
		return []target{v}
	}
	t := underCore(p.info.TypeOf(x))
	switch t.(type) {
	case *types.Struct, *types.Array, *types.Slice:
	default:
		return []target{v}
	}
	var out []target
	for _, el := range elements(x, t) {
		out = append(out, p.valuesOf(el, elements)...)
	}
	return out
}

func (s *scan) static(v target) sequence {
	p := s.p
	switch x := ast.Unparen(*v.slot).(type) {
	case *ast.UnaryExpr:
		if _, isLit := ast.Unparen(x.X).(*ast.CompositeLit); x.Op == token.AND && isLit {
			return s.static(target{slot: &x.X})
		}
	case *ast.CallExpr:
		if p.isType(x.Fun) && isIface(p.info.TypeOf(x.Fun)) && !isIface(p.info.TypeOf(x.Args[0])) {
			return s.static(target{slot: &x.Args[0]})
		}
	case *ast.CompositeLit:
		t := underCore(p.info.TypeOf(x))
		if ptr, ok := t.(*types.Pointer); ok {
			t = underCore(ptr.Elem())
		}
		if _, isMap := t.(*types.Map); isMap {
			break
		}
		var seq sequence
		for _, el := range inSource(p.written(x, t), p.elements(x, t), s.static) {
			seq = append(seq, el...)
		}
		return seq
	}
	return s.expr(v.slot, v.typ).all()
}

func (p *pass) holdMap(slot *ast.Expr, x *ast.CompositeLit, m *types.Map, pre *[]ast.Stmt) {
	v := p.newVar(x.Pos(), "value", p.info.TypeOf(x))
	var constant, computed []ast.Expr
	for _, el := range x.Elts {
		kv := el.(*ast.KeyValueExpr)
		if p.info.Types[kv.Key].Value != nil && p.info.Types[kv.Value].Value != nil {
			constant = append(constant, el)
		} else {
			computed = append(computed, el)
		}
	}
	x.Elts = constant
	*pre = append(*pre, p.define(v, x))
	for _, el := range computed {
		kv := el.(*ast.KeyValueExpr)
		entry := &ast.IndexExpr{X: p.use(v), Lbrack: kv.Pos(), Index: kv.Key, Rbrack: kv.Colon}
		p.info.Types[entry] = variable(m.Elem())
		before, store := p.stmt(p.store(entry, kv.Value))
		*pre = append(append(*pre, before...), store)
	}
	*slot = p.inPlaceOf(x, v)
}

func (s *scan) key(slot *ast.Expr, m *types.Map) operand {
	o := s.expr(slot, m.Key())
	k := ast.Unparen(*slot)
	if tv, ok := s.p.info.Types[k]; ok && (tv.Value != nil || tv.IsNil()) || !s.p.keyByAddress(m) || s.p.addressable(k) || len(o.run()) == 0 {
		return o
	}
	own := s.step(slot, m.Key())
	own.reads = true
	return operand{early: append(o.early, fuse(o.run(), own)...), safe: true}
}

type placeUse int

const (
	reading placeUse = iota
	addressing
	storing
)

func (s *scan) place(slot *ast.Expr, use placeUse) (operand, *step) {
	p := s.p
	reach := func(f fault) *step {
		own := s.step(slot, p.info.TypeOf(*slot))
		own.fault = f
		switch use {
		case reading:
			own.reads = !p.local(*slot)
		case addressing:
			own.hold = func(pre *[]ast.Stmt) { p.holdAddress(slot, pre) }
		case storing:
			own.slot, own.effect = nil, !p.local(*slot)
		}
		if f == never && !own.reads && !own.effect {
			return nil
		}
		return own
	}
	switch x := (*slot).(type) {
	case *ast.ParenExpr:
		return s.place(&x.X, use)
	case *ast.Ident:
		return operand{safe: true}, reach(never)
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		if sel == nil {
			return operand{safe: true}, reach(never)
		}
		if isPointer(p.info.TypeOf(x.X)) {
			return s.expr(&x.X, nil), reach(p.faultAt(nilPointer, x.X.End()))
		}
		o, inner := s.place(&x.X, addressing)
		f := never
		if sel.Indirect() {
			f = p.faultAt(nilPointer, x.X.End())
		}
		return o, reach(f.and(inner.faulting()))
	case *ast.StarExpr:
		return s.expr(&x.X, nil), reach(p.faultAt(nilPointer, x.Star))
	case *ast.IndexExpr:
		return s.element(x, use, reach)
	}
	return s.expr(slot, nil), nil
}

func (st *step) faulting() fault {
	if st == nil {
		return never
	}
	return st.fault
}

func (s *scan) element(x *ast.IndexExpr, use placeUse, reach func(fault) *step) (operand, *step) {
	p := s.p
	t := p.info.TypeOf(x.X)
	if m, ok := underCore(t).(*types.Map); ok {
		base, key := s.expr(&x.X, nil), s.key(&x.Index, m)
		o := operand{early: join(base.early, key.early), mid: join(base.mid, key.mid), late: join(base.late, key.late), copied: join(base.copied, key.copied), safe: true}
		f := never
		if use == storing || isIface(m.Key()) {
			f = distinct
		}
		return o, reach(f)
	}
	f := distinct
	if a, ok := underCore(t).(*types.Array); ok && p.info.Types[x.Index].Value != nil && a.Len() > 0 {
		f = never
	}
	var base operand
	var inner *step
	if facts.MayBeArray(t) {
		base, inner = s.place(&x.X, addressing)
	} else {
		s.indexed = ast.Unparen(x.X)
		base = s.expr(&x.X, nil)
	}
	index := s.expr(&x.Index, nil)
	if inner != nil {
		s.clock++
		inner.at = s.clock
	}
	if isPointer(t) {
		inner = s.step(&x.X, nil)
		inner.fault = p.faultAt(nilPointer, x.X.End())
		inner.hold = func(pre *[]ast.Stmt) { p.holdPointee(&x.X, pre) }
	}
	o := operand{early: join(base.early, index.early), mid: join(base.mid, index.mid), copied: join(base.copied, index.copied), safe: true}
	if _, isArray := underCore(t).(*types.Array); !isArray && inner != nil && !isPointer(t) {
		inner.reads = true
		o.late = join(base.late, sequence{inner}, index.late)
		return o, reach(f)
	}
	if inner != nil && len(index.run()) > 0 {
		o.late = join(base.late, sequence{inner}, index.late)
		return o, reach(f)
	}
	o.late = join(base.late, index.late)
	return o, reach(f.and(inner.faulting()))
}

func (p *pass) holdAddress(slot *ast.Expr, pre *[]ast.Stmt) {
	x := *slot
	t := types.NewPointer(p.info.TypeOf(x))
	address := &ast.UnaryExpr{OpPos: x.Pos(), Op: token.AND, X: x}
	p.info.Types[address] = value(t)
	v := p.newVar(x.Pos(), p.nameFor(x), t)
	*pre = append(*pre, p.define(v, address))
	star := &ast.StarExpr{Star: x.Pos(), X: p.use(v)}
	p.info.Types[star] = variable(t.Elem())
	par := &ast.ParenExpr{Lparen: x.Pos(), X: star, Rparen: x.End()}
	p.info.Types[par] = variable(t.Elem())
	*slot = par
}

func (p *pass) holdPointee(slot *ast.Expr, pre *[]ast.Stmt) {
	x := *slot
	if id, ok := ast.Unparen(x).(*ast.Ident); !ok || p.changeable(id) {
		v := p.newVar(x.Pos(), p.nameFor(x), p.info.TypeOf(x))
		*pre = append(*pre, p.define(v, x))
		*slot = p.inPlaceOf(x, v)
	}
	star := &ast.StarExpr{Star: x.End(), X: *slot}
	p.info.Types[star] = variable(underCore(p.info.TypeOf(x)).(*types.Pointer).Elem())
	blank := &ast.Ident{NamePos: x.Pos(), Name: "_"}
	*pre = append(*pre, &ast.AssignStmt{Lhs: []ast.Expr{blank}, TokPos: x.Pos(), Tok: token.ASSIGN, Rhs: []ast.Expr{star}})
}

func (s *scan) receiver(x *ast.SelectorExpr, slot *ast.Expr) (operand, *step) {
	p := s.p
	sel := p.info.Selections[x]
	t := p.info.TypeOf(x.X)
	if isIface(t) || isTypeParam(t) {
		return s.expr(&x.X, nil), nil
	}
	_, byPointer := underCore(sel.Obj().(*types.Func).Type().(*types.Signature).Recv().Type()).(*types.Pointer)
	pointers, last := 0, isPointer(t)
	if last {
		pointers++
	}
	at := t
	for _, i := range sel.Index()[:len(sel.Index())-1] {
		if ptr, ok := underCore(at).(*types.Pointer); ok {
			at = ptr.Elem()
		}
		at = underCore(at).(*types.Struct).Field(i).Type()
		if last = isPointer(at); last {
			pointers++
		}
	}
	if byPointer && last {
		pointers--
	}
	if pointers == 0 {
		if byPointer && !isPointer(t) && !last {
			return s.place(&x.X, addressing)
		}
		return s.expr(&x.X, nil), nil
	}
	var o operand
	var inner *step
	if isPointer(t) {
		o = s.expr(&x.X, nil)
	} else {
		o, inner = s.place(&x.X, addressing)
	}
	own := s.step(slot, p.info.TypeOf(x))
	own.name = p.nameFor(x)
	own.reads, own.fault = true, p.faultAt(nilPointer, x.X.End()).and(inner.faulting())
	return o, own
}

func (s *scan) call(slot *ast.Expr, x *ast.CallExpr) (operand, *step) {
	p := s.p
	if p.isType(x.Fun) {
		return s.conversion(slot, x)
	}
	if len(x.Args) == 1 && isTuple(p.info.TypeOf(x.Args[0])) && p.info.TypeOf(x.Args[0]).(*types.Tuple).Len() > 1 {
		inner := s.expr(&x.Args[0], nil)
		g := inner.early[len(inner.early)-1]
		g.spread, g.moves = x, p.builtin(x) != ""
		if g.moves {
			return inner, s.step(slot, nil)
		}
		return s.invoke(slot, x, []operand{inner})
	}
	if name := p.builtin(x); name != "" {
		return s.builtinCall(slot, x, name)
	}
	return s.invoke(slot, x, nil)
}

func (s *scan) invoke(slot *ast.Expr, x *ast.CallExpr, args []operand) (operand, *step) {
	p := s.p
	var fun operand
	var receiver sequence
	if sel, ok := ast.Unparen(x.Fun).(*ast.SelectorExpr); ok && p.info.Selections[sel] != nil && p.info.Selections[sel].Kind() == types.MethodVal {
		o, own := s.receiver(sel, &x.Fun)
		fun = o
		if !isIface(p.info.TypeOf(sel.X)) {
			receiver, fun.late = o.late, nil
			if own != nil {
				receiver = append(receiver, own)
			}
		}
	} else {
		fun = s.expr(&x.Fun, nil)
	}
	sig, _ := underCore(p.info.TypeOf(x.Fun)).(*types.Signature)
	o := operand{early: fun.early, mid: fun.mid}
	var fixed sequence
	if args != nil {
		o.early = append(o.early, args[0].early...)
	} else {
		for i := range x.Args {
			var target types.Type
			packed := false
			if sig != nil {
				n := sig.Params().Len()
				switch {
				case sig.Variadic() && i >= n-1 && !x.Ellipsis.IsValid():
					packed = true
					if sl, ok := sig.Params().At(n - 1).Type().Underlying().(*types.Slice); ok {
						target = sl.Elem()
					}
				case i < n:
					target = sig.Params().At(i).Type()
				}
			}
			a := s.expr(&x.Args[i], target)
			o.early = append(o.early, a.early...)
			o.mid = append(o.mid, a.mid...)
			if packed {
				o.mid = append(o.mid, a.late...)
			} else {
				fixed = append(fixed, a.late...)
			}
		}
	}
	o.late = join(receiver, fixed, fun.late)
	own := s.step(slot, nil)
	own.effect, own.fault = true, p.faultAt(nilPointer, x.Lparen)
	return o, own
}

func (s *scan) conversion(slot *ast.Expr, x *ast.CallExpr) (operand, *step) {
	p := s.p
	from, to := p.info.TypeOf(x.Args[0]), p.info.TypeOf(x.Fun)
	o := s.expr(&x.Args[0], to)
	o.safe, o.copied = false, nil
	_, fromSlice := underCore(from).(*types.Slice)
	_, toSlice := underCore(to).(*types.Slice)
	b, _ := underCore(to).(*types.Basic)
	toString := b != nil && b.Info()&types.IsString != 0
	switch {
	case fromSlice && toString:
		own := s.step(slot, to)
		own.reads = true
		return operand{early: o.early, mid: o.run()}, own
	case toString && !isStringType(from):
		return operand{early: o.early, mid: o.run()}, nil
	case fromSlice && !toSlice && !isIface(to):
		own := s.step(slot, to)
		own.reads, own.fault = true, distinct
		return o, own
	}
	return o, nil
}

func isStringType(t types.Type) bool {
	b, ok := underCore(t).(*types.Basic)
	return ok && b.Info()&types.IsString != 0
}

func (s *scan) builtinCall(slot *ast.Expr, x *ast.CallExpr, name string) (operand, *step) {
	p := s.p
	if name == "append" {
		return s.appending(slot, x)
	}
	var o operand
	for i := range x.Args {
		var a operand
		if m, ok := underCore(p.info.TypeOf(x.Args[0])).(*types.Map); ok && name == "delete" && i == 1 {
			a = s.key(&x.Args[i], m)
		} else {
			var target types.Type
			if name == "panic" {
				target = types.Universe.Lookup("any").Type()
			}
			a = s.expr(&x.Args[i], target)
		}
		o = operand{early: join(o.early, a.early), mid: join(o.mid, a.mid), late: join(o.late, a.late)}
	}
	own := s.step(slot, nil)
	switch name {
	case "len", "cap":
		_, isMap := underCore(p.info.TypeOf(x.Args[0])).(*types.Map)
		_, isChan := underCore(p.info.TypeOf(x.Args[0])).(*types.Chan)
		own.splits = isMap || isChan
	case "min", "max", "real", "imag", "complex", "new", "recover", "print", "println",
		"Sizeof", "Alignof", "Offsetof", "Add", "SliceData", "StringData":
	case "copy", "clear", "delete", "close", "panic", "make", "Slice", "String":
		own.fault = distinct
	default:
		panic("order: no rule for the builtin " + name)
	}
	return o, own
}

func (s *scan) appending(slot *ast.Expr, x *ast.CallExpr) (operand, *step) {
	p := s.p
	var elem types.Type
	if sl, ok := underCore(p.info.TypeOf(x)).(*types.Slice); ok && !x.Ellipsis.IsValid() {
		elem = sl.Elem()
	}
	base := s.expr(&x.Args[0], nil)
	o := operand{early: base.early, mid: base.mid}
	copied := base.copied
	var values sequence
	for i := range x.Args[1:] {
		a := s.expr(&x.Args[i+1], elem)
		o.early = append(o.early, a.early...)
		o.mid = append(o.mid, a.mid...)
		copied = join(copied, a.copied)
		values = append(values, a.rest()...)
	}
	if x.Ellipsis.IsValid() {
		o.late = join(copied, base.rest(), values)
	} else {
		o.late = join(copied, values, base.rest())
	}
	return o, s.step(slot, nil)
}

func (p *pass) local(x ast.Expr) bool {
	switch x := ast.Unparen(x).(type) {
	case *ast.Ident:
		return !p.changeable(x)
	case *ast.SelectorExpr:
		sel := p.info.Selections[x]
		if sel == nil {
			return !p.changeable(x.Sel)
		}
		return !sel.Indirect() && !isPointer(p.info.TypeOf(x.X)) && p.local(x.X)
	case *ast.IndexExpr:
		_, isArray := underCore(p.info.TypeOf(x.X)).(*types.Array)
		return isArray && p.local(x.X)
	case *ast.StarExpr:
		return false
	}
	return true
}

func (p *pass) isNil(x ast.Expr) bool {
	tv, ok := p.info.Types[ast.Unparen(x)]
	return ok && tv.IsNil()
}

func isAggregate(t types.Type) bool {
	switch underCore(t).(type) {
	case *types.Struct, *types.Array:
		return true
	}
	return false
}
