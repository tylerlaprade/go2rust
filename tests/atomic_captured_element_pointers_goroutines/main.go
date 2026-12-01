package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

// Pointers to slice and array elements made before the goroutines that
// capture them, used by sync/atomic (#516).
func main() {
	counts := []int64{0, 0}
	c := &counts[0]
	var arr [2]int64
	a := &arr[1]
	var wg sync.WaitGroup
	for i := 0; i < 50; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			atomic.AddInt64(c, 1)
			atomic.AddInt64(a, 2)
		}()
	}
	wg.Wait()
	fmt.Println(atomic.LoadInt64(c), atomic.LoadInt64(a), counts, arr)
	old := atomic.SwapInt64(c, 7)
	fmt.Println(old, atomic.CompareAndSwapInt64(a, 100, 1), counts, arr)
}
