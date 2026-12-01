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

// Narrow, too, has Inner's method without embedding it.
type Narrow interface {
	A() string
	N() string
}

type n struct{}

func (n) A() string { return "na" }
func (n) N() string { return "nn" }

type v struct{ n int }

func (v) A() string { return "a" }
func (v) B() string { return "b" }
func (v) C() string { return "c" }
func (v) W() string { return "w" }

type p struct{ n int }

func (*p) A() string { return "pa" }
func (*p) B() string { return "pb" }

func innerOf(tag string, value Inner) Inner {
	fmt.Print(tag, " ")
	return value
}

func outerOf(tag string, value Outer) Outer {
	fmt.Print(tag, " ")
	return value
}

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

	// The operands run in source order, whichever is the wider.
	fmt.Println(innerOf("inner first", v{1}) == outerOf("then outer", v{1}))
	fmt.Println(outerOf("outer first", v{1}) == innerOf("then inner", v{2}))

	// A call that assigns the other operand runs before either is read, and
	// an operand converted from the other reads it.
	cur := Outer(v{1})
	reset := func() Inner { cur = nil; return v{1} }
	fmt.Println(cur == reset(), cur == nil)
	var in Inner = v{3}
	flip := func() Outer { in = v{4}; return v{4} }
	fmt.Println(in == flip())
	again := Outer(v{5})
	fmt.Println(again == Inner(again), Inner(again) == again)
	// A call in the right operand runs before an element of a map on the
	// left is read, as gc orders them.
	m := map[int]Inner{0: v{}}
	drop0 := func() Outer { delete(m, 0); return v{} }
	fmt.Println(m[0] == drop0(), len(m))

	// An Inner holding a Wide compares as the Wide it holds, with another
	// Inner and with a Wide (#531).
	var wideOne Wide = v{1}
	var innerOfWide Inner = wideOne
	var innerOfV Inner = v{1}
	var otherWide Wide = v{1}
	var innerOfOther Inner = otherWide
	fmt.Println(innerOfWide == innerOfV, innerOfV == innerOfWide, innerOfWide == f, innerOfWide == innerOfOther)
	fmt.Println(wideOne == innerOfWide, innerOfWide == wideOne, w == innerOfWide)
	// Values adapted from two interfaces, of two dynamic types.
	var innerOfNarrow Inner = Narrow(n{})
	fmt.Println(innerOfNarrow == innerOfWide, innerOfWide == innerOfNarrow)

	var nilOuter Outer
	var nilInner Inner
	fmt.Println(nilOuter == nilInner, nilOuter == e, e == nilOuter)
}
