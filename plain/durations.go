package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"math"
)

type durationFlow struct {
	judges    []*judge
	sources   map[types.Object][]durationSource
	declared  map[types.Object]bool
	bounds    map[types.Object]constant.Value
	unbounded map[types.Object]bool
}

type durationSource struct {
	in *judge
	x  ast.Expr
}

func durationsAreRusts(judges []*judge) bool {
	f := durationFlow{judges: judges, sources: map[types.Object][]durationSource{}, declared: map[types.Object]bool{}, bounds: map[types.Object]constant.Value{}, unbounded: map[types.Object]bool{}}
	for _, j := range judges {
		for _, file := range j.Syntax {
			for _, d := range file.Decls {
				if fn, ok := d.(*ast.FuncDecl); ok {
					f.declared[j.TypesInfo.Defs[fn.Name]] = true
				}
			}
		}
	}
	for _, j := range judges {
		for _, obj := range j.TypesInfo.Defs {
			if c, ok := obj.(*types.Const); ok && duration(c.Type()) && constant.Sign(c.Val()) < 0 {
				return false
			}
		}
		for x, tv := range j.TypesInfo.Types {
			if tv.Type != nil && !f.allows(j, x, tv) {
				return false
			}
		}
	}
	for _, j := range judges {
		for x, tv := range j.TypesInfo.Types {
			if tv.IsValue() && duration(tv.Type) && f.bound(j, x) == nil {
				return false
			}
		}
	}
	return true
}

func holdsDuration(t types.Type) bool {
	if duration(t) {
		return true
	}
	switch t := types.Unalias(t).(type) {
	case *types.Named:
		return false
	case *types.Pointer:
		return holdsDuration(t.Elem())
	case *types.Slice:
		return holdsDuration(t.Elem())
	case *types.Array:
		return holdsDuration(t.Elem())
	case *types.Chan:
		return holdsDuration(t.Elem())
	case *types.Map:
		return holdsDuration(t.Key()) || holdsDuration(t.Elem())
	case *types.Tuple:
		for v := range t.Variables() {
			if holdsDuration(v.Type()) {
				return true
			}
		}
	case *types.Signature:
		return holdsDuration(t.Params()) || holdsDuration(t.Results())
	case *types.Struct:
		for v := range t.Fields() {
			if holdsDuration(v.Type()) {
				return true
			}
		}
	}
	return false
}

func (f *durationFlow) allows(j *judge, x ast.Expr, tv types.TypeAndValue) bool {
	if tv.IsType() {
		call, ok := j.parents[x].(*ast.CallExpr)
		return !ok || call.Fun != x || !isStruct(tv.Type)
	}
	if !tv.IsValue() {
		return true
	}
	if !duration(tv.Type) {
		if !holdsDuration(tv.Type) {
			return true
		}
		call, ok := j.parents[x].(*ast.CallExpr)
		return ok && call.Fun == x
	}
	if tv.Value != nil {
		if outer, ok := j.parents[x].(ast.Expr); ok && j.TypesInfo.Types[outer].Value != nil {
			return true
		}
		if constant.Sign(tv.Value) < 0 {
			return f.slept(j, x)
		}
	}
	return f.receives(j, x)
}

func (f *durationFlow) slept(j *judge, x ast.Expr) bool {
	call, ok := j.parents[x].(*ast.CallExpr)
	return ok && j.functionName(call) == "time.Sleep"
}

func (f *durationFlow) from(j *judge, to types.Object, x ast.Expr) bool {
	if to == nil || !duration(to.Type()) {
		return false
	}
	f.sources[to] = append(f.sources[to], durationSource{j, x})
	return true
}

func (f *durationFlow) receives(j *judge, x ast.Expr) bool {
	switch p := j.parents[x].(type) {
	case *ast.ParenExpr, *ast.BinaryExpr, *ast.ExprStmt:
		return true
	case *ast.AssignStmt:
		if len(p.Lhs) != len(p.Rhs) || p.Tok != token.ASSIGN && p.Tok != token.DEFINE {
			return false
		}
		for i := range p.Lhs {
			if p.Lhs[i] == x {
				return true
			}
			if p.Rhs[i] == x {
				if id, ok := p.Lhs[i].(*ast.Ident); ok && id.Name == "_" {
					return true
				}
				return f.from(j, placeOf(j, p.Lhs[i]), x)
			}
		}
	case *ast.ValueSpec:
		for i, value := range p.Values {
			if value == x && len(p.Names) == len(p.Values) {
				obj := j.TypesInfo.Defs[p.Names[i]]
				_, named := obj.(*types.Const)
				return named || obj == nil || f.from(j, obj, x)
			}
		}
	case *ast.ReturnStmt:
		for n := j.parents[p]; n != nil; n = j.parents[n] {
			fn, ok := n.(*ast.FuncDecl)
			if !ok {
				continue
			}
			results := j.TypesInfo.Defs[fn.Name].(*types.Func).Signature().Results()
			for i, value := range p.Results {
				if value == x {
					return results.Len() == len(p.Results) && f.from(j, results.At(i), x)
				}
			}
		}
	case *ast.KeyValueExpr:
		lit, ok := j.parents[p].(*ast.CompositeLit)
		if !ok || p.Value != x {
			return false
		}
		key, ok := p.Key.(*ast.Ident)
		return ok && isStruct(j.TypesInfo.TypeOf(lit)) && f.from(j, j.TypesInfo.Uses[key], x)
	case *ast.CompositeLit:
		record, ok := j.TypesInfo.TypeOf(p).Underlying().(*types.Struct)
		for i, value := range p.Elts {
			if ok && value == x {
				return f.from(j, record.Field(i), x)
			}
		}
	case *ast.CallExpr:
		if j.functionName(p) == "time.Sleep" {
			return true
		}
		callee := j.callee(p)
		if callee == nil || !f.declared[callee] {
			return false
		}
		for i, value := range p.Args {
			if value == x && len(p.Args) == callee.Signature().Params().Len() {
				return f.from(j, callee.Signature().Params().At(i), x)
			}
		}
	}
	return false
}

