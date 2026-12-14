package main

import "fmt"

type Seq interface{ []int | [5]int }

type A[T Seq] struct {
	val T
}

// The address of an element of a value of a type parameter that may be
// a slice or an array: a slice's shared element, or the element of the
// receiver's own copy of the array.
func (a A[T]) Bump(i int) int {
	p := &a.val[i]
	*p += 10
	return a.val[i]
}

func set[T Seq](s T, i int) T {
	q := &s[i]
	*q = 7
	return s
}

func main() {
	var x A[[]int]
	x.val = make([]int, 4)
	fmt.Println(x.Bump(3), x.val)

	var y A[[5]int]
	fmt.Println(y.Bump(3), y.val)

	fmt.Println(set([]int{1, 2, 3}, 1), set([5]int{1, 2, 3}, 2))
}
