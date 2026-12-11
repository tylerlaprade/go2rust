// gc evaluates a loop condition's calls before its other operands, each
// time the condition runs: n < bump() reads n after bump changes it.
package main

import "fmt"

var n int

func bump() int {
	n += 2
	return 5
}

type box struct{ v int }

var b = &box{}

func grow() int {
	b.v++
	return 3
}

func main() {
	iters := 0
	for n < bump() {
		iters++
	}
	fmt.Println("iterations", iters, "n", n)

	// With an init, a post statement and a continue, which still runs
	// the post statement and then the condition.
	sum := 0
	for i := 0; b.v < grow(); i++ {
		if i%2 == 0 {
			continue
		}
		sum += i
	}
	fmt.Println("sum", sum, "b.v", b.v)

	// A labeled loop whose condition moves, with a break out of it.
	m := map[string]int{"a": 1}
	count := 0
outer:
	for m["a"] < len(fmt.Sprint(m)) {
		m["a"]++
		count++
		if count > 10 {
			break outer
		}
	}
	fmt.Println("count", count, m["a"])
}
