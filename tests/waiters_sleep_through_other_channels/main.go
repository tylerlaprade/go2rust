// Goroutines waiting on one channel sleep through the traffic on
// another: a send or receive wakes only its own channel's waiters, as
// Go's runtime wakes only the goroutines queued on that channel. Waking
// every waiter on every operation made this program take minutes.
package main

import (
	"fmt"
	"sync"
)

func main() {
	quit := make(chan struct{})
	var idle sync.WaitGroup
	for i := 0; i < 500; i++ {
		idle.Add(1)
		go func() {
			defer idle.Done()
			<-quit
		}()
	}

	ping, pong := make(chan int), make(chan int)
	go func() {
		for v := range ping {
			pong <- v + 1
		}
		close(pong)
	}()
	sum := 0
	for i := 0; i < 10000; i++ {
		ping <- i
		sum += <-pong
	}
	close(ping)
	_, open := <-pong

	close(quit)
	idle.Wait()
	fmt.Println("round trips:", 10000, "sum:", sum, "pong open:", open)
}
