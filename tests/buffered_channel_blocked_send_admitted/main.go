package main

import (
	"fmt"
	"time"
)

// A receive from a full buffered channel takes the value of a send blocked
// on it into the buffer, and that send completes then: a close right after
// the receive doesn't make the send panic, and the value is still received.
func main() {
	ch := make(chan int, 2)
	ch <- 1
	ch <- 2
	sent := make(chan bool, 1)
	go func() {
		ch <- 3 // blocks: the buffer is full
		sent <- true
	}()
	time.Sleep(50 * time.Millisecond)
	first := <-ch
	fmt.Println(first, len(ch), cap(ch))
	close(ch)
	fmt.Println(<-sent)
	for v := range ch {
		fmt.Println(v)
	}
	v, ok := <-ch
	fmt.Println(v, ok)

	// Several blocked sends are admitted oldest first.
	queue := make(chan string, 1)
	queue <- "a"
	for _, s := range []string{"b", "c", "d"} {
		go func(s string) { queue <- s }(s)
		time.Sleep(20 * time.Millisecond)
	}
	for i := 0; i < 4; i++ {
		fmt.Print(<-queue, " ")
	}
	fmt.Println(len(queue))
}
