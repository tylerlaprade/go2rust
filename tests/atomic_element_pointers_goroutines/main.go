package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

// add runs on its own copy of the slice, which shares the caller's backing
// array.
func add(c []int64, wg *sync.WaitGroup) {
	defer wg.Done()
	for k := 0; k < 100; k++ {
		atomic.AddInt64(&c[0], 1)
	}
}

// Atomic operations on slice and array elements from many goroutines: each
// one reads and writes the element as one step, so no update is lost.
func main() {
	counts := []int64{0, 0}
	var totals [2]int64
	var wg sync.WaitGroup
	for i := 0; i < 20; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			c := &counts[1]
			for k := 0; k < 100; k++ {
				atomic.AddInt64(c, 1)
				atomic.AddInt64(&counts[0], 2)
				atomic.AddInt64(&totals[0], 3)
				atomic.AddInt64(&totals[1], 4)
			}
			for {
				old := atomic.LoadInt64(c)
				if atomic.CompareAndSwapInt64(c, old, old+10) {
					break
				}
			}
		}()
	}
	wg.Wait()
	fmt.Println(atomic.LoadInt64(&counts[0]), atomic.LoadInt64(&counts[1]))

	shared := make([]int64, 1)
	for i := 0; i < 20; i++ {
		wg.Add(1)
		go add(shared, &wg)
	}
	wg.Wait()
	fmt.Println(shared[0])
	fmt.Println(atomic.LoadInt64(&totals[0]), atomic.LoadInt64(&totals[1]))
	fmt.Println(counts, totals)
}
