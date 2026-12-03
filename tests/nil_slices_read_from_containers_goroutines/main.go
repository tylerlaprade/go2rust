package main

import "fmt"

// A nil slice read out of a [][]T, a struct, an array, a map or an
// interface into a variable is still nil.
type node struct{ kids []int }

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	grid := make([][]int, 3)
	row := grid[0]
	fmt.Println(row == nil, row != nil, grid[1] == nil, len(row))
	if row == nil {
		row = []int{7}
	}
	fmt.Println(row, row == nil)

	m := map[string][]int{}
	v := m["missing"]
	fmt.Println(v == nil)

	nodes := []node{{}, {kids: []int{1}}}
	k := nodes[0].kids
	fmt.Println(k == nil, nodes[1].kids == nil)

	var arr [2][]string
	a := arr[0]
	fmt.Println(a == nil)

	var s []any
	var boxed any = s
	plain := boxed.([]any)
	fmt.Println(plain == nil, len(plain))

	var empty []int = []int{}
	fmt.Println(empty == nil, empty != nil)
}
