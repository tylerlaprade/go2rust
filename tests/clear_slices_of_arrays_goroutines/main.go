// In a program with goroutines: clear of a slice of an array, a[lo:hi], a field's f[:] through a pointer
// and f[lo:], zeroes the array's own elements, as compress/flate clears its
// hash tables with clear(d.hashHead[:]).
package main

import (
	"fmt"
	"sync"
)

type table struct {
	head [8]uint32
	prev [4]int32
}

func main() {
	a := [5]int{1, 2, 3, 4, 5}
	clear(a[1:3])
	fmt.Println(a)
	t := &table{}
	for i := range t.head {
		t.head[i] = uint32(i + 1)
	}
	t.prev = [4]int32{9, 9, 9, 9}
	clear(t.head[:])
	clear(t.prev[2:])
	fmt.Println(t.head, t.prev)
	s := []int{1, 2, 3}
	clear(s[:2])
	fmt.Println(s)

	tables := make([]*table, 3)
	var wg sync.WaitGroup
	for i := range tables {
		wg.Add(1)
		go func() {
			defer wg.Done()
			tables[i] = &table{head: [8]uint32{1, 1, 1, 1, 1, 1, 1, 1}}
			clear(tables[i].head[i:])
		}()
	}
	wg.Wait()
	for _, t := range tables {
		fmt.Println(t.head)
	}
}
