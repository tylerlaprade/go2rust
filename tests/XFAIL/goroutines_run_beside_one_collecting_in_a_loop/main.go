package main

import (
	"fmt"
	"runtime"
)

// A goroutine that asks for collections without end, on one processor:
// runtime.GC blocks its caller on the collection, and the others run.
func main() {
	runtime.GOMAXPROCS(1)
	started := make(chan bool)
	go func() {
		started <- true
		for {
			runtime.GC()
		}
	}()
	<-started
	c := make(chan int)
	for i := 1; i <= 10; i++ {
		go func() { c <- i }()
	}
	sum := 0
	for range 10 {
		sum += <-c
	}
	fmt.Println("sum", sum)
}
