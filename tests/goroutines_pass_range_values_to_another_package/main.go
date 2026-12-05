package main

import (
	"fmt"
	"sync"

	"example.com/rangevaluespkg/stats"
)

func main() {
	groups := [][]int{{1, 2}, nil, {7}, {4, 4, 4}}
	products := make([]int, len(groups))
	totals := make([]int, len(groups))
	labels := make([]string, len(groups))
	words := []string{"a", "b", "c"}
	var wg sync.WaitGroup
	for i, xs := range groups {
		wg.Add(1)
		go func() {
			defer wg.Done()
			t, n := stats.Sum(xs)
			products[i] = t * n
			totals[i] = stats.Total(xs)
			labels[i] = stats.Label(i, words)
		}()
	}
	wg.Wait()
	fmt.Println(products, totals, labels)

	ch := make(chan int, len(groups))
	for _, xs := range groups {
		go func() { ch <- stats.Total(xs) }()
	}
	sum := 0
	for range groups {
		sum += <-ch
	}
	fmt.Println(sum)
}
