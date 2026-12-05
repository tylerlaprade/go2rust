package main

import "fmt"

// A value method compares its receiver with another value of its type:
// p == o, o != p and p == Point{}. The receiver was compared as the
// reference the method has, which does not build.

type Point struct{ X, Y int }

func (p Point) Equal(o Point) bool { return p == o }

func (p Point) Differs(o Point) bool { return o != p }

func (p Point) IsZero() bool { return p == Point{} }

func (p Point) Same(o *Point) bool { return o != nil && p == *o }

type Pair struct {
	Name string
	At   Point
}

func (a Pair) Equal(b Pair) bool { return a == b && a.At.Equal(b.At) }

func main() {
	p, q := Point{1, 2}, Point{1, 2}
	fmt.Println(p.Equal(q), p.Differs(q), p.IsZero(), Point{}.IsZero(), p.Same(&q), p.Same(nil))
	q.Y = 3
	fmt.Println(p.Equal(q), p.Differs(q))
	a := Pair{"a", p}
	fmt.Println(a.Equal(Pair{"a", Point{1, 2}}), a.Equal(Pair{"b", p}))
}
