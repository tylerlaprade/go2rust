package facts

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"testing"
)

const escapeProgram = `package p

import (
	"reflect"
	"unsafe"
)

type T struct{ a, b int; arr [4]int }

var global *T
var globalInt *int
var globalFunc func(*int)

func (t *T) Valid() bool     { return t.a > 0 }
func (t *T) Set(v int)       { t.a = v; t.arr[1] = v }
func (t T) Copied() int      { return t.a }
func (t *T) Copies() int     { return t.Copied() }
func (t *T) Self() *T        { return t }
func (t *T) Keep()           { global = t }
func (t *T) Sum() int        { s := 0; for _, x := range t.arr { s += x }; return s }
func (t *T) Field() *int     { return &t.b }
func (t *T) Deep()           { t.Set(1); _ = t.Valid() }
func (t *T) Loop(n int)      { if n > 0 { t.Loop(n - 1) } }
func (t *T) LoopKeep(n int)  { if n > 0 { t.LoopKeep(n - 1) } else { global = t } }
func (t *T) Even(n int)      { if n > 0 { t.Odd(n - 1) } }
func (t *T) Odd(n int)       { if n > 0 { t.Even(n - 1) } else { global = t } }
func (t *T) Closure()        { f := func() { t.a++ }; f() }
func (t *T) Iface() any      { return t }
func (t *T) Slice() []int    { return t.arr[:] }
func (t *T) Later()          { defer t.Set(1); defer func() { t.b++ }(); func() { t.a++ }() }
func (t *T) Started()        { go t.Set(1) }
func (t *T) StartedFunc()    { go func() { t.a++ }() }
func (t *T) Ranges() (s int) { for i, v := range &t.arr { s += i + v }; return }
func (t *T) Literal() func() { return func() { t.a++ } }
func (t *T) Alias()          { u := t; global = u }
func (t *T) Inside() []*T    { return []*T{t} }
func (t *T) Send(c chan *T)  { c <- t }
func (t *T) Panics()         { panic(t) }
func (t *T) Unsafe() uintptr { return uintptr(unsafe.Pointer(t)) }

func read(p *int) int     { return *p }
func store(p *int)        { globalInt = p }
func add(p *int, v int)   { *p += v }
func pass(p *int)         { add(p, 1) }
func two(p, q *int) bool  { return p == q }
func variadic(ps ...*int) {}
func iface(v any)         {}
func bodyless(p *int)
func value(p *int)        { globalFunc(p) }
func recovers(p *int)     { defer func() { recover(); *p = 1 }(); panic("x") }
func converts(p *int) int { return int(*(*uint)(unsafe.Pointer(p))) }
func named(p *N)          { q := (*T)(p); _ = q }
func renamed(p *N) int    { return (*T)(p).Sum() }

type N T
type Adder interface{ Add(*int) }

func through(a Adder, p *int) { a.Add(p) }

type Box[E any] struct{ v E }

func (b *Box[E]) Get() E    { return b.v }
func (b *Box[E]) Keep() any { return b }

func letGo[E any](p *E) E                { return *p }
func whole[E ~[4]int](p *E) []int        { return p2(p) }
func p2[E ~[4]int](p *E) []int           { x := *p; return x[:] }
func slices[E ~[4]int](p *E) []int       { return (*p)[:] }
func given[P *int](p P)                  {}

func plain90() (plain int) { _ = read(&plain); return }
func plain91() { if plain := 1; read(&plain) > 0 { return } }
func shared90() (shared int) { defer add(new(int), 1); _ = read(&shared); return }
func shared91() (shared, _ int) { _ = read(&shared); return }
func shared92() {
again:
	if shared := 1; read(&shared) > 1 { goto again }
}
func shared93() {
again:
	switch shared := 1; read(&shared) { case 2: goto again }
}
func shared94() (shared int) {
	for range iterated { defer add(new(int), 1) }
	_ = read(&shared)
	return
}
func iterated(yield func() bool) { yield() }
func plain1() { var plain T; plain.Set(2); _ = plain.Valid(); _ = plain.Sum() }
func plain2() { var plain int; _ = read(&plain); add(&plain, 2); pass(&plain) }
func plain3() { var plain T; plain.Deep(); plain.Loop(3); _ = two(&plain.a, &plain.b) }
func plain4() { var plain [3]int; _ = read(&plain[1]); _ = len(&plain) }
func plain5() { var plain T; _ = plain.Copies(); _ = (&plain).Copied() }
func plain6() { var plain Box[int]; _ = plain.Get() }
func plain7() { var plain T; (&plain).Set(1); _ = read(&(plain.a)) }
func plain8() { var plain T; plain.Later() }
func plain9() { var plain T; _ = plain.Ranges() }
func plain10() { var plain int; _ = letGo(&plain); _ = letGo[int](&plain) }
func plain11() { var plain int; recovers(&plain) }
func plain12() { var plain [4]int; _ = whole(&plain) }
func plain13() { var plain N; _ = renamed(&plain) }
func plain14() { for i := range 3 { plain := i; add(&plain, 1) } }
func plain15(plain T) (n int) { plain.Set(1); return plain.a }
func plain16() (plain T) { plain.Set(1); return }

func shared1() { var shared T; shared.Keep() }
func shared2() { var shared T; _ = shared.Self() }
func shared3() { var shared int; store(&shared) }
func shared4() { var shared T; defer shared.Set(1) }
func shared5() { var shared T; go shared.Set(1) }
func shared6() { var shared T; f := shared.Set; f(1) }
func shared7() { var shared int; variadic(&shared) }
func shared8() { var shared int; iface(&shared) }
func shared9() { var shared T; shared.LoopKeep(2) }
func shared10() { var shared T; _ = shared.Field() }
func shared11() { var shared T; shared.Closure() }
func shared12() { var shared T; _ = shared.Iface() }
func shared13() { var shared T; _ = shared.Slice() }
func shared14() { var shared [2]int; s := shared[:]; _ = s }
func shared15() { var shared T; func() { shared.Set(1) }() }
func shared16() { var shared T; f := func() int { return shared.a }; shared.Set(1); _ = f() }
func shared17() { var shared Box[int]; _ = shared.Keep() }
func shared18() { var shared int; p := &shared; _ = p }
func shared19() { var shared T; x := (*T).Set; x(&shared, 1) }
func shared20() { var shared T; shared.Started() }
func shared21() { var shared T; _ = shared.Literal() }
func shared22() { var shared T; defer func() { shared.Set(1) }() }
func shared23() { var shared T; shared.StartedFunc() }
func shared24() { var shared T; shared.Even(3) }
func shared25() { var shared T; shared.Alias() }
func shared26() { var shared T; _ = shared.Inside() }
func shared27() { var shared T; shared.Send(nil) }
func shared28() { var shared T; shared.Panics() }
func shared29() { var shared T; _ = shared.Unsafe() }
func shared30() { var shared int; bodyless(&shared) }
func shared31() { var shared int; value(&shared) }
func shared32() { var shared int; through(nil, &shared) }
func shared33() { var shared int; _ = converts(&shared) }
func shared34() { var shared [4]int; _ = slices(&shared) }
func shared35() { var shared int; given(&shared) }
func shared36() { var shared int; reflect.ValueOf(&shared).Elem().SetInt(1) }
func shared37() { var shared N; named(&shared) }
func shared38() { var shared [129 << 10]byte; _ = whole2(&shared) }
func shared39() { for shared := 0; shared < 3; shared++ { add(&shared, 1) } }
func shared40() { var shared T; (*T).Set(&shared, 1) }

func whole2(p *[129 << 10]byte) byte { return p[0] }
`

