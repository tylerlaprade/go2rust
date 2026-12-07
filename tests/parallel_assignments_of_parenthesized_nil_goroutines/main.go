package main

import (
	"errors"
	"fmt"
	"sync"
)

type Node struct{ Value int }

var Other = &Node{Value: 9}

var Last error = errors.New("last")

func main() {
	var wg sync.WaitGroup
	other := Other
	count := 0
	wg.Add(1)
	go func() {
		defer wg.Done()
		Other, count = (nil), 1
	}()
	wg.Wait()
	fmt.Println(Other == nil, other.Value, count)
	p := &Node{3}
	var m map[string]int = map[string]int{"a": 1}
	var s = []int{1}
	done := make(chan bool)
	go func() {
		p, m, s, count = (nil), (nil), (nil), 2
		done <- true
	}()
	<-done
	fmt.Println(p == nil, m == nil, s == nil, len(m), len(s), count)
	Last, count = (nil), 3
	fmt.Println(Last == nil, count)
}
