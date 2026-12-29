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
		"get!(p.Count)", "set!(p.Count += 1isize)", "addr!(p.Count)",
		"get!(g.0[y][x])", "set!(g.0[y][x] = n)",
		"Part::Inc(addr!(p_.Part))", "Part::Inc(get!(p_.Part))",
		"Part::Total(get!(p_.Part))", "Part::Total(get!(*get!(p_.Part)))",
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

func TestPointersAreReadAndWrittenWithGosStar(t *testing.T) {
	rust := emitTypes(t, `package p
type Builder struct { open *bool; size *int }
var total *int
var limit int
func shared(n int) (int, func()) { return n, func() { n++ } }
func (b *Builder) Close(s Builder, p *int, find func() *int) int {
	*b.open = !*b.open
	*s.size = *s.size + limit
	*total += 1
	*p = *p + *find() + *(*int)(p)
	return *total
}
`)
	for _, form := range []string{
		"set!(*get!(b.open) =", "!get!(*get!(b.open))", "set!(*s.size =", "get!(*s.size)", "get!(limit())",
		"set!(*get!(total()) += 1isize)", "get!(*get!(total()))", "p.store(", "get!(p)",
	} {
		if !strings.Contains(unplaced(rust), form) {
			t.Errorf("missing %q in:\n%s", form, unplaced(rust))
		}
	}
	if strings.Contains(rust, "load()") {
		t.Errorf("a pointer is read without get!:\n%s", unplaced(rust))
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

func TestAPointerWrittenThroughIsOneTokenHoweverLongItsType(t *testing.T) {
	rust := unplaced(emitTypes(t, `package p
import "unsafe"
type pair[A, B any] struct { a A; b *B }
type owner struct { tag *int }
func find[A, B any]() *int { return nil }
func f(p unsafe.Pointer, o owner) {
	*(*map[string]pair[int, string])(p) = nil
	*(*pair[int, string])(p) = pair[int, string]{}
	*(*int)(p) += 2
	*o.tag = 3
}
`))
	for _, form := range []string{"set!(*(p.to_ptr::<gort::Map<", "set!(*(p.to_ptr::<pair<", "set!(*(p.to_ptr::<isize>()) += 2isize)", "set!(*o.tag = 3isize)"} {
		if !strings.Contains(rust, form) {
			t.Errorf("missing %q in:\n%s", form, rust)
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
		"gort::GoSeq<Elem = isize> + GoUnder<Under = gort::Slice<isize>>",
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
		"let mut zero: Box<Large> = Zero::zero();", "let mut copied: Box<Large>", "let mut ranged: Box<Large>", "let mut fits: Fits", "let mut all: Box<[T; 2097152]>",
		"*copied = *ranged;", "let mut left: Box<Large>", "let mut right: Box<Large>", "(*left, *right) = (*right, *left);", "zero.0[", "return *zero;",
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
