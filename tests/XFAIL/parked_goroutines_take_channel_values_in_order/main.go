package main

import (
	"fmt"
	"sync"
	"time"
)

// Goroutines parked on a channel take its values in the order they
// parked, receivers and senders alike, as Go's channels queue them.
func main() {
	ch := make(chan int)
	var mu sync.Mutex
	var got []string
	var wg sync.WaitGroup
	for id := 0; id < 4; id++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			v := <-ch
			mu.Lock()
			got = append(got, fmt.Sprintf("receiver %d got %d", id, v))
			mu.Unlock()
		}()
		time.Sleep(20 * time.Millisecond)
	}
	for v := 10; v < 14; v++ {
		ch <- v
		time.Sleep(20 * time.Millisecond)
	}
	wg.Wait()
	for _, s := range got {
		fmt.Println(s)
	}

	out := make(chan string)
	for id := 0; id < 3; id++ {
		go func() { out <- fmt.Sprint("sender ", id) }()
		time.Sleep(20 * time.Millisecond)
	}
	for i := 0; i < 3; i++ {
		fmt.Println(<-out)
	}

	buf := make(chan int, 2)
	buf <- 1
	buf <- 2
	done := make(chan bool)
	for id := 3; id < 5; id++ {
		go func() { buf <- id; done <- true }()
		time.Sleep(20 * time.Millisecond)
	}
	for i := 0; i < 4; i++ {
		fmt.Print(<-buf, " ")
	}
	<-done
	<-done
	fmt.Println()
}
