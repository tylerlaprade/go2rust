// arr[i] = Row{...} and append of Rows to a defined slice, from goroutines.
package main

import (
	"fmt"
	"sync"
)

type Row []int

func main() {
	var arr [3]Row
	var mu sync.Mutex
	var g []Row
	var wg sync.WaitGroup
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			arr[i] = Row{i, i * i}
			mu.Lock()
			g = append(g, Row{i})
			mu.Unlock()
		}(i)
	}
	wg.Wait()
	sum := 0
	for _, r := range g {
		sum += r[0]
	}
	fmt.Println(arr, len(g), sum)
}
