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
	for turn := range 3 {
		start := time.Now()
		var waiting, done sync.WaitGroup
		release := make(chan struct{})
		for range n {
			waiting.Add(1)
			done.Go(func() {
				waiting.Done()
				<-release
			})
		}
		waiting.Wait()
		runtime.GC()
		held := memory()
		close(release)
		done.Wait()
		fmt.Println(n, "at once, turn", turn, time.Since(start).Round(time.Millisecond), held)
	}
}
