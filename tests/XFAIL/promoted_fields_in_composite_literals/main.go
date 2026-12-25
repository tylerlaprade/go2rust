package main

import "fmt"

type A struct {
	a int
	B
	D
	z int
}
type B struct {
	b string
	C
	b2 int
}
type C struct {
	c  any
	c2 [2]int
}
type D struct{ d, d2 int }
type P struct {
	*D
	name string
}
type G[T any] struct {
	Box[T]
	n int
}
type Box[T any] struct {
	val T
	In[T]
}
type In[T any] struct{ list []T }
type unnamed = struct {
	D
	k int
}
type Shadow struct {
	b string
	B
}

func f(s string) string { fmt.Print(s, " "); return s }
func n(i int) int       { fmt.Print(i, " "); return i }
func set(p *int) int    { *p += 10; return *p }

var global = A{b: "foo", d: 3}
var globalCalls = A{d2: n(1), b: f("g"), d: n(2), z: n(3)}

func try(name string, g func()) {
	defer func() { fmt.Println(name, recover()) }()
	g()
}

func generic[T any](v T) G[T] { return G[T]{val: v, list: []T{v, v}, n: 2} }

func main() {
	fmt.Printf("%+v\n%+v\n", global, globalCalls)
	fmt.Printf("%+v\n", A{a: 1, b: f("foo")})
	fmt.Printf("%+v\n", A{c: 2, b: "b"})
	fmt.Printf("%+v\n", *[]*A{{c: 3}}[0])
	fmt.Printf("%+v\n", map[string]A{"k": {c2: [2]int{1, 2}, d: 4}})
	fmt.Printf("%+v\n", [2]A{{d2: 1}, {z: 2, b2: 3}})
	fmt.Println(A{1, B{b: "foo"}, D{}, 0} == A{a: 1, b: "foo"}, A{B: B{C: C{c: "foo"}}} == A{c: "foo"})
	fmt.Printf("%+v\n", A{b: f("1"), d: n(2), c: f("3"), z: n(4), d2: n(5), a: n(6), b2: n(7)})
	i := 1
	fmt.Printf("%+v\n", A{b2: i, d: set(&i), c: i, d2: set(&i), a: i})
	fmt.Printf("%+v\n", A{D: D{d: n(1)}, b: f("2"), C: C{c: n(3)}, a: n(4)})
	fmt.Printf("%+v\n", *P{D: &D{1, 2}, name: "p"}.D)
	fmt.Printf("%+v\n%+v\n", generic(4), generic("x"))
	fmt.Printf("%+v\n", G[bool]{list: []bool{true}, val: true})
	fmt.Printf("%+v\n", unnamed{k: 1, d: 2})
	fmt.Printf("%+v\n", struct {
		A
		q int
	}{b: "deep", q: 1, c: 5, z: 6})
	fmt.Printf("%+v\n", Shadow{b: "outer", b2: 4, c: 1})
	var np *D
	var s []int
	try("order", func() { fmt.Println(A{b2: np.d, z: s[4], d: np.d2}) })
	try("order2", func() { fmt.Println(A{b2: 1, z: s[4], c: np.d}) })
	try("calls", func() { fmt.Println(A{b: f("x"), z: s[i], c: f("y")}) })
	p := &A{
		// the b
		b: "commented", // after b
		// the d
		d: 4,
		c: 7, // after c
		// last
	}
	p.B.b += "!"
	fmt.Printf("%+v\n", *p)
	x := A{
		b: "one line", c: func() int { return i }(),
		a: 3,
	}
	fmt.Printf("%+v\n", x)
}
