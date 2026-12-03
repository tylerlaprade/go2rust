package main

import (
	"fmt"
	"sync"
)

func producer(n int) chan int {
	ch := make(chan int)
	go func() {
		for i := 0; i < n; i++ {
			ch <- i
		}
		close(ch)
	}()
	return ch
}

// go func(c chan T) { ... }(ch) passes the channel itself to the goroutine.
func main() {
	results := make(chan int, 3)
	var wg sync.WaitGroup
	for i := 1; i <= 3; i++ {
		wg.Add(1)
		go func(id int, out chan int) {
			defer wg.Done()
			out <- id * 10
		}(i, results)
	}
	wg.Wait()
	close(results)
	sum := 0
	for v := range results {
		sum += v
	}
	fmt.Println(sum)

	done := make(chan struct{})
	go func(d chan struct{}) { close(d) }(done)
	<-done

	total := 0
	for v := range producer(4) {
		total += v
	}
	fmt.Println(total)

	send := func(c chan int, v int) { c <- v }
	buf := make(chan int, 1)
	send(buf, 7)
	fmt.Println(<-buf)
}
