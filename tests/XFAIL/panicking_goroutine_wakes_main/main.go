// A goroutine's deferred call wakes main while its panic is unrecovered.
// Main returns first, but the program waits for the panic to be printed
// and ends with exit status 2.
package main

import (
	"fmt"
	"runtime"
	"sync"
)

func main() {
	runtime.GOMAXPROCS(1)
	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer func() {
			wg.Done()
			for range 200 {
				runtime.Gosched()
			}
			fmt.Println("deferred call finished")
		}()
		panic("worker failed")
	}()
	wg.Wait()
	fmt.Println("main returns")
}
