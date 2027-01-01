package plain

import (
	"slices"
	"strings"
	"testing"
)

const piled = `package main
import "fmt"
type pile[T any] struct { all []T; top T }
func newPile[T any]() *pile[T] { return &pile[T]{all: make([]T, 0)} }
func (p *pile[T]) put(x T) { p.all = append(p.all, x); p.top = x }
func (p *pile[T]) take() (T, bool) {
	var none T
	if len(p.all) == 0 { return none, false }
	x := p.all[len(p.all)-1]
	p.all = p.all[:len(p.all)-1]
	return x, true
}
func (p *pile[T]) size() int { return len(p.all) }
`

func TestGenericsAreWrittenAsGenerics(t *testing.T) {
	for source, wants := range map[string][]string{
		`func main() { p := newPile[string](); p.put("a"); x, ok := p.take(); fmt.Println(x, ok, p.size()) }`: {
			"struct Pile<T> {", "fn new_pile<T: Clone + Default>() -> Pile<T>", "impl<T: Clone + Default> Pile<T> {", "fn put(&mut self, x: T)", "fn take(&mut self) -> (T, bool)", "fn size(&self) -> isize", "new_pile::<String>()"},
		`type spot struct { x, y int }
func main() { p := newPile[spot](); p.put(spot{1, 2}); q := pile[int]{}; q.put(3); fmt.Println(p.size(), q.size()) }`: {"new_pile::<Spot>()", "Pile::<isize>"},
		`func same[T comparable](a, b T) bool { return a == b }
func main() { fmt.Println(same(1, 1), same("a", "b")) }`: {"fn same<T: Clone + Default + PartialEq>(", "a == b"},
		`type pair[A, B any] struct { a A; b B }
func turned[A, B any](p pair[A, B]) pair[B, A] { return pair[B, A]{p.b, p.a} }
func main() { p := turned(pair[int, string]{1, "a"}); fmt.Println(p.a, p.b) }`: {"struct Pair<A, B> {", "fn turned<A: Clone + Default, B: Clone + Default>("},
		`type link[T any] struct { v T; next *link[T] }
func main() { k := &link[int]{v: 1}; k = &link[int]{2, k}; fmt.Println(k.next.v) }`: {"impl<T> Drop for Link<T> {", "while let Some(mut link) =", "Link::<isize> { v: 1, next: None }"},
		`type node[T any] struct { v T; up *node[T] }
func main() { p := newPile[int](); p.put(1); fmt.Println(p.size()) }`: {"up: Option<Rc<Node<T>>>", "let mut next = self.up.take();"},
		`type spot struct { x, y int }
func (p *pile[T]) push(x *T) { p.all = append(p.all, *x) }
func (p *pile[E]) pop() (*E, bool) {
	var x E
	if len(p.all) == 0 { return &x, false }
	x = p.all[len(p.all)-1]
	p.all = p.all[:len(p.all)-1]
	return &x, true
}
func main() { at := spot{1, 2}; p := newPile[spot](); p.push(&at); q, ok := p.pop(); r := q; r.x = 5; fmt.Println(q.x, ok) }`: {
			"fn push(&mut self, x: &T)", "fn pop(&mut self) -> (Rc<E>, bool)", "(Rc::new(x), true)", "x: Cell<isize>,", "y: isize,", "p.push(&at);"},
		`type spot struct { x int }
func read[T any](p *T) T { return *p }
func main() { p := &spot{1}; q := p; v := read(q); v.x = 5; s := spot{2}; fmt.Println(p.x, v.x, read(&s).x) }`: {"read(&*q)", "read(&s)"},
		`type spot struct { x int }
func first[T any](all []T) *T { if len(all) == 0 { return nil }; x := all[0]; return &x }
func main() { fmt.Println(first([]spot{}) == nil, first([]spot{{1}}).x) }`: {"fn first<T: Clone + Default>(all: &[T]) -> Option<Rc<T>>", "first::<Spot>(&[])"},
		`type pair[A, B any] struct { a A; b B }
func through[T any](p *T) *T { return p }
func main() { x := pair[int, string]{1, "a"}; p := through(&x); *p = pair[int, string]{b: "b"}; x.a = 4; x.a += 2; x.b += "c"; fmt.Println(p.a, p.b) }`: {
			"a: RefCell<A>,", "fn replace(&self, other: Self) {", "a: RefCell::new(1)", "x.a.replace(4)", "x.a.replace(x.a() + 2)", "p.a()"},
		`func last[T any](all []T) int { return len(all) }
func main() { fmt.Println(last([]string{}), last([]string{"a"})) }`: {"last::<String>(&[])", "last(&["},
	} {
		out := Emit(checked(t, piled+source))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", source, out.Refusals)
			continue
		}
		rust := rendered(out)
		for _, want := range wants {
			if !strings.Contains(rust, want) {
				t.Errorf("%s lacks %q:\n%s", source, want, rust)
			}
		}
	}
}

func TestTypeParametersThatAreRefused(t *testing.T) {
	for source, want := range map[string]string{
		`func sum[T int | float64](a, b T) T { return a + b }; func main() { fmt.Println(sum(1, 2)) }`:                                                      "limited to some types",
		`func same[T any](x T) T { return x }; func main() { fmt.Println(len(same([]int{1}))) }`:                                                            "in place of a type parameter",
		`type tag[T any] struct { n int }; func main() { fmt.Println(tag[int]{1}.n) }`:                                                                      "doesn't hold its type parameter",
		`type loop[T any] struct { next *loop[T] }; func main() { l := &loop[int]{}; m := l; fmt.Println(m == l) }`:                                         "doesn't hold its type parameter",
		`type row[T any] []T; func main() { r := row[int]{1}; fmt.Println(len(r)) }`:                                                                        "isn't a record",
		`func shown[T any](x T) { fmt.Println(x) }; func main() { shown(1) }`:                                                                               "it prints a T",
		`type spot struct { x int }; func same[T any](x T) T { return x }; func main() { fmt.Println(same(&spot{1}).x) }`:                                   "in place of a type parameter",
		`func put[T any](p *T, x T) { *p = x }; type spot struct { x int }; func main() { s := spot{1}; put(&s, spot{2}); fmt.Println(s.x) }`:               "replaced through a pointer to a type parameter",
		`func put[T any](x, y T) *T { p := &x; x = y; return p }; type spot struct { x int }; func main() { fmt.Println(put(spot{1}, spot{2}).x) }`:         "replaced while a pointer leads to it",
		`func read[T any](p *T) T { return *p }; func main() { n := 5; fmt.Println(read(&n)) }`:                                                             "a pointer to int",
		`func read[T any](p *T) T { return *p }; func twice[T any](p *T) T { return read(p) }; func main() { n := "a"; fmt.Println(twice(&n)) }`:            "a pointer to string",
		`type bag struct { all []int }; func read[T any](p *T) T { return *p }; func main() { b := bag{[]int{1}}; c := read(&b); fmt.Println(len(c.all)) }`: "in place of a type parameter",
		`type box[T any] struct { at *T }; type spot struct { x int }; func main() { b := box[spot]{&spot{1}}; fmt.Println(b.at.x) }`:                       "linked through a list or another record",
	} {
		out := Emit(checked(t, piled+source))
		if !slices.ContainsFunc(out.Refusals, func(r Refusal) bool { return strings.Contains(r.Reason, want) }) {
			t.Errorf("%s should be refused with %q: %v", source, want, out.Refusals)
		}
	}
}
