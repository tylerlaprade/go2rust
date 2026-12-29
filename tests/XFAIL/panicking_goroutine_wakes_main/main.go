// A goroutine's deferred call wakes main while its panic is unrecovered.
// Main returns first, but the program waits for the panic to be printed
// and ends with exit status 2.
package main

import (
	"fmt"
	"runtime"
	"sync"
)

type failure struct{ finished bool }

func (f *failure) Error() string {
	return fmt.Sprint("worker failed, deferred call finished: ", f.finished)
}

func main() {
	runtime.GOMAXPROCS(1)
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		worker := &failure{}
		defer func() {
			wg.Done()
			for range 200 {
				runtime.Gosched()
			}
			worker.finished = true
		}()
		panic(worker)
	}()
	wg.Wait()
	fmt.Println("main returns")
}
