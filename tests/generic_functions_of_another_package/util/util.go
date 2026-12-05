// Package util has generic functions that the main package calls. Each call
// is a copy written for its types, as a call of slices.Index is.
package util

// Index is where x first is in xs, or -1.
func Index[T comparable](xs []T, x T) int {
	for i, v := range xs {
		if v == x {
			return i
		}
	}
	return -1
}

// Last is xs's last element, and whether it has one.
func Last[T any](xs []T) (T, bool) {
	var zero T
	if len(xs) == 0 {
		return zero, false
	}
	return xs[len(xs)-1], true
}

// Count is how many elements of xs keep takes.
func Count[T any](xs []T, keep func(T) bool) int {
	n := 0
	for _, x := range xs {
		if keep(x) {
			n = add(n, 1)
		}
	}
	return n
}

func add(a, b int) int { return a + b }

// Reverse reverses xs in place.
func Reverse[T any](xs []T) {
	for i, j := 0, len(xs)-1; i < j; i, j = i+1, j-1 {
		xs[i], xs[j] = xs[j], xs[i]
	}
}

var seen int

// Seen returns x and counts the call, in a variable of this package: a copy
// would count in a variable of its own, so the call stays this package's.
func Seen[T any](x T) T {
	seen++
	return x
}

func SeenCount() int { return seen }
