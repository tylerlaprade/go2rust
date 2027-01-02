// Cyclic data that nothing points to is freed, as Go's collector frees
// it: a doubly linked list built and dropped 200 times, about 200 MB in
// all, leaves a small heap. Counted pointers never freed a cycle.
package main

import (
	"fmt"
	"runtime"
)

type node struct {
	prev, next *node
	payload    [64]int
}

func churn() {
	for round := 0; round < 200; round++ {
		var head *node
		for i := 0; i < 2000; i++ {
			n := &node{next: head}
			n.payload[0] = i
			if head != nil {
				head.prev = n
			}
			head = n
		}
	}
}

func main() {
	churn()
	runtime.GC()
	var ms runtime.MemStats
	runtime.ReadMemStats(&ms)
	fmt.Println("heap under 64 MB:", ms.HeapAlloc < 64<<20)
	fmt.Println("collected:", ms.NumGC > 0)
	fmt.Println("allocated over 100 MB in all:", ms.TotalAlloc > 100<<20)
}
