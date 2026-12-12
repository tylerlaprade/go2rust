// Forty thousand timers armed at once, each firing a function, as a
// server arms one per request. Each armed timer had a thread of its
// own, which sleeps until the timer's time, and a program stopped near
// 30,000 of them.
package main

import (
	"fmt"
	"sync"
	"time"
)

func main() {
	var wg sync.WaitGroup
	var mu sync.Mutex
	fired := 0
	for i := 0; i < 40000; i++ {
		wg.Add(1)
		time.AfterFunc(time.Duration(2000+i%50)*time.Millisecond, func() {
			mu.Lock()
			fired++
			mu.Unlock()
			wg.Done()
		})
	}
	stopped := 0
	for i := 0; i < 1000; i++ {
		if time.NewTimer(time.Hour).Stop() {
			stopped++
		}
	}
	wg.Wait()
	fmt.Println("fired:", fired, "stopped:", stopped)
}
