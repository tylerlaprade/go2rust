package main

import "fmt"

// Two local types named P, one shadowing the other, make two different
// struct type arguments that go/types spells alike. A local type named any
// moves under another name, so the copies' any keeps its meaning.

func Id[T any](v T) T { return v }

func Triple[A, B, C any](a A, b B, c C) struct {
	a A
	b B
	c C
} {
	return struct {
		a A
		b B
		c C
	}{a, b, c}
}

func id2[T interface{}](x T) T { return x }

func main() {
	type P struct{ x int }
	o := P{1}
	{
		type P struct{ y string }
		i := P{"i"}
		a := Id(Triple(o, i, o))
		b := Id(Triple(o, i, i))
		fmt.Println(a, b)
	}
	type any int
	_ = id2(any(0))
	fmt.Printf("%T %v\n", id2[interface{}](1), id2[interface{}](1))
}
