package main

import (
	"fmt"
	"runtime"
	"sync/atomic"
	"time"
)

func main() {
	runtime.GOMAXPROCS(1)
	for range 20 {
		var ready atomic.Int32
		done := make(chan bool)
		when := time.Now().Add(20 * time.Millisecond)
		for range 2 {
			go func() {
				time.Sleep(time.Until(when))
				ready.Add(1)
				for ready.Load() < 2 {
				}
				done <- true
			}()
		}
		<-done
		<-done
	}
	fmt.Println("20 rounds")
}
