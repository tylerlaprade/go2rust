package rules

import (
	"strings"
	"testing"
)

func TestPointerProjections(t *testing.T) {
	rust := emitTypes(t, `package p
type Part struct{ Count int }
func (p *Part) Inc() { p.Count++ }
func (p Part) Total() int { return p.Count }
type Outer struct{ Part }
type Nested struct{ Outer }
type Link struct{ *Part }
type Grid [2][3]int
func Field(p *Part) *int { return &p.Count }
func Read(p *Part) int { return p.Count }
func Cell(g *Grid, x, y int) int { return g[y][x] }
func Update(g *Grid, x, y, n int) { g[y][x] = n }
`)
	for _, want := range []string{
		"get!(p.Count)", "set!(p.Count += 1)", "addr!(p.Count)",
		"get!(g.0[y][x])", "set!(g.0[y][x] = n)",
		"Part::Inc(addr!(p_.Part))", "Part::Inc(get!(p_.Part))",
		"Part::Total(get!(p_.Part))", "Part::Total(get!(p_.Part).load())",
		"Part::Total(get!(p_.Outer.Part))", "Part::Inc(addr!(p_.Outer.Part))",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
	for _, borrow := range []string{".with(", ".with_mut(", ".project("} {
		if strings.Contains(rust, borrow) {
			t.Errorf("whole-object borrow %q in:\n%s", borrow, rust)
		}
	}
}

func TestVariablesThatRustWouldMakeOneAreReadAndWrittenByName(t *testing.T) {
	rust := unplaced(emitTypes(t, `package p
func f() (int, func()) {
	K, K := 1, 2
	return K + K, func() { K++; K = K }
}
`))
	for _, form := range []string{"K·212a_0.load()", "set!(K·212a_0 = "} {
		if !strings.Contains(rust, form) {
			t.Errorf("missing %q in:\n%s", form, rust)
		}
	}
}

func TestResultsThatEveryReturnStoresAreMut(t *testing.T) {
	rust := emitTypes(t, `package p
func shared(fail func(*error)) (stored int, err error) {
	fail(&err)
	return 1, err
}
func plain() (kept int, err error) {
	if kept == 0 { return }
	return 1, err
}
`)
	for _, form := range []string{"let mut stored: isize", "let kept: isize"} {
		if !strings.Contains(rust, form) {
			t.Errorf("missing %q in:\n%s", form, rust)
		}
	}
}

func TestFieldReceiversUseCopies(t *testing.T) {
	rust := emitTypes(t, `package p
type Handler interface{ Serve(*Server) }
type Server struct {
	handler Handler
	ch chan int
}
func Dispatch(s *Server) int {
	s.handler.Serve(s)
	return <-s.ch
}
`)
	for _, call := range []string{"Handler::Serve(&get!(s.handler), s)", "get!(s.ch).recv()"} {
		if !strings.Contains(rust, call) {
			t.Errorf("missing %q in:\n%s", call, rust)
		}
	}
}

func TestGenericPointerProjections(t *testing.T) {
	rust := emitTypes(t, `package p
type Pair struct { A, B int }
type Box[T any] struct { Values T }
func Read[T ~[2]Pair](p *T, i int) int { return (*p)[i].A }
func ReadUnion[T ~[2]Pair | ~[]Pair](p *T, i int) int { return (*p)[i].A }
func Write[T ~[2]Pair | ~[3]Pair](p *Box[T], i int) { p.Values[i].B = 42 }
func Address[T ~[2]Pair | ~[]Pair | ~*[2]Pair](p *T, i int) *int { return &(*p)[i].A }
func Local[T ~[2]Pair | ~[]Pair](x T, i int) int { x[i].B++; return x[i].A }
`)
	for _, want := range []string{
		"get!((gort::GoArray::elem_ptr(p, i)).A)",
		"get!((gort::GoSeq::element(|| p, seq",
		"set!((gort::GoSeq::element(|| addr!(p.Values), seq",
		"addr!((gort::GoSeq::element(|| p, seq",
		"&raw const x", "&raw mut x",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing generic projection %q", want)
		}
	}
	for _, borrow := range []string{".with(", ".with_mut(", ".project(", ".under_mut()", "[gort::At(", localBorrow} {
		if strings.Contains(rust, borrow) {
			t.Errorf("generic place still uses %s", borrow)
		}
	}
}

