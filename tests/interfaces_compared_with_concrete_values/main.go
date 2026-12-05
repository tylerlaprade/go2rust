package main

import "fmt"

// A value of an interface compares with a value of a concrete type that
// implements it, as Go compares them: by the interface's dynamic type and
// value, a struct by its fields and a pointer by its address.

type Shape interface{ Area() float64 }

type Rect struct{ W, H float64 }

func (r Rect) Area() float64 { return r.W * r.H }

type Circle struct{ R float64 }

func (c *Circle) Area() float64 { return 3 * c.R * c.R }

type Token interface{ Text() string }

type Kind int

func (k Kind) Text() string { return fmt.Sprint("kind", int(k)) }

const EOF Kind = 0

func next(i int) Token {
	if i >= 2 {
		return EOF
	}
	return Kind(i + 1)
}

func main() {
	var s Shape = Rect{2, 3}
	r := Rect{2, 3}
	fmt.Println(s == Rect{3, 2}, s == Rect{2, 3}, s == r, r == s, s != r)
	c := &Circle{1}
	var t Shape = c
	fmt.Println(t == c, s == c, t == Shape(c), t != nil, t == &Circle{1})
	for i := 0; ; i++ {
		tok := next(i)
		if tok == EOF {
			fmt.Println("eof at", i)
			break
		}
		fmt.Println(tok.Text(), tok == Kind(1))
	}
}
