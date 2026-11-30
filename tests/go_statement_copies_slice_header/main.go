// go f(batch) copies the slice's header when the go statement runs, as Go
// does: setting batch = nil after it leaves the goroutine's batch as it was,
// and the two still share the elements (#474).
package main

import (
	"fmt"
	"sync"
)

var mu sync.Mutex
var total int

func flush(wg *sync.WaitGroup, batch []int) {
	defer wg.Done()
	sum := 0
	for _, v := range batch {
		sum += v
	}
	mu.Lock()
	total += sum
	mu.Unlock()
}

func keep(xs []int) []int { return xs }

func mark(done chan bool, xs []int) {
	xs[0] = 100
	done <- true
}

func main() {
	var wg sync.WaitGroup
	var batch []int
	for i := 1; i <= 10; i++ {
		batch = append(batch, i)
		if len(batch) == 3 {
			wg.Add(1)
			go flush(&wg, batch)
			batch = nil
		}
	}
	wg.Add(1)
	go flush(&wg, batch)
	batch = nil
	wg.Wait()
	fmt.Println(total)

	// The goroutine writes an element the caller sees, through the shared
	// array, after the caller dropped its header.
	shared := []int{1, 2, 3}
	done := make(chan bool)
	go mark(done, shared)
	view := shared
	shared = nil
	<-done
	fmt.Println(view, shared == nil)

	a := []int{1, 2}
	b := keep(a)
	a = nil
	fmt.Println(b, a == nil)
	words := []string{"x"}
	saved := words
	words = append(words[:0], "y")
	words = nil
	fmt.Println(saved, words)
}
