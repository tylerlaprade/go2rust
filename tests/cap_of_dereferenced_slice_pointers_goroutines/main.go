// In a program with goroutines: cap(*p) for p a pointer to a slice, as
// log's putBuffer asks of its *[]byte before it puts the buffer back in
// its pool.
package main

import (
	"fmt"
	"sync"
)

func shrink(p *[]byte) {
	if cap(*p) > 4 {
		*p = nil
	}
}

func main() {
	var wg sync.WaitGroup
	wg.Add(1)
	go func() { defer wg.Done() }()
	wg.Wait()
	p := new([]byte)
	*p = append(make([]byte, 0, 16), 1, 2)
	fmt.Println(cap(*p) >= 2, len(*p))
	shrink(p)
	fmt.Println(*p == nil)
	q := &[]int{1, 2, 3, 4, 5, 6}
	shrink2(q)
	fmt.Println(*q == nil, len(*q))
}

func shrink2(p *[]int) {
	if cap(*p) > 4 {
		*p = nil
	}
}
