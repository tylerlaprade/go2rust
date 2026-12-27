package main

import "fmt"

type point struct{ x, y int }

func (p point) sum() int { return p.x + p.y }

type pair[T any] struct{ a, b T }

func tagged(p point) string {
	switch p {
	case point{}:
		return "zero"
	case point{1, 2}, point{2, 1}:
		return "three"
	case (point{3, 4}):
		return "seven"
	}
	return "other"
}

func untagged(p point, n int) string {
	switch {
	case p == point{1, 2} && n > 0:
		return "one, two"
	case point{5, 5} == p:
		return "fives"
	case n == point{2, 2}.sum():
		return "four"
	case n == point{y: 9}.y:
		return "nine"
	case n == [2]point{{1, 1}, {6, 0}}[1].x:
		return "six"
	}
	return "other"
}

func generic[T comparable](p pair[T], a T) bool {
	switch p {
	case pair[T]{a, a}:
		return true
	}
	return false
}

func boxed(v any) string {
	switch v {
	case point{1, 2}:
		return "point"
	case struct{ x int }{1}:
		return "unnamed"
	}
	return "other"
}

func main() {
	fmt.Println(tagged(point{}), tagged(point{2, 1}), tagged(point{3, 4}), tagged(point{9, 9}))
	fmt.Println(untagged(point{1, 2}, 1), untagged(point{5, 5}, 0), untagged(point{}, 4), untagged(point{}, 9), untagged(point{}, 6), untagged(point{}, 0))
	fmt.Println(generic(pair[string]{"a", "a"}, "a"), generic(pair[int]{1, 2}, 1))
	fmt.Println(boxed(point{1, 2}), boxed(struct{ x int }{1}), boxed(1))
}
