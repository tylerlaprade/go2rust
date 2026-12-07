package main

import (
	"errors"
	"fmt"
)

type Node struct{ Value int }

var Other = &Node{Value: 9}

var Last error = errors.New("last")

func main() {
	other := Other
	count := 0
	Other, count = (nil), 1
	fmt.Println(Other == nil, other.Value, count)
	p := &Node{3}
	var m map[string]int = map[string]int{"a": 1}
	var s = []int{1}
	p, m, s, count = (nil), (nil), (nil), 2
	fmt.Println(p == nil, m == nil, s == nil, len(m), len(s), count)
	Last, count = (nil), 3
	fmt.Println(Last == nil, count)
}
