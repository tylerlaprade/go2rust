// Many goroutines take an RWMutex for reading and for writing at once,
// readers arriving while writers wait and while waiting readers are
// being let in. Every one of them gets the lock, and the writes all
// happen.
package main

import (
	"fmt"
	"sync"
)

func main() {
	var mu sync.RWMutex
	var wg sync.WaitGroup
	counter := 0
	reads := 0
	var readsMu sync.Mutex
	for w := 0; w < 4; w++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := 0; i < 200; i++ {
				mu.Lock()
				counter++
				mu.Unlock()
			}
		}()
	}
	for r := 0; r < 8; r++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := 0; i < 300; i++ {
				mu.RLock()
				_ = counter
				mu.RUnlock()
				readsMu.Lock()
				reads++
				readsMu.Unlock()
			}
		}()
	}
	wg.Wait()
	fmt.Println(counter, reads)
}
