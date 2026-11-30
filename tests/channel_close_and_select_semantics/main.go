package main

import (
	"fmt"
	"sync"
	"time"
)

func sendRecovering(ch chan int, v int, done chan string) {
	defer func() {
		if r := recover(); r != nil {
			done <- fmt.Sprint("recovered: ", r)
		}
	}()
	ch <- v
	done <- "sent"
}

func main() {
	// A sender blocked on a full buffered channel panics when it closes,
	// and a receiver still drains the buffer, then sees it closed.
	buf := make(chan int, 1)
	buf <- 1
	done := make(chan string)
	go sendRecovering(buf, 2, done)
	time.Sleep(20 * time.Millisecond)
	close(buf)
	fmt.Println(<-done)
	v, ok := <-buf
	fmt.Println(v, ok, len(buf))
	v, ok = <-buf
	fmt.Println(v, ok)

	// A blocked unbuffered sender panics on close too.
	unbuf := make(chan int)
	go sendRecovering(unbuf, 3, done)
	time.Sleep(20 * time.Millisecond)
	close(unbuf)
	fmt.Println(<-done)
	_, ok = <-unbuf
	fmt.Println(ok)

	// A select's probe does not wait on a receive blocked on the channel.
	jobs := make(chan int)
	got := make(chan int)
	go func() { got <- <-jobs }()
	time.Sleep(20 * time.Millisecond)
	select {
	case j := <-jobs:
		fmt.Println("unexpected", j)
	default:
		fmt.Println("default while a receiver waits")
	}
	// A select's send hands its value to the waiting receiver.
	sentInSelect := false
	for i := 0; i < 10000 && !sentInSelect; i++ {
		select {
		case jobs <- 42:
			sentInSelect = true
		default:
			time.Sleep(time.Millisecond)
		}
	}
	fmt.Println(sentInSelect, <-got)

	// Unbuffered ping-pong and range over a closed channel.
	ping, pong := make(chan int), make(chan int)
	go func() {
		for v := range ping {
			pong <- v * 2
		}
		close(pong)
	}()
	total := 0
	for i := 1; i <= 3; i++ {
		ping <- i
		total += <-pong
	}
	close(ping)
	_, ok = <-pong
	fmt.Println(total, ok)

	// Buffered len and cap, and many senders.
	results := make(chan int, 10)
	var wg sync.WaitGroup
	for i := 0; i < 5; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			results <- i
		}(i)
	}
	wg.Wait()
	fmt.Println(len(results), cap(results))
	sum := 0
	for len(results) > 0 {
		sum += <-results
	}
	fmt.Println(sum)

	// Closing twice, and closing nil, panic.
	func() {
		defer func() { fmt.Println("recovered:", recover()) }()
		c := make(chan int)
		close(c)
		close(c)
	}()
	func() {
		defer func() { fmt.Println("recovered:", recover()) }()
		var c chan int
		close(c)
	}()
	// A select send that completed hands its value over even when the
	// channel is closed right after, and so does a send to a waiting
	// receiver.
	lost := 0
	for round := 0; round < 100; round++ {
		ch := make(chan int)
		got := make(chan int)
		go func() {
			v, ok := <-ch
			if !ok {
				v = -1
			}
			got <- v
		}()
		if round%2 == 0 {
			for sent := false; !sent; {
				select {
				case ch <- 42:
					sent = true
				default:
				}
			}
		} else {
			ch <- 42
		}
		close(ch)
		if <-got != 42 {
			lost++
		}
	}
	fmt.Println("lost", lost)

	// A send to a waiting receiver is that receiver's: the sender's own
	// receive right after waits for the reply.
	stolen := 0
	for round := 0; round < 100; round++ {
		ch := make(chan int)
		go func() {
			req := <-ch
			ch <- req * 10
		}()
		if round%2 == 0 {
			for sent := false; !sent; {
				select {
				case ch <- round:
					sent = true
				default:
				}
			}
		} else {
			ch <- round
		}
		if <-ch != round*10 {
			stolen++
		}
	}
	fmt.Println("stolen", stolen)

	var nilCh chan int
	select {
	case <-nilCh:
		fmt.Println("unexpected")
	default:
		fmt.Println("nil not ready", len(nilCh), nilCh == nil)
	}
}
