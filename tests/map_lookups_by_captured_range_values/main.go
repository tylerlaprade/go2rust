// m[name] in a closure that captures the range variable name, a string,
// a defined string or an int: the closure's copy of name is the key.
package main

import (
	"fmt"
	"sort"
)

type Code string

func main() {
	prices := map[string]int{"pen": 2, "cup": 5}
	names := []string{"pen", "cup", "ink"}
	var lookups []func() (int, bool)
	for _, name := range names {
		lookups = append(lookups, func() (int, bool) {
			p, ok := prices[name]
			return p, ok
		})
	}
	for i, f := range lookups {
		p, ok := f()
		fmt.Println(names[i], p, ok)
	}

	labels := map[Code]string{"a": "alpha", "b": "beta"}
	var show []func() string
	for _, c := range []Code{"b", "a"} {
		show = append(show, func() string { return string(c) + "=" + labels[c] })
	}
	for _, f := range show {
		fmt.Println(f())
	}

	squares := map[int]int{1: 1, 2: 4, 3: 9}
	var sums []int
	for _, n := range []int{3, 1} {
		add := func() { sums = append(sums, squares[n]+squares[n-1]) }
		add()
	}
	sort.Ints(sums)
	fmt.Println(sums)
}
