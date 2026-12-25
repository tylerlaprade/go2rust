// A panicking goroutine's deferred call wakes main and then waits for
// something that never comes. Main waits only a while for the panic, and
// the program ends normally. A recovered panic does not hold main at all.
package main

import (
	"fmt"
	"sync"
)

func main() {
	var wg sync.WaitGroup
	wg.Add(2)
	go func() {
		defer func() {
			fmt.Println("recovered", recover())
			wg.Done()
			select {}
		}()
		panic("handled")
	}()
	go func() {
		defer func() {
			wg.Done()
			select {}
		}()
		panic("never printed")
	}()
	wg.Wait()
	fmt.Println("main returns")
}
