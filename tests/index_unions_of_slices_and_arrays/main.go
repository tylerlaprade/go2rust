// A type parameter whose type set is slices, arrays and pointers to
// arrays of one element type is indexed, read and written, and has a
// length, though it has no core type (Go's test/typeparam/index2.go).
// Writing through a slice or a pointer writes the shared elements;
// writing an array writes the parameter's own copy.
package main

import "fmt"

type Grid [4]int

func set[T interface{ []int | [4]int | Grid | *[4]int }](x T, i, v int) int {
	x[i] = v
	x[0] += 100
	return x[i] + len(x)
}

func sum[T interface{ []float64 | [3]float64 }](x T) float64 {
	s := 0.0
	for i := 0; i < len(x); i++ {
		s += x[i]
	}
	return s
}

func try(f func()) {
	defer func() { fmt.Println("recovered:", recover()) }()
	f()
}

func main() {
	s := []int{1, 2, 3, 4, 5}
	a := [4]int{1, 2, 3, 4}
	g := Grid{5, 6, 7, 8}
	fmt.Println(set(s, 2, 30), s)
	fmt.Println(set(a, 1, 20), a)
	fmt.Println(set(g, 3, 9), g)
	fmt.Println(set(&a, 3, 40), a)
	fmt.Println(sum([]float64{0.5, 1.5}), sum([3]float64{1, 2, 3}))
	try(func() { set(s[:2], 2, 0) })
	try(func() { set(a, 4, 0) })
	var p *[4]int
	try(func() { set(p, 0, 0) })
}
