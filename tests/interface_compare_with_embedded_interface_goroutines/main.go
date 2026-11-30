package main

import "fmt"

type Inner interface{ A() string }

// Outer embeds Inner.
type Outer interface {
	Inner
	B() string
}

// Deep embeds Inner through Outer.
type Deep interface {
	Outer
	C() string
}

// Wide has Inner's method without embedding it.
type Wide interface {
	A() string
	W() string
}

type v struct{ n int }

func (v) A() string { return "a" }
func (v) B() string { return "b" }
func (v) C() string { return "c" }
func (v) W() string { return "w" }

type p struct{ n int }

func (*p) A() string { return "pa" }
func (*p) B() string { return "pb" }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	var d Outer = v{1}
	var e Inner = d
	fmt.Println(d == e, e == d, d != e)

	var f Inner = v{2}
	fmt.Println(d == f, f == d, d != f)

	ptr := &p{1}
	var g Outer = ptr
	var h Inner = ptr
	var i Inner = &p{1}
	fmt.Println(g == h, h == g, g == i, i == g)

	var deep Deep = v{1}
	var outerOfDeep Outer = deep
	var innerOfDeep Inner = deep
	fmt.Println(deep.A(), outerOfDeep.A(), outerOfDeep.B(), innerOfDeep.A())
	fmt.Println(deep == e, e == deep, deep == f, outerOfDeep == innerOfDeep)

	var w Wide = v{1}
	fmt.Println(w == e, e == w, w == f, f == w)

	var nilOuter Outer
	var nilInner Inner
	fmt.Println(nilOuter == nilInner, nilOuter == e, e == nilOuter)
}
