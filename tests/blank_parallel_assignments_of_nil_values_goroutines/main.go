// Goroutines that discard results with blank parallel assignments,
// _, _ = v, err, while the error is nil: nothing is read from it.
package main

import (
	"fmt"
	"strconv"
	"sync"
)

func main() {
	inputs := []string{"1", "x", "3"}
	var mu sync.Mutex
	var wg sync.WaitGroup
	sum := 0
	for _, in := range inputs {
		wg.Add(1)
		go func() {
			defer wg.Done()
			v, err := strconv.Atoi(in)
			_, _ = v, err
			if err != nil {
				return
			}
			mu.Lock()
			sum += v
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(sum)
}
