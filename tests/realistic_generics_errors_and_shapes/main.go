// A program of the everyday kind: generic functions and types, wrapped
// errors unwrapped with errors.Is and errors.As, interface values asserted
// to fmt.Stringer, a matrix type, maps of slices, sorting and a recovered
// index panic.
package main

import (
	"errors"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

type Number interface {
	~int | ~int64 | ~float64
}

func Sum[T Number](xs []T) T {
	var t T
	for _, x := range xs {
		t += x
	}
	return t
}

func Map[T, U any](xs []T, f func(T) U) []U {
	out := make([]U, 0, len(xs))
	for _, x := range xs {
		out = append(out, f(x))
	}
	return out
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

type Pair[K comparable, V any] struct {
	Key K
	Val V
}

var ErrNotFound = errors.New("not found")

type ParseError struct {
	Line int
	Err  error
}

func (e *ParseError) Error() string { return "line " + strconv.Itoa(e.Line) + ": " + e.Err.Error() }
func (e *ParseError) Unwrap() error { return e.Err }

func parse(lines []string) (map[string]int, error) {
	out := make(map[string]int)
	for i, l := range lines {
		k, v, ok := strings.Cut(l, "=")
		if !ok {
			return nil, &ParseError{Line: i + 1, Err: ErrNotFound}
		}
		n, err := strconv.Atoi(strings.TrimSpace(v))
		if err != nil {
			return nil, &ParseError{Line: i + 1, Err: err}
		}
		out[strings.TrimSpace(k)] = n
	}
	return out, nil
}

type Shape interface{ Area() float64 }
type Rect struct{ W, H float64 }
type Circle struct{ R float64 }

func (r Rect) Area() float64   { return r.W * r.H }
func (c Circle) Area() float64 { return 3 * c.R * c.R }
func (r Rect) String() string  { return fmt.Sprintf("Rect(%gx%g)", r.W, r.H) }

type Matrix [][]float64

func (m Matrix) Mul(o Matrix) Matrix {
	r := make(Matrix, len(m))
	for i := range m {
		r[i] = make([]float64, len(o[0]))
		for j := range o[0] {
			for k := range o {
				r[i][j] += m[i][k] * o[k][j]
			}
		}
	}
	return r
}

func main() {
	fmt.Println(Sum([]int{1, 2, 3}), Sum([]float64{1.5, 2.5}))
	strs := Map([]int{1, 2, 3}, func(i int) string { return strings.Repeat("*", i) })
	fmt.Println(strs, len(strs))

	var st Stack[string]
	st.Push("a")
	st.Push("b")
	v, ok := st.Pop()
	fmt.Println(v, ok, len(st.items))
	st.Pop()
	v, ok = st.Pop()
	fmt.Printf("%q %v\n", v, ok)

	pairs := []Pair[string, int]{{"b", 2}, {"a", 1}, {"c", 3}}
	slices.SortFunc(pairs, func(x, y Pair[string, int]) int { return strings.Compare(x.Key, y.Key) })
	fmt.Println(pairs)

	m, err := parse([]string{"a = 1", "b=2"})
	fmt.Println(m, err)
	_, err = parse([]string{"a=1", "oops"})
	var pe *ParseError
	fmt.Println(err, errors.Is(err, ErrNotFound), errors.As(err, &pe), pe.Line)
	_, err = parse([]string{"x=abc"})
	fmt.Println(err)
	var ne *strconv.NumError
	if errors.As(err, &ne) {
		fmt.Println("num error:", ne.Func, ne.Num)
	}

	shapes := []Shape{Rect{2, 3}, Circle{1}, Rect{1, 1}}
	total := 0.0
	for _, s := range shapes {
		total += s.Area()
		if st, ok := s.(fmt.Stringer); ok {
			fmt.Println("stringer:", st)
		}
	}
	fmt.Printf("%.2f\n", total)

	a := Matrix{{1, 2}, {3, 4}}
	fmt.Println(a.Mul(Matrix{{0, 1}, {1, 0}}))

	groups := map[bool][]int{}
	for i := 0; i < 7; i++ {
		groups[i%2 == 0] = append(groups[i%2 == 0], i)
	}
	fmt.Println(groups[true], groups[false])

	keys := make([]string, 0)
	counts := map[string]int{"x": 3, "y": 1, "z": 2}
	for k := range counts {
		keys = append(keys, k)
	}
	slices.Sort(keys)
	slices.SortStableFunc(keys, func(a, b string) int { return counts[b] - counts[a] })
	fmt.Println(keys, slices.Index(keys, "y"), slices.Contains(keys, "q"))

	fmt.Fprintln(os.Stderr, "done")
	defer fmt.Println("deferred exit")
	func() {
		defer func() { fmt.Println("recovered:", recover()) }()
		var arr []int
		_ = arr[3]
	}()
}
