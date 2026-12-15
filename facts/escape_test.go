package facts

import (
	"go/ast"
	"go/importer"
	"go/parser"
	"go/token"
	"go/types"
	"testing"
)

// escapeProgram declares, in each function, a variable named after the
// shape it must have: plain variables have their address taken only for
// calls that do not keep it; shared ones lose it somewhere.
const escapeProgram = `package p

type T struct{ a, b int; arr [4]int }

var global *T
var globalInt *int

func (t *T) Valid() bool  { return t.a > 0 }
func (t *T) Set(v int)    { t.a = v; t.arr[1] = v }
func (t *T) Self() *T     { return t }
func (t *T) Keep()        { global = t }
func (t *T) Sum() int     { s := 0; for _, x := range t.arr { s += x }; return s }
func (t *T) Field() *int  { return &t.b }
func (t *T) Deep()        { t.Set(1); _ = t.Valid() }
func (t *T) Loop(n int)   { if n > 0 { t.Loop(n - 1) } }
func (t *T) LoopKeep(n int) { if n > 0 { t.LoopKeep(n - 1) } else { global = t } }
func (t *T) Closure()     { f := func() { t.a++ }; f() }
func (t *T) Iface() any   { return t }
func (t *T) Slice() []int { return t.arr[:] }
func (t *T) Later()       { defer t.Set(1); defer func() { t.b++ }(); func() { t.a++ }() }
func (t *T) Started()     { go t.Set(1) }
func (t *T) Ranges() (s int) { for i, v := range &t.arr { s += i + v }; return }
func (t *T) Literal() func() { return func() { t.a++ } }

func read(p *int) int     { return *p }
func store(p *int)        { globalInt = p }
func add(p *int, v int)   { *p += v }
func pass(p *int)         { add(p, 1) }
func two(p, q *int) bool  { return p == q }
func variadic(ps ...*int) {}
func iface(v any)         {}

type Box[E any] struct{ v E }

func (b *Box[E]) Get() E    { return b.v }
func (b *Box[E]) Keep() any { return b }

func plain1() { var plain T; plain.Set(2); _ = plain.Valid(); _ = plain.Sum() }
func plain2() { var plain int; _ = read(&plain); add(&plain, 2); pass(&plain) }
func plain3() { var plain T; plain.Deep(); plain.Loop(3); _ = two(&plain.a, &plain.b) }
func plain4() { var plain [3]int; _ = read(&plain[1]); _ = len(&plain) }
func plain5() { var plain T; p := &plain; _ = p }
func plain6() { var plain Box[int]; _ = plain.Get() }
func plain7() { var plain T; (&plain).Set(1); _ = read(&(plain.a)) }
func plain8() { var plain T; plain.Later() }
func plain9() { var plain T; _ = plain.Ranges() }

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
`

func TestAddressesForCallsThatDoNotKeepThemStayPlain(t *testing.T) {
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
	table := ParamKeeps(info, files, nil)
	keeps := func(fn *types.Func) []bool { return table[fn.Origin()] }
	f := Compute(info, files, keeps)
	// plain5's p := &plain stores the pointer: shared. It is listed with
	// the plain ones only to show the name is a claim to check.
	want := map[string]Shape{"plain5": Shared}
	n := 0
	for id, obj := range info.Defs {
		v, ok := obj.(*types.Var)
		if !ok || (id.Name != "plain" && id.Name != "shared") {
			continue
		}
		fn := enclosingFunc(file, id.Pos())
		shape, ok := want[fn]
		if !ok {
			shape = Plain
			if id.Name == "shared" {
				shape = Shared
			}
		}
		n++
		if got := f.ShapeOf(v); got != shape {
			t.Errorf("%s: %s is %v, want %v", fn, id.Name, got, shape)
		}
	}
	if n != 31 {
		t.Fatalf("found %d variables, want 31", n)
	}
	// Without Keeps, every variable whose address is taken is shared:
	// the order pass's view.
	g := Compute(info, files, nil)
	for id, obj := range info.Defs {
		if v, ok := obj.(*types.Var); ok && id.Name == "plain" {
			if g.ShapeOf(v) != Shared {
				t.Errorf("%s: without Keeps, %s is plain", enclosingFunc(file, id.Pos()), id.Name)
			}
		}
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
