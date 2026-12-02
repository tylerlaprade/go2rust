package main

import "fmt"

// Go evaluates a call's arguments that call before its other operands,
// so an argument call that changes a variable passed before it is seen.

func show(a, b int) { fmt.Println(a, b) }

type R struct{ n int }

func useR(r R, k int) { fmt.Println(r.n, k) }

func main() {
	a := 1
	f := func() int { a++; return a }
	fmt.Println(a, f())
	show(a, f())
	g := show
	g(a, f())
	r := R{1}
	h := func() int { r.n = 9; return 2 }
	useR(r, h())
	u := useR
	r = R{1}
	u(r, h())
	m := map[string]int{"k": 1}
	setK := func() int { m["k"] = 5; return 0 }
	show(m["k"], setK())
	xs := []int{1}
	grow := func() int { xs[0] = 8; return 1 }
	show(xs[0], grow())
}
