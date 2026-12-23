package main

import (
	"cmp"
	"errors"
	"fmt"
	"iter"
	"maps"
	"slices"
	"sort"
	"strings"
)

type Number interface {
	~int | ~int64 | ~float64
}

func Sum[T Number](xs ...T) T {
	var s T
	for _, x := range xs {
		s += x
	}
	return s
}

func Map[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
}

func Filter[T any](seq iter.Seq[T], keep func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		for v := range seq {
			if keep(v) && !yield(v) {
				return
			}
		}
	}
}

func Take[T any](seq iter.Seq[T], n int) iter.Seq[T] {
	return func(yield func(T) bool) {
		if n <= 0 {
			return
		}
		i := 0
		for v := range seq {
			if !yield(v) {
				return
			}
			i++
			if i == n {
				return
			}
		}
	}
}

func Naturals() iter.Seq[int] {
	return func(yield func(int) bool) {
		for i := 0; ; i++ {
			if !yield(i) {
				return
			}
		}
	}
}

type Stack[T any] struct{ items []T }

func (s *Stack[T]) Push(v T) { s.items = append(s.items, v) }
func (s *Stack[T]) Pop() (T, bool) {
	var zero T
	if len(s.items) == 0 {
		return zero, false
	}
	v := s.items[len(s.items)-1]
	s.items = s.items[:len(s.items)-1]
	return v, true
}
func (s *Stack[T]) All() iter.Seq2[int, T] {
	return func(yield func(int, T) bool) {
		for i := len(s.items) - 1; i >= 0; i-- {
			if !yield(len(s.items)-1-i, s.items[i]) {
				return
			}
		}
	}
}

type OrderedMap[K cmp.Ordered, V any] struct {
	m map[K]V
}

func NewOrderedMap[K cmp.Ordered, V any]() *OrderedMap[K, V] {
	return &OrderedMap[K, V]{m: map[K]V{}}
}

func (o *OrderedMap[K, V]) Set(k K, v V) { o.m[k] = v }
func (o *OrderedMap[K, V]) All() iter.Seq2[K, V] {
	return func(yield func(K, V) bool) {
		for _, k := range slices.Sorted(maps.Keys(o.m)) {
			if !yield(k, o.m[k]) {
				return
			}
		}
	}
}

type Pair[A, B any] struct {
	First  A
	Second B
}

func (p Pair[A, B]) String() string { return fmt.Sprintf("<%v, %v>", p.First, p.Second) }

func Zip[A, B any](as []A, bs []B) []Pair[A, B] {
	n := min(len(as), len(bs))
	out := make([]Pair[A, B], n)
	for i := range n {
		out[i] = Pair[A, B]{as[i], bs[i]}
	}
	return out
}

type Celsius float64
type Person struct {
	Name string
	Age  int
}

type Tree[T cmp.Ordered] struct {
	Left, Right *Tree[T]
	Val         T
}

func (t *Tree[T]) Insert(v T) *Tree[T] {
	if t == nil {
		return &Tree[T]{Val: v}
	}
	switch c := cmp.Compare(v, t.Val); {
	case c < 0:
		t.Left = t.Left.Insert(v)
	case c > 0:
		t.Right = t.Right.Insert(v)
	}
	return t
}

func (t *Tree[T]) Walk(yield func(T) bool) bool {
	if t == nil {
		return true
	}
	return t.Left.Walk(yield) && yield(t.Val) && t.Right.Walk(yield)
}

func (t *Tree[T]) All() iter.Seq[T] {
	return func(yield func(T) bool) { t.Walk(yield) }
}

var ErrNeg = errors.New("negative")

func SafeSqrt[T Number](x T) (T, error) {
	if x < 0 {
		return 0, fmt.Errorf("sqrt of %v: %w", x, ErrNeg)
	}
	r := T(1)
	for range 20 {
		if r == 0 {
			break
		}
		r = (r + x/r) / 2
	}
	return r, nil
}

func main() {
	fmt.Println(Sum(1, 2, 3), Sum(1.5, 2.25), Sum[Celsius](10, 20.5))
	fmt.Println(Map([]int{1, 2, 3}, func(i int) string { return strings.Repeat("*", i) }))
	evens := Filter(Naturals(), func(i int) bool { return i%2 == 0 })
	fmt.Println(slices.Collect(Take(evens, 6)))

	var s Stack[string]
	for _, w := range strings.Fields("alpha beta gamma delta") {
		s.Push(w)
	}
	for i, v := range s.All() {
		if i == 3 {
			break
		}
		fmt.Print(i, ":", v, " ")
	}
	fmt.Println()
	v, ok := s.Pop()
	fmt.Println(v, ok, len(s.items))

	om := NewOrderedMap[string, []int]()
	om.Set("zeta", []int{1})
	om.Set("alpha", nil)
	om.Set("mid", []int{2, 3})
	for k, v := range om.All() {
		fmt.Printf("%s=%v(nil=%t) ", k, v, v == nil)
	}
	fmt.Println()

	ps := Zip([]string{"a", "b", "c"}, []float64{1.5, 2.5})
	fmt.Println(ps, len(ps))
	fmt.Printf("%v %+v %T\n", ps[0], ps[1], ps[0])

	people := []Person{{"Alice", 30}, {"Bob", 25}, {"Carol", 30}, {"Dan", 20}}
	slices.SortStableFunc(people, func(a, b Person) int {
		return cmp.Or(-cmp.Compare(a.Age, b.Age), strings.Compare(a.Name, b.Name))
	})
	fmt.Println(people)
	idx, found := slices.BinarySearchFunc([]int{1, 3, 5, 7}, 5, func(a, b int) int { return a - b })
	fmt.Println(idx, found, slices.Index([]string{"x", "y"}, "y"), slices.Contains(people, Person{"Bob", 25}))
	fmt.Println(slices.Max([]float64{2, 9.5, -1}), slices.Compact([]int{1, 1, 2, 2, 2, 3, 1}))

	var root *Tree[string]
	for _, w := range strings.Fields("m c x a e z c") {
		root = root.Insert(w)
	}
	fmt.Println(slices.Collect(root.All()))
	for w := range root.All() {
		if w > "e" {
			fmt.Println("first after e:", w)
			break
		}
	}

	byAge := map[int][]string{}
	for _, p := range people {
		byAge[p.Age] = append(byAge[p.Age], p.Name)
	}
	ages := slices.Collect(maps.Keys(byAge))
	sort.Ints(ages)
	fmt.Println(ages, byAge)
	clone := maps.Clone(byAge)
	delete(clone, 20)
	fmt.Println(len(byAge), len(clone), maps.EqualFunc(byAge, clone, func(a, b []string) bool { return slices.Equal(a, b) }))

	for _, x := range []float64{16, 2, -4} {
		r, err := SafeSqrt(x)
		fmt.Printf("%.6f %v %t\n", r, err, errors.Is(err, ErrNeg))
	}
	ri, _ := SafeSqrt(49)
	fmt.Println(ri)
	next, stop := iter.Pull(Take(Naturals(), 3))
	defer stop()
	for {
		v, ok := next()
		if !ok {
			break
		}
		fmt.Print(v, ";")
	}
	fmt.Println()
	for i, c := range slices.All([]rune("héllo")) {
		fmt.Printf("%d%c", i, c)
	}
	fmt.Println()
	chunks := slices.Collect(slices.Chunk([]int{1, 2, 3, 4, 5}, 2))
	fmt.Println(chunks)
}
