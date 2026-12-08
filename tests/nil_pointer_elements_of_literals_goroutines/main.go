package main

import (
	"fmt"
	"sync"
)

type Addr struct{ Zip int }

func count(xs []*Addr) int {
	n := 0
	for _, x := range xs {
		if x != nil {
			n++
		}
	}
	return n
}

func main() {
	results := make([]int, 3)
	var wg sync.WaitGroup
	for i := range results {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			results[i] = count([]*Addr{nil, {i}, nil, {i + 1}}[:i+1])
		}(i)
	}
	wg.Wait()
	fmt.Println(results, []*Addr{nil}, [2]*Addr{})
	ch := make(chan [2]*Addr, 1)
	go func() { ch <- [2]*Addr{} }()
	got := <-ch
	fmt.Println(got, got[1] == nil)
}
