// g[i] == nil for a defined slice element, from goroutines.
package main

import (
	"fmt"
	"sync"
)

type Row []int

func main() {
	g := []Row{{1}, nil, {}}
	out := make([]bool, len(g))
	var wg sync.WaitGroup
	for i := range g {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			out[i] = g[i] == nil
		}(i)
	}
	wg.Wait()
	fmt.Println(out)
}
