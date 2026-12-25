package main

import (
	"fmt"
	"runtime"
	"sync/atomic"
	"time"
)

type item struct{ next *item }

func allocations(goroutines int, collect bool) int64 {
	var stop atomic.Bool
	var made atomic.Int64
	done := make(chan bool)
	for range goroutines {
		go func() {
			var last *item
			for !stop.Load() {
				last = &item{}
				made.Add(1)
			}
			runtime.KeepAlive(last)
			done <- true
		}()
	}
	if collect {
		go func() {
			for !stop.Load() {
				runtime.GC()
			}
			done <- true
		}()
		goroutines++
	}
	time.Sleep(300 * time.Millisecond)
	stop.Store(true)
	for range goroutines {
		<-done
	}
	return made.Load()
}

func main() {
	undisturbed := allocations(1, false)
	fmt.Println("one goroutine keeps a tenth of its speed:", allocations(1, true) > undisturbed/10)
	fmt.Println("twelve goroutines run:", allocations(12, true) > 0)
}
