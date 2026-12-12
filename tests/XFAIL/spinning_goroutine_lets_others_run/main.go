// A goroutine that never waits does not keep the others from running,
// even on one worker: gc preempts it after its time slice, and the
// translation's monitor starts another worker for the goroutines ready
// behind it.
package main

import (
	"fmt"
	"runtime"
	"sync/atomic"
)

func main() {
	runtime.GOMAXPROCS(1)
	var flag int32
	done := make(chan bool)
	go func() {
		atomic.StoreInt32(&flag, 1)
		done <- true
	}()
	for atomic.LoadInt32(&flag) == 0 {
	}
	<-done
	fmt.Println("the other goroutine ran")
}
