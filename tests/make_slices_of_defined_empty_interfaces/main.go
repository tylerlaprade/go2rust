package main

import "fmt"

// make([]Value, n, cap) for a type Value defined as interface{} fills the
// spare capacity with nil interface values, as make([]any, n, cap) does.

type Value interface{}

type Shape interface{ Area() float64 }

type Sq float64

func (s Sq) Area() float64 { return float64(s * s) }

func main() {
	a := make([]any, 1, 4)
	b := make([]Value, 1, 4)
	c := make([]Shape, 1, 4)
	d := make([]fmt.Stringer, 0, 2)
	e := make([]error, 2, 3)
	a = append(a, 2)
	b = append(b, "x")
	c = append(c, Sq(3))
	fmt.Println(a, b, len(c), c[0] == nil, c[1].Area(), d == nil, cap(d), e)
	a = a[:4]
	b = b[:3]
	fmt.Println(a, b, a[3] == nil, b[2] == nil)
}