func TestOnlyAVariableWhosePointersAreLetGoStaysPlain(t *testing.T) {
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "p.go", escapeProgram, 0)
	if err != nil {
		t.Fatal(err)
	}
	info := &types.Info{
		Types:      map[ast.Expr]types.TypeAndValue{},
		Defs:       map[*ast.Ident]types.Object{},
		Uses:       map[*ast.Ident]types.Object{},
		Selections: map[*ast.SelectorExpr]*types.Selection{},
		Implicits:  map[ast.Node]types.Object{},
		Instances:  map[*ast.Ident]types.Instance{},
		Scopes:     map[ast.Node]*types.Scope{},
	}
	conf := types.Config{Importer: importer.Default()}
	if _, err := conf.Check("p", fset, []*ast.File{file}, info); err != nil {
		t.Fatal(err)
	}
	files := []*ast.File{file}
	unknown := func(*types.Func) []bool { return nil }
	table := PointersFunctionsKeep(info, files, unknown)
	decided := Compute(info, files, func(fn *types.Func) []bool { return table[fn.Origin()] })
	undecided := Compute(info, files, nil)
	found := 0
	for id, obj := range info.Defs {
		v, ok := obj.(*types.Var)
		if !ok || id.Name != "plain" && id.Name != "shared" {
			continue
		}
		found++
		in := enclosingFunc(file, id.Pos())
		if got := decided.ShapeOf(v) == Shared; got != (id.Name == "shared") {
			t.Errorf("%s: %s has shape %v", in, id.Name, decided.ShapeOf(v))
		}
		if undecided.ShapeOf(v) != Shared {
			t.Errorf("%s: %s is plain without knowing what its calls keep", in, id.Name)
		}
	}
	if found != 63 {
		t.Fatalf("found %d variables, want 63", found)
	}
}

func enclosingFunc(file *ast.File, pos token.Pos) string {
	for _, d := range file.Decls {
		if fd, ok := d.(*ast.FuncDecl); ok && fd.Pos() <= pos && pos < fd.End() {
			return fd.Name.Name
		}
	}
	return ""
}

func TestANodeUsedInSeveralPlacesKeepsItsPointer(t *testing.T) {
	x := &ast.Ident{Name: "x"}
	address := &ast.UnaryExpr{Op: token.AND, X: x}
	block := &ast.BlockStmt{List: []ast.Stmt{&ast.ExprStmt{X: address}, &ast.ReturnStmt{Results: []ast.Expr{address}}}}
	file := &ast.File{Name: &ast.Ident{Name: "p"}, Decls: []ast.Decl{&ast.FuncDecl{Name: &ast.Ident{Name: "f"}, Type: &ast.FuncType{}, Body: block}}}
	fl := &pointerFlow{info: &types.Info{}, parents: parentsOf([]*ast.File{file})}
	if fl.pointerStays(address) || fl.placeStays(address) {
		t.Error("an expression in two statements was judged by one of them")
	}
}
