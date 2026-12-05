package main

import "fmt"

// var g Op = fs[1] takes the func value in a slice element into a cell of
// g's own, as g := fs[1] does: assigning g leaves the element alone.

type Op func(int) int

func main() {
	fs := []Op{func(x int) int { return x + 1 }, func(x int) int { return x * 3 }}
	fs2 := []func(int) int{func(x int) int { return x + 1 }}
	a := fs2[0]
	var b = fs2[0]
	c := fs[0]
	var d Op
	d = fs[1]
	fmt.Println(a(1), b(1), c(1), d(1))
	var o = fs[1]
	var g Op = fs[1]
	var n func(int) int = fs[0]
	fmt.Println(o(2), g(2), n(2))
	b = func(x int) int { return -x }
	o = nil
	g = func(x int) int { return 100 }
	n = nil
	fmt.Println(fs2[0](5), fs[1](5), fs[0](5), b(5), o == nil, g(0), n == nil)
}