func TestGenericLengthUsesTheSequenceAddress(t *testing.T) {
	rust := emitTypes(t, `package p
func Size[S ~[2]int | ~[]int | ~*[3]int](p *S) (int, int) { return len(*p), cap(*p) }
func Fixed[A ~[2]int](p *A) (int, int) { return len(*p), cap(*p) }
`)
	if strings.Contains(rust, "p.load()") || !strings.Contains(rust, "gort::GoSeq::len(p)") || !strings.Contains(rust, "gort::GoSeq::cap(p)") {
		t.Fatalf("unexpected sequence length:\n%s", rust)
	}
}

func TestCoreTypesKeepTheirOperationClass(t *testing.T) {
	rust := emitTypes(t, `package p
type text interface { ~int | ~string; ~string | ~bool }
type open interface { any | ~int }
func Text[A text](x A) {}
func Int[B ~int](x B) {}
func Float[C ~float64](x C) {}
func Complex[D ~complex128](x D) {}
func Bool[E ~bool](x E) {}
func Open[F open](x F) {}
`)
	for _, want := range []string{
		"A: GoValue + GoEq + GoOrdered + GoUnder<Under = GoString>",
		"B: GoValue + GoEq + GoInteger + GoUnder<Under = isize>",
		"C: GoValue + GoEq + GoNumber + GoUnder<Under = f64>",
		"D: GoValue + GoEq + GoNumeric + GoUnder<Under = C128>",
		"E: GoValue + GoEq + GoUnder<Under = bool>",
		"F: GoValue>",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing bound %q in\n%s", want, rust)
		}
	}
}

func TestSequenceBoundsCompose(t *testing.T) {
	rust := emitTypes(t, `package p
type A [2]int
type All interface { ~[2]int | ~[]int | ~*[2]int | ~*A }
func first[S All](x S) int { return x[0] }
func array[T ~[2]int](x T) int { return first(x) }
func pointer[T ~*[2]int](x T) int { return first(x) }
func named[T ~*A](x T) int { return first(x) }
func slice[T ~[]int](x T) int { return first(x) }
`)
	for _, want := range []string{
		"gort::GoArray<Elem = isize>",
		"gort::GoSeq<Elem = isize> + GoUnder<Under = Ptr<[isize; 2]>>",
		"gort::GoSeq<Elem = isize> + GoUnder<Under = Ptr<A>>",
		"gort::GoSeq<Elem = isize> + GoUnder<Under = Slice<isize>>",
		"compare, array =>",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing sequence bound or array declaration %q", want)
		}
	}
}

func TestLargeLiteralsAreFilledOnTheHeap(t *testing.T) {
	rust := emitTypes(t, `package p
type Large struct {
	Name string
	Rows [2][1 << 20]int
}
type Small struct{ Name string }
func Make(n int) *Large { return &Large{Name: "a", Rows: [2][1 << 20]int{1: {5: n}}} }
func Address() *Large { v := Large{Name: "b"}; return &v }
func Listed() []*Large { return []*Large{{Name: "c"}} }
func Little() *Small { return &Small{Name: "d"} }
`)
	for _, want := range []string{"::<Large>::new_zero()", ".Rows[1][5] = n)", "Ptr::new(Small {"} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
	if strings.Contains(rust, "Ptr::new(Large") || strings.Count(rust, "::<Large>::new_zero()") != 3 {
		t.Errorf("a large literal is built on the stack in:\n%s", rust)
	}
}

func TestLargeVariablesLiveOnTheHeap(t *testing.T) {
	rust := emitTypes(t, `package p
type Large [128<<10 + 1]byte
func use(func()) {}
func Held() (*Large, byte) {
	var pointed, captured, moved Large
	use(func() { captured[1]++ })
	use(func() { _ = moved[1] })
	return &pointed, captured[1]
}
type Fits [128 << 10]byte
func Declared(all []Large) (result Large) {
	var zero Large
	var fits Fits
	copied := all[0]
	for _, ranged := range all { copied = ranged }
	left, right := all[1], all[2]
	left, right = right, left
	zero[1] = copied[2] + fits[3] + left[4] + right[5]
	return zero
}
func Taken(parameter Large) byte { return parameter[1] }
func Generic[T any](x T) { all := [2 << 20]T{}; all[0] = x }
`)
	for _, want := range []string{
		"let mut zero: Box<Large> = Zero::zero();", "let mut copied: Box<Large>", "let ranged: Box<Large>", "let fits = Fits::zero();", "let mut all: Box<[T; 2097152]>",
		"*copied = *ranged;", "let mut left: Box<Large>", "let mut right: Box<Large>", "(*left, *right) = (*right, *left);", "zero.0[", "\n*zero\n",
		"let pointed: Ptr<Large>", "let captured: Ptr<Large>", "let moved: Ptr<Large>",
	} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
	for _, kept := range []string{"result", "parameter"} {
		if strings.Contains(rust, kept+": Ptr<Large>") || strings.Contains(rust, kept+": Box<Large>") {
			t.Errorf("%s is on the heap in:\n%s", kept, rust)
		}
	}
}

