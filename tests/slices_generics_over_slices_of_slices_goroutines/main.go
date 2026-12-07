// A goroutine sorts a slice of slices with slices.SortFunc.
package main

import (
	"fmt"
	"slices"
)

func main() {
	done := make(chan [][]int)
	go func() {
		pairs := [][]int{{3, 1}, {1, 2}, {2, 0}}
		slices.SortFunc(pairs, func(a, b []int) int { return a[0] - b[0] })
		done <- pairs
	}()
	fmt.Println(<-done)
}
