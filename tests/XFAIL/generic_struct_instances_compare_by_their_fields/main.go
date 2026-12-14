package main

import "fmt"

// An instance of a generic struct type is comparable, as an interface
// map key or with ==, when its fields' types are, though the generic
// type's own fields may not be (V any): Pair[string, int] compares, and
// Box[[]int] panics.
type Pair[K comparable, V any] struct {
	K K
	V V
}

type Box[T any] struct{ v T }

type Grid[T any] [2]T

func main() {
	m := map[any]int{}
	m[Pair[string, int]{"a", 1}] = 1
	m[Pair[string, int]{"a", 1}]++
	m[Box[float64]{2}] = 3
	m[Grid[int]{1, 2}] = 4
	fmt.Println(len(m), m[Pair[string, int]{"a", 1}], m[Box[float64]{2}], m[Grid[int]{1, 2}])
	var x, y any = Box[int]{1}, Box[int]{1}
	fmt.Println(x == y, x != any(Box[int]{2}))
	defer func() { fmt.Println("recovered:", recover()) }()
	var f, g any = Box[[]int]{nil}, Box[[]int]{nil}
	fmt.Println(f == g)
}
