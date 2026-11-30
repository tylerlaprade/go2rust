// go f(batch) copies the slice's header when the go statement runs, as Go
// does: setting batch = nil after it leaves the goroutine's batch as it was,
// and the two still share the elements (#474). Each goroutine waits for the
// caller to clear its variable before it reads the slice, so a goroutine
// that read the variable would see nil.
package main

import (
	"fmt"
	"sync"
)

var mu sync.Mutex
var total int

func flush(wg *sync.WaitGroup, start chan bool, batch []int, n int) {
	defer wg.Done()
	<-start
	if len(batch) != n {
		panic("the batch changed")
	}
	sum := 0
	for _, v := range batch {
		sum += v
	}
	mu.Lock()
	total += sum
	mu.Unlock()
}

func keep(xs []int) []int { return xs }

func sink(start, done chan bool, xs []int, f func([]int)) {
	<-start
	f(xs)
	done <- true
}

func mark(start, done chan bool, xs []int) {
	<-start
	xs[0] = 100
	done <- true
}

func main() {
	var wg sync.WaitGroup
	var batch []int
	var starts []chan bool
	for i := 1; i <= 10; i++ {
		batch = append(batch, i)
		if len(batch) == 3 {
			wg.Add(1)
			start := make(chan bool, 1)
			starts = append(starts, start)
			go flush(&wg, start, batch, len(batch))
			batch = nil
		}
	}
	wg.Add(1)
	last := make(chan bool, 1)
	starts = append(starts, last)
	go flush(&wg, last, batch, len(batch))
	batch = nil
	for _, start := range starts {
		start <- true
	}
	wg.Wait()
	fmt.Println(total)

	// The goroutine writes an element the caller sees, through the shared
	// array, after the caller dropped its header.
	shared := []int{1, 2, 3}
	start := make(chan bool)
	done := make(chan bool)
	go mark(start, done, shared)
	view := shared
	shared = nil
	start <- true
	<-done
	fmt.Println(view, shared == nil)

	// A goroutine literal's slice argument is copied too, and a callback
	// whose parameter has the slice's name doesn't use the slice.
	lit := []int{4, 5}
	go func(w []int) {
		<-start
		fmt.Println("literal", w)
		done <- true
	}(lit)
	lit = nil
	start <- true
	<-done
	xs := []int{6}
	go sink(start, done, xs, func(xs []int) { fmt.Println("callback", xs) })
	xs = nil
	start <- true
	<-done
	fmt.Println(lit == nil, xs == nil)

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
