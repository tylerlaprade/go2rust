// A program of the everyday kind: a generic set with an iterator, generic
// pairs and constraints, range over functions, maps and slices helpers,
// struct and defined array map keys, a recursive closure, sync.Once and an
// atomic counter, a select with a default, and time formatting.
package main

import (
	"cmp"
	"fmt"
	"iter"
	"maps"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

type Ordered interface {
	~int | ~float64 | ~string
}

type Set[T comparable] struct{ m map[T]struct{} }

func NewSet[T comparable](xs ...T) *Set[T] {
	s := &Set[T]{m: map[T]struct{}{}}
	for _, x := range xs {
		s.Add(x)
	}
	return s
}
func (s *Set[T]) Add(x T)           { s.m[x] = struct{}{} }
func (s *Set[T]) Has(x T) bool      { _, ok := s.m[x]; return ok }
func (s *Set[T]) Len() int          { return len(s.m) }
func (s *Set[T]) All() iter.Seq[T] {
	return func(yield func(T) bool) {
		for k := range s.m {
			if !yield(k) {
				return
			}
		}
	}
}

func SortedOf[T Ordered](seq iter.Seq[T]) []T {
	out := slices.Collect(seq)
	slices.Sort(out)
	return out
}

type Pair[A any, B any] struct {
	First  A
	Second B
}

func Zip[A, B any](as []A, bs []B) []Pair[A, B] {
	n := min(len(as), len(bs))
	out := make([]Pair[A, B], n)
	for i := range n {
		out[i] = Pair[A, B]{as[i], bs[i]}
	}
	return out
}

func MaxBy[T any, K cmp.Ordered](xs []T, key func(T) K) (best T) {
	for i, x := range xs {
		if i == 0 || key(x) > key(best) {
			best = x
		}
	}
	return
}

func Fib() iter.Seq2[int, int] {
	return func(yield func(int, int) bool) {
		a, b := 0, 1
		for i := 0; ; i++ {
			if !yield(i, a) {
				return
			}
			a, b = b, a+b
		}
	}
}

type Grid [2][2]int

func main() {
	s := NewSet("b", "a", "c", "a")
	fmt.Println(s.Len(), s.Has("a"), s.Has("z"), SortedOf(s.All()))
	for i, f := range Fib() {
		if i >= 10 {
			break
		}
		fmt.Print(f, " ")
	}
	fmt.Println()
	ps := Zip([]string{"x", "y", "z"}, []int{1, 2})
	fmt.Printf("%v %+v\n", ps, ps[1])
	fmt.Println(MaxBy([]string{"go", "rust", "c"}, func(s string) int { return len(s) }))

	m := map[string]int{"b": 2, "a": 1, "c": 3}
	keys := slices.Sorted(maps.Keys(m))
	fmt.Println(keys, slices.Max(slices.Collect(maps.Values(m))))
	clear(m)
	fmt.Println(len(m))

	type point struct{ x, y int }
	seen := map[point]bool{{1, 2}: true}
	fmt.Println(seen[point{1, 2}], seen[point{2, 1}], point{1, 2} == point{1, 2})
	gk := map[Grid]string{{{1, 2}, {3, 4}}: "g"}
	fmt.Println(gk[Grid{{1, 2}, {3, 4}}])

	ops := map[string]func(int, int) int{
		"add": func(a, b int) int { return a + b },
		"mul": func(a, b int) int { return a * b },
	}
	for _, k := range slices.Sorted(maps.Keys(ops)) {
		fmt.Print(k, "=", ops[k](6, 7), " ")
	}
	fmt.Println()

	var fact func(int) int
	fact = func(n int) int {
		if n <= 1 {
			return 1
		}
		return n * fact(n-1)
	}
	fmt.Println(fact(10))

	var once sync.Once
	var hits atomic.Int64
	var wg sync.WaitGroup
	for i := 0; i < 50; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			once.Do(func() { fmt.Println("init once") })
			hits.Add(2)
		}()
	}
	wg.Wait()
	fmt.Println(hits.Load())

	ch := make(chan int, 1)
	select {
	case v := <-ch:
		fmt.Println("got", v)
	default:
		fmt.Println("empty")
	}
	t := time.Date(2024, time.February, 29, 13, 4, 5, 0, time.UTC)
	fmt.Println(t.Format("2006-01-02 15:04:05 Mon"), t.Add(36*time.Hour).Format(time.RFC3339), t.Weekday(), t.YearDay())
	anon := []struct {
		Name string
		Ok   bool
	}{{"a", true}, {"b", false}}
	fmt.Printf("%v %+v\n", anon, anon[1])
	idx, found := slices.BinarySearch([]int{1, 3, 5, 7}, 5)
	fmt.Println(idx, found, strings.Count("cheese", "e"))
}