func TestTheLastValueHasNoReturn(t *testing.T) {
	for _, c := range []struct{ body, want string }{
		{"return n", "{ n }"},
		{"if n > 1 { return n }; return 2", "if n > 1 { return n; } 2 }"},
		{"if n > 1 { return n } else { return 2 }", "if n > 1 { n } else { 2 }"},
		{"switch n { case 1: return 4; default: return 5 }", "1 => 4, _ => 5,"},
		{"switch n { case 1: return 4 }; return 5", "1 => return 4, _ => {} } 5 }"},
		{"for { if n > 1 { return n } }", "return n;"},
		{"type kind int; return n", "return n;"},
		{"defer func() {}(); return n", "return_"},
		{"return [...]int{2: 5}[n]", "a1 }[go_index(n, 3)]) }"},
		{"switch n { case 1: return [...]int{2: 5}[n]; default: return 2 }", "a1 }[go_index(n, 3)]),"},
	} {
		rust := strings.Join(strings.Fields(emitTypes(t, "package p\nfunc f(n int) int { "+c.body+" }\n")), " ")
		if !strings.Contains(rust, c.want) && c.want != "return_" || c.want == "return_" && strings.Contains(rust, "return") {
			t.Errorf("%s: want %q in:\n%s", c.body, c.want, rust)
		}
	}
}

func TestPartsOfSlicesAreRanges(t *testing.T) {
	for _, c := range []struct{ go_, want string }{
		{"s[a:b]", "s.part(a..b)"},
		{"s[a+1:]", "s.part(a + 1..)"},
		{"s[:b]", "s.part(..b)"},
		{"s[:]", "s.part(..)"},
		{"s[2:3]", "s.part(2..3)"},
		{"s[a:b:b]", "s.slice(Some(a), Some(b), Some(b))"},
		{"s[u:b]", "s.slice("},
	} {
		rust := emitTypes(t, "package p\nfunc f(s []int, a, b int, u uint64) []int { return "+c.go_+" }\n")
		if !strings.Contains(rust, c.want) {
			t.Errorf("%s: want %q in:\n%s", c.go_, c.want, rust)
		}
	}
}

func TestFieldsAndFunctionsByName(t *testing.T) {
	rust := emitTypes(t, "package p\ntype point struct{ x, y int; f func() }\nfunc g() {}\nfunc h(x, z int) point { return point{x: x, y: z, f: g} }\n")
	for _, want := range []string{"\nx,\n", "\ny: z,\n", "\nf: g.into(),\n"} {
		if !strings.Contains(strings.Join(strings.Fields(rust), "\n"), strings.Join(strings.Fields(want), "\n")) {
			t.Errorf("missing %q in:\n%s", want, rust)
		}
	}
}

func TestRawStringsOfSeveralLines(t *testing.T) {
	rust := emitTypes(t, "package p\nvar a, b, c, d = `one\n\ttwo \"x\"# \\n`, \"one\\ntwo\", `one`, `one\n\u200btwo`\n")
	for _, want := range []string{"r##\"one\n\ttwo \"x\"# \\n\"##", `"one\ntwo"`, `"one"`, `"one\n\u{200b}two"`} {
		if !strings.Contains(rust, want) {
			t.Errorf("missing %s in:\n%s", want, rust)
		}
	}
}

func TestBracketsInRawStringsAreText(t *testing.T) {
	for v, want := range map[string]string{
		"(f(r\"one\n) \\\"))":           "f(r\"one\n) \\\")",
		"(f(r#\"\"(\n\"#) + g(\")\"))":  "f(r#\"\"(\n\"#) + g(\")\")",
		"(f(r\"\n(\") + g(r)) + (h(1))": "(f(r\"\n(\") + g(r)) + (h(1))",
	} {
		if got := bare(v); got != want {
			t.Errorf("%q: got %q, want %q", v, got, want)
		}
	}
}
