// A goroutine that waits for what a finalizer sends is not deadlocked
// once the collector has found the finalizer's object: the finalizer
// goroutine has work to do (Go's test/fixedbugs/issue45045.go waits so).
package main

import (
	"fmt"
	"runtime"
)

type resource struct {
	id  int
	buf [128]byte
}

var finalized = make(chan int, 100)

func open(n int) {
	for i := 0; i < n; i++ {
		r := &resource{id: i}
		runtime.SetFinalizer(r, func(r *resource) {
			// Long enough that main is waiting by the time it sends.
			for i := 0; i < 1000; i++ {
				runtime.Gosched()
			}
			finalized <- r.id
		})
	}
}

func main() {
	open(100)
	runtime.GC()
	id := <-finalized
	fmt.Println("a finalizer ran:", id >= 0 && id < 100)
}
