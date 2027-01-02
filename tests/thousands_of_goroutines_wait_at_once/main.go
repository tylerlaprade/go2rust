package main

import (
	"fmt"
	"sync"
)

func main() {
	const n = 30000
	var ready, done sync.WaitGroup
	start := make(chan struct{})
	sums := make(chan int, 1)
	sums <- 0
	ready.Add(n)
	for i := range n {
		done.Go(func() {
			mine := []int{i}
			ready.Done()
			<-start
			sums <- <-sums + mine[0]
		})
	}
	ready.Wait()
	fmt.Println(n, "goroutines wait")
	close(start)
	done.Wait()
	fmt.Println("their numbers add up to", <-sums)
}
