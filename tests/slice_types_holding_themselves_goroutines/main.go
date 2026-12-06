// type T []T built and walked from goroutines.
package main

import (
	"fmt"
	"sync"
)

type T []T

func size(t T) int {
	n := 1
	for _, c := range t {
		n += size(c)
	}
	return n
}

func main() {
	trees := []T{{}, {T{}, T{T{}}}, nil}
	sizes := make([]int, len(trees))
	var wg sync.WaitGroup
	for i, t := range trees {
		wg.Add(1)
		go func(i int, t T) {
			defer wg.Done()
			sizes[i] = size(t)
		}(i, t)
	}
	wg.Wait()
	fmt.Println(sizes, trees)
}
