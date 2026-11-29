package main

import "fmt"

// A package-level slice stored in a map literal, a struct literal or a
// slice of slices is a header of its own there: a later assignment to the
// variable leaves it, and a write through either reaches the shared
// array (#438).

var sliced = []int{1, 2}
var empty []int

type holder struct{ items []int }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	m := map[int][]int{0: sliced, 1: empty}
	h := holder{items: sliced}
	rows := [][]int{sliced, empty}
	sliced[0] = 10
	sliced = []int{3}
	fmt.Println(m, m[1] == nil, h.items, rows, rows[1] == nil, sliced)
	m[0][1] = 20
	fmt.Println(h.items, rows[0])
}
