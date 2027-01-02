// A finalizer runs, on a goroutine of its own, after the collector finds
// its object unreachable. Go promises no more than that, so the program
// waits until most of 100 finalizers have run, collecting as it waits.
package main

import (
	"fmt"
	"runtime"
	"time"
)

type resource struct {
	id  int
	buf [128]byte
}

var finalized = make(chan int, 100)

func open(n int) {
	for i := 0; i < n; i++ {
		r := &resource{id: i}
		runtime.SetFinalizer(r, func(r *resource) { finalized <- r.id })
	}
}

func main() {
	open(100)
	seen := map[int]bool{}
	deadline := time.Now().Add(10 * time.Second)
	for len(seen) < 50 && time.Now().Before(deadline) {
		runtime.GC()
		select {
		case id := <-finalized:
			seen[id] = true
		case <-time.After(20 * time.Millisecond):
		}
	}
	fmt.Println("most finalizers ran:", len(seen) >= 50)
	for id := range seen {
		if id < 0 || id >= 100 {
			fmt.Println("a finalizer got another object:", id)
		}
	}

	// A finalizer cleared before collection does not run.
	kept := &resource{id: 7}
	runtime.SetFinalizer(kept, func(r *resource) { fmt.Println("cleared finalizer ran") })
	runtime.SetFinalizer(kept, nil)
	kept = nil
	for i := 0; i < 3; i++ {
		runtime.GC()
		time.Sleep(10 * time.Millisecond)
	}
	fmt.Println("done")
}
