package main

import (
	"fmt"
	"os"
	"runtime"
	"strconv"
	"sync"
	"time"
)

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	each, _ := strconv.Atoi(os.Args[2])
	for turn := range 3 {
		var waiting, done sync.WaitGroup
		release := make(chan struct{})
		for range n {
			waiting.Add(1)
			done.Go(func() {
				waiting.Done()
				<-release
				for range each {
					runtime.Gosched()
				}
			})
		}
		waiting.Wait()
		start := time.Now()
		close(release)
		done.Wait()
		took := time.Since(start)
		fmt.Println(n, "goroutines on", runtime.GOMAXPROCS(0), "threads, turn", turn, "ns a switch:", took.Nanoseconds()/int64(n*(each+1)))
	}
}
