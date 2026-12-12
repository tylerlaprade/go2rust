// Fifty thousand goroutines wait on one channel at once, then all run
// when it closes, as Go runs them in a fraction of a second. A
// goroutine was an OS thread, and a program stopped near 30,000 of
// them; then the scheduler that replaced threads started a worker for
// every pause a collection made, and the program took minutes.
package main

import (
	"fmt"
	"sync"
)

func main() {
	var wg sync.WaitGroup
	var mu sync.Mutex
	start := make(chan struct{})
	ran := 0
	for i := 0; i < 50000; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			<-start
			mu.Lock()
			ran++
			mu.Unlock()
		}()
	}
	close(start)
	wg.Wait()
	fmt.Println("goroutines that ran:", ran)
}
