// An array literal that gives a few of its elements leaves the rest
// zero without writing each one out: the translation wrote every
// element, so [100 << 20]byte{42} became a hundred million literals
// that rustc could not compile (Go's issue34395). Keyed elements are
// evaluated in the literal's order.
package main

import "fmt"

var big = [1 << 20]byte{42}

var sparse = [10]int{2: 5, 7: 9}

func main() {
	fmt.Println(big[0], big[1<<20-1], len(big))
	fmt.Println(sparse)
	var calls []string
	f := func(s string) int {
		calls = append(calls, s)
		return len(calls)
	}
	arr := [5]int{3: f("a"), 1: f("b")}
	fmt.Println(arr, calls)
	grid := [3][4]int{1: {2: 7}}
	fmt.Println(grid)
	full := [3]string{"x", "y", "z"}
	fmt.Println(full)
}
