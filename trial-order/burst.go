package main

import (
	"fmt"
	"sync"
	"time"
)

func main() {
	const rounds = 300
	var spent time.Duration
	for range rounds {
		start := time.Now()
		var started, ended sync.WaitGroup
		hold := make(chan bool)
		started.Add(200)
		for range 200 {
			ended.Go(func() { started.Done(); <-hold })
		}
		started.Wait()
		close(hold)
		ended.Wait()
		spent += time.Since(start)
		time.Sleep(5 * time.Millisecond)
	}
	fmt.Printf("BENCH burst-of-200 %.1f\n", float64(spent.Microseconds())/rounds)
}
