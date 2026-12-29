package main

import (
	"fmt"
	"runtime/debug"
)

func at(v []int, i int) int { return v[i] }

func sum(v []int, i int) int {
	return at(v, i) +
		at(v, 0)
}

func main() {
	defer func() {
		recover()
		debug.PrintStack()
	}()
	fmt.Println(sum([]int{1, 2}, 1))
	fmt.Println(sum(nil, 4))
}
