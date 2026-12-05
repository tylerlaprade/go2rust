// A generic binary search tree walked with recursive closures, a generic
// Largest over a Shape constraint, ~string and number constraints, and a
// generic Zip of a defined string type.
package main

import (
	"cmp"
	"errors"
	"fmt"
	"strings"
)

type Tree[T cmp.Ordered] struct {
	root *node[T]
	size int
}

type node[T cmp.Ordered] struct {
	val         T
	left, right *node[T]
}

func (t *Tree[T]) Insert(v T) bool {
	p := &t.root
	for *p != nil {
		switch c := cmp.Compare(v, (*p).val); {
		case c < 0:
			p = &(*p).left
		case c > 0:
			p = &(*p).right
		default:
			return false
		}
	}
	*p = &node[T]{val: v}
	t.size++
	return true
}

func (t *Tree[T]) Walk(f func(T)) {
	var walk func(n *node[T])
	walk = func(n *node[T]) {
		if n == nil {
			return
		}
		walk(n.left)
		f(n.val)
		walk(n.right)
	}
	walk(t.root)
}

func (t *Tree[T]) Height() int {
	var h func(n *node[T]) int
	h = func(n *node[T]) int {
		if n == nil {
			return 0
		}
		return 1 + max(h(n.left), h(n.right))
	}
	return h(t.root)
}

type Shape interface {
	Area() float64
	Name() string
}

type Rect struct{ W, H float64 }
type Circle struct{ R float64 }

func (r Rect) Area() float64   { return r.W * r.H }
func (r Rect) Name() string    { return "rect" }
func (c Circle) Area() float64 { return 3 * c.R * c.R }
func (c Circle) Name() string  { return "circle" }

func Largest[S Shape](shapes []S) (S, error) {
	var best S
	if len(shapes) == 0 {
		return best, errors.New("no shapes")
	}
	best = shapes[0]
	for _, s := range shapes[1:] {
		if s.Area() > best.Area() {
			best = s
		}
	}
	return best, nil
}

type Stringish interface{ ~string }

func JoinAll[S Stringish](xs []S, sep string) string {
	parts := make([]string, len(xs))
	for i, x := range xs {
		parts[i] = strings.ToUpper(string(x))
	}
	return strings.Join(parts, sep)
}

type Color string

type Number interface{ ~int | ~float64 }

func SumMap[K comparable, V Number](m map[K]V) V {
	var s V
	for _, v := range m {
		s += v
	}
	return s
}

type Pair[A, B any] struct {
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

func main() {
	var t Tree[int]
	for _, v := range []int{5, 3, 8, 1, 4, 7, 9, 3} {
		t.Insert(v)
	}
	var vals []string
	t.Walk(func(v int) { vals = append(vals, fmt.Sprint(v)) })
	fmt.Println(strings.Join(vals, ","), t.size, t.Height())
	var ts Tree[string]
	for _, w := range strings.Fields("pear apple fig apple") {
		ts.Insert(w)
	}
	ts.Walk(func(s string) { fmt.Print(s, " ") })
	fmt.Println(ts.size)

	rects := []Rect{{1, 2}, {3, 4}, {2, 2}}
	r, err := Largest(rects)
	fmt.Println(r, err)
	shapes := []Shape{Rect{1, 1}, Circle{2}, Rect{3, 3}}
	s, _ := Largest(shapes)
	fmt.Println(s.Name(), s.Area())
	_, err = Largest([]Circle{})
	fmt.Println(err)
	fmt.Println(JoinAll([]Color{"red", "blue"}, "+"), JoinAll([]string{"a"}, "-"))
	fmt.Println(SumMap(map[string]int{"a": 1, "b": 2}), SumMap(map[int]float64{1: 1.5, 2: 2.25}))
	fmt.Println(Zip([]int{1, 2, 3}, []string{"a", "b"}))
	fmt.Printf("%+v\n", Zip([]Color{"x"}, []bool{true}))
}
