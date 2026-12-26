package main

import (
	"fmt"
	"iter"
)

func at(p *int) *int { return p }

func pairs(vs ...int) iter.Seq2[int, int] {
	return func(yield func(int, int) bool) {
		for i, v := range vs {
			if !yield(i, v) {
				return
			}
		}
	}
}

type yieldFunc func(int, int) bool

func named(vs ...int) func(yieldFunc) {
	return func(yield yieldFunc) {
		for i, v := range vs {
			if !yield(i, v) {
				return
			}
		}
	}
}

type yieldNone func() bool
type yieldOne[T any] func(T) bool
type seq[T any] func(yieldOne[T])

func none(yield yieldNone) { _ = yield() && yield() }
func ones[T any](vs ...T) seq[T] {
	return func(yield yieldOne[T]) {
		for _, v := range vs {
			if !yield(v) {
				return
			}
		}
	}
}

func main() {
	var i, v int
	for *at(&i), *at(&v) = range pairs(5, 6) {
		fmt.Println(i, v)
	}
	for k, v := range named(1, 2, 3) {
		if k == 2 {
			break
		}
		fmt.Println(k, v)
	}
	for range none {
		fmt.Println("none")
	}
	for s := range ones("a", "b") {
		fmt.Println(s)
	}
	for i = range ones(7, 8) {
	}
	fmt.Println(i)
	var s string
	for *(&s) = range ones("p", "q") {
	}
	var arr [2]int
	for arr[i-8], *(&i) = range pairs(8, 8) {
	}
	fmt.Println(s, arr, i)
}
