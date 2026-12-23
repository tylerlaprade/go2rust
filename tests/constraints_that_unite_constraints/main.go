package main

import "fmt"

type Ordered interface {
	~int | ~int64 | ~float64
}

type Complex interface {
	~complex64 | ~complex128
}

// A constraint whose union's terms are constraints: its types are
// theirs, and their operations its.
type Numeric interface {
	Ordered | Complex
}

func Diff[T Numeric](a, b T) T {
	return a - b
}

func Scale[T Numeric](xs []T, k T) []T {
	out := make([]T, len(xs))
	for i, x := range xs {
		out[i] = x * k
	}
	return out
}

type Meters float64

func main() {
	fmt.Println(Diff(7, 3), Diff(2.5, 0.5), Diff(3+4i, 1+1i), Diff(Meters(5), 2))
	fmt.Println(Scale([]int{1, 2, 3}, 2), Scale([]complex64{1 + 1i}, 2i))
}
