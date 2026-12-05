package main

import (
	"fmt"
	"strings"
)

type acc struct {
	total int
	parts []int
}

func (a *acc) add(xs ...int) int {
	for _, x := range xs {
		a.total += x
	}
	return a.total
}

func sum(xs ...int) int {
	t := 0
	for _, x := range xs {
		t += x
	}
	return t
}

// scale changes the caller's elements: a spread slice is shared, not copied.
func scale(k int, xs ...int) {
	for i := range xs {
		xs[i] *= k
	}
}

func join(sep string, words ...string) string { return strings.Join(words, sep) }

func main() {
	groups := [][]int{{1, 2}, {3}, {}, {4, 5, 6}}
	a := &acc{parts: []int{10, 20}}
	for i, g := range groups {
		fmt.Println(i, sum(g...), a.add(g...))
	}
	byName := map[string][]int{"x": {7, 8}}
	for k, v := range byName {
		fmt.Println(k, sum(v...), a.add(v...))
	}
	fmt.Println(sum(groups[3]...), sum(groups[3][1:]...), sum(a.parts...), sum(append(groups[0], 100)...))
	for _, g := range groups {
		scale(10, g...)
	}
	fmt.Println(groups)
	scale(2, groups[0]...)
	fmt.Println(groups[0])
	sentences := [][]string{{"a", "b"}, {"go", "to", "rust"}}
	for _, words := range sentences {
		fmt.Println(join("-", words...))
	}
	var none []int
	fmt.Println(sum(none...), sum())
}
