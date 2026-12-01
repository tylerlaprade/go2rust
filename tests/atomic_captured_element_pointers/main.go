package main

import (
	"fmt"
	"sync/atomic"
)

// Pointers to slice and array elements used by sync/atomic in a program
// without goroutines (#516).
func main() {
	counts := []int64{0, 0}
	c := &counts[0]
	var arr [2]int64
	a := &arr[1]
	add := func() {
		atomic.AddInt64(c, 1)
		atomic.AddInt64(a, 2)
	}
	for i := 0; i < 50; i++ {
		add()
	}
	fmt.Println(atomic.LoadInt64(c), atomic.LoadInt64(a), counts, arr)
	old := atomic.SwapInt64(c, 7)
	fmt.Println(old, atomic.CompareAndSwapInt64(a, 100, 1), counts, arr)
}
