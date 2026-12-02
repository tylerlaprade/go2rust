package main

import (
	"fmt"
	"slices"
)

// A slice of a function-local struct is sorted with a generic comparison,
// a function literal and a function value: each gets the arguments its own
// parameters take.

func compare[T any](a, b T) int { return 0 }

func main() {
	type pair struct{ a, b int }
	xs := []pair{{3, 1}, {1, 2}, {2, 3}}
	slices.SortFunc(xs, compare)
	fmt.Println(xs)
	slices.SortFunc(xs, func(x, y pair) int { return x.a - y.a })
	fmt.Println(xs)
	byB := func(x, y pair) int {
		x.b, y.b = y.b, x.b
		return y.b - x.b
	}
	slices.SortStableFunc(xs, byB)
	fmt.Println(xs)
}