func isStruct(t types.Type) bool {
	_, ok := t.Underlying().(*types.Struct)
	return ok
}

func placeOf(j *judge, x ast.Expr) types.Object {
	switch x := x.(type) {
	case *ast.Ident:
		return j.TypesInfo.ObjectOf(x)
	case *ast.SelectorExpr:
		return j.TypesInfo.Uses[x.Sel]
	}
	return nil
}

func (f *durationFlow) bound(j *judge, x ast.Expr) constant.Value {
	if v := j.TypesInfo.Types[x].Value; v != nil {
		return v
	}
	switch x := x.(type) {
	case *ast.ParenExpr:
		return f.bound(j, x.X)
	case *ast.Ident, *ast.SelectorExpr:
		return f.largest(placeOf(j, x))
	case *ast.CallExpr:
		callee := j.callee(x)
		if callee == nil || !f.declared[callee] || callee.Signature().Results().Len() != 1 {
			return nil
		}
		return f.largest(callee.Signature().Results().At(0))
	case *ast.BinaryExpr:
		left, right := f.bound(j, x.X), f.bound(j, x.Y)
		if x.Op != token.ADD || left == nil || right == nil {
			return nil
		}
		sum := constant.BinaryOp(left, token.ADD, right)
		if constant.Compare(sum, token.GTR, constant.MakeInt64(math.MaxInt64)) {
			return nil
		}
		return sum
	}
	return nil
}

func (f *durationFlow) largest(obj types.Object) constant.Value {
	if v, ok := obj.(*types.Var); !ok || !duration(v.Type()) || f.unbounded[obj] {
		return nil
	}
	if v := f.bounds[obj]; v != nil {
		return v
	}
	f.unbounded[obj] = true
	most := constant.MakeInt64(0)
	for _, source := range f.sources[obj] {
		if placeOf(source.in, source.x) == obj {
			continue
		}
		v := f.bound(source.in, source.x)
		if v == nil {
			return nil
		}
		if constant.Compare(v, token.GTR, most) {
			most = v
		}
	}
	delete(f.unbounded, obj)
	f.bounds[obj] = most
	return most
}

func (e *writer) wait(nanos int64) string {
	e.waits = true
	if nanos == 0 {
		return "Duration::ZERO"
	}
	unit, scale := "nanos", int64(1)
	switch {
	case nanos%1_000_000_000 == 0:
		unit, scale = "secs", 1_000_000_000
	case nanos%1_000_000 == 0:
		unit, scale = "millis", 1_000_000
	case nanos%1000 == 0:
		unit, scale = "micros", 1000
	}
	return fmt.Sprintf("Duration::from_%s(%d)", unit, nanos/scale)
}

func (e *writer) constantWait(x ast.Expr) rustExpr {
	x = ast.Unparen(x)
	if name := e.constantName(x); name != "" {
		return atom(name)
	}
	if op, ok := x.(*ast.BinaryExpr); ok && e.namesAConstant(x) && !e.startsStatic(x) {
		if text := e.computedWait(op); text.code != "" {
			return text
		}
	}
	nanos, _ := constant.Int64Val(e.TypesInfo.Types[x].Value)
	return atom(e.wait(nanos))
}

func (e *writer) computedWait(x *ast.BinaryExpr) rustExpr {
	left, right := e.TypesInfo.Types[x.X].Value, e.TypesInfo.Types[x.Y].Value
	named := func(x ast.Expr) bool {
		c := e.namedConstant(ast.Unparen(x))
		return c != nil && duration(c.Type())
	}
	times := func(x ast.Expr, v constant.Value) string {
		if _, ok := ast.Unparen(x).(*ast.BasicLit); !ok || constant.ToInt(v).Kind() != constant.Int || constant.Sign(v) < 0 || constant.BitLen(constant.ToInt(v)) > 32 {
			return ""
		}
		return constant.ToInt(v).ExactString()
	}
	switch x.Op {
	case token.ADD:
		if constant.Sign(left) >= 0 && constant.Sign(right) >= 0 && duration(e.typ(x.X)) && duration(e.typ(x.Y)) {
			return e.constantWait(x.X).combine(x.Op, e.constantWait(x.Y))
		}
	case token.MUL:
		if n := times(x.Y, right); n != "" && named(x.X) {
			return e.constantWait(x.X).combine(x.Op, atom(n))
		}
		if n := times(x.X, left); n != "" && named(x.Y) {
			return e.constantWait(x.Y).combine(x.Op, atom(n))
		}
	case token.QUO:
		if n := times(x.Y, right); n != "" && named(x.X) {
			return e.constantWait(x.X).combine(x.Op, atom(n))
		}
	}
	return rustExpr{}
}
