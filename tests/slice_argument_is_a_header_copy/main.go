package main

import "fmt"

// A slice argument is a copy of the slice's header. Assigning the caller's
// variable while the function runs, from a closure or as a package-level
// variable, leaves the parameter as it was; the elements stay shared until
// an append moves the variable to a new array.

var items = []int{1, 2}

func resetAndLen(x []int) int {
	items = nil
	return len(x)
}

func main() {
	s := []int{1, 2}
	reset := func() { s = nil }
	f := func(x []int) int { reset(); return len(x) }
	fmt.Println(f(s), s == nil)

	t := []int{3, 4}
	g := func(x []int) int {
		t = append(t, 5)
		x[0] = 30
		return len(x)
	}
	fmt.Println(g(t), t)

	u := []int{6, 7}
	h := func(x []int) int {
		u[1] = 70
		return x[1]
	}
	fmt.Println(h(u), u)

	kept := items
	fmt.Println(resetAndLen(items), items == nil, kept)
}
