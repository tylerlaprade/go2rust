// Goroutines given the address of a three-clause for loop's variable,
// &i: each reads the variable of its own iteration, as Go 1.22 gives.
package main

import (
	"fmt"
	"sort"
	"sync"
)

func square(p *int) int { return *p * *p }

func main() {
	var wg sync.WaitGroup
	var mu sync.Mutex
	var got []int
	for i := 1; i <= 5; i++ {
		wg.Add(1)
		p := &i
		go func() {
			defer wg.Done()
			mu.Lock()
			got = append(got, square(p))
			mu.Unlock()
		}()
	}
	wg.Wait()
	sort.Ints(got)
	fmt.Println(got)

	results := make(chan int, 3)
	for n := 10; n < 40; n += 10 {
		go func(p *int) { results <- *p + 1 }(&n)
	}
	sum := 0
	for range 3 {
		sum += <-results
	}
	fmt.Println(sum)
}
