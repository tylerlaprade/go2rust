package main

import "fmt"

// Calls through function values and method expressions keep Go's order:
// one call's results fill the fixed parameters and then the variadic
// ones, a nil function panics only after its arguments are evaluated, a
// receiver dereferenced by a method expression is dereferenced after the
// other arguments, and a value receiver of a function type is the function
// as it was at the call.

type R struct{ n int }

func (r R) M(a int, rest ...int) int { return r.n + a + len(rest) }

func (r R) Div(a int) int { return r.n + a }

type F func() int

// Sum calls its receiver twice.
func (f F) Sum() int {
	a := f()
	return a + f()
}

var count int

func pair() (int, int) {
	count++
	return 1, 2
}

func triple() (int, int, int) { return 1, 2, 3 }

func pairR() (R, int) { return R{10}, 1 }

func tripleR() (R, int, int) { return R{10}, 1, 2 }

func show(a any, b int) { fmt.Println(a, b) }

func slice() ([]int, int) { return []int{7, 8}, 9 }

func main() {
	f := func(a, b int, rest ...int) int { return a + b + len(rest) }
	fmt.Println(f(pair()), f(triple()))
	fmt.Println(R.M(pairR()), R.M(tripleR()))
	show(slice())

	func() {
		defer func() { fmt.Println("recovered:", recover() != nil, count) }()
		var g func(int, int) int
		_ = g(pair())
	}()

	func() {
		defer func() { fmt.Println("recovered:", recover()) }()
		var p *R
		z := 0
		_ = (*R).Div(p, 1/z)
	}()

	// The first call assigns current, which Sum's receiver does not see.
	var current F
	current = func() int {
		current = func() int { return 7 }
		return 4
	}
	fmt.Println(current.Sum(), F.Sum(current))
}
