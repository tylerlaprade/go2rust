package main

import (
	"fmt"
	"os"
	"runtime"
	"sync"
	"time"
)

func main() {
	var waiting, done sync.WaitGroup
	release := make(chan struct{})
	for range 20000 {
		waiting.Add(1)
		done.Go(func() {
			waiting.Done()
			<-release
			runtime.Gosched()
		})
	}
	waiting.Wait()
	os.WriteFile(os.Args[1], nil, 0o644)
	for {
		if _, err := os.Stat(os.Args[2]); err == nil {
			break
		}
		time.Sleep(50 * time.Millisecond)
	}
	close(release)
	done.Wait()
	fmt.Println("all finished")
}
