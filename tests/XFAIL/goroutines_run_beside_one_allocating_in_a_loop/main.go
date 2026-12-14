package main

import (
	"fmt"
	"runtime"
)

var sink []*int

// A goroutine that allocates without end, so that the collector runs
// again and again, on one processor: gc preempts it, and the others run.
func main() {
	runtime.GOMAXPROCS(1)
	started := make(chan bool)
	go func() {
		started <- true
		for {
			sink = make([]*int, 1<<14)
		}
	}()
	<-started
	c := make(chan int)
	for i := 1; i <= 10; i++ {
		go func() { c <- i * i }()
	}
	sum := 0
	for range 10 {
		sum += <-c
	}
	fmt.Println("sum", sum)
}
