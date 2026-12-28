package main

import (
	"fmt"
	"os"
	"strconv"
)

type node struct{ left, right *node }

func build(depth int) *node {
	if depth == 0 {
		return &node{}
	}
	return &node{build(depth - 1), build(depth - 1)}
}

func (n *node) count() int {
	if n.left == nil {
		return 1
	}
	return 1 + n.left.count() + n.right.count()
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	total := 0
	long := build(16)
	for range n {
		total += build(12).count()
	}
	total += long.count()
	fmt.Println(total)
}
