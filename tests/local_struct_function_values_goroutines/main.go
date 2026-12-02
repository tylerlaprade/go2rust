package main

import (
	"cmp"
	"fmt"
	"slices"
)

// A function literal takes and returns a struct type declared in the
// function as the struct itself: a call's result prints, and a sort's
// comparison gets the elements.

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	type local struct{ x int }
	f := func(a, b local) int { return a.x - b.x }
	fmt.Println(f(local{3}, local{1}))
	g := func(l local) local { l.x++; return l }
	v := local{5}
	fmt.Println(g(v), v, g(g(v)).x)
	w := g(v)
	w.x *= 10
	fmt.Println(w, v)

	ls := []local{{2}, {3}, {1}}
	slices.SortFunc(ls, func(a, b local) int { return cmp.Compare(a.x, b.x) })
	fmt.Println(ls)
	slices.SortFunc(ls, func(a, b local) int { return b.x - a.x })
	fmt.Println(ls)
	// The comparison's parameters are copies: changing one leaves the
	// slice's elements as they are.
	slices.SortFunc(ls, func(a, b local) int { a.x *= 100; return a.x - b.x*100 })
	fmt.Println(ls)
	type pair struct {
		name string
		n    int
	}
	ps := []pair{{"b", 2}, {"a", 1}}
	slices.SortFunc(ps, func(a, b pair) int { return a.n - b.n })
	var first pair = func() pair { return ps[0] }()
	var zero pair
	zero.n = 9
	fmt.Println(ps, first, zero)
}
