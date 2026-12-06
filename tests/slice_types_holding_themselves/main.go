// A slice type whose elements are its own type, type T []T, as Go's
// ddd.go declares, is translated and used.
package main

import "fmt"

type T []T

func depth(t T) int {
	best := 0
	for _, child := range t {
		if d := depth(child) + 1; d > best {
			best = d
		}
	}
	return best
}

func main() {
	leaf := T{}
	tree := T{leaf, T{leaf, leaf}, nil}
	tree = append(tree, T{T{T{}}})
	fmt.Println(len(tree), depth(tree), tree[2] == nil, len(tree[1]))
	fmt.Println(tree)
}
