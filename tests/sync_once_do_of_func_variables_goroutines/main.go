// once.Do(g) with g a func variable, called from goroutines, runs g once.
package main

import (
	"fmt"
	"sync"
)

func main() {
	var once sync.Once
	var mu sync.Mutex
	count := 0
	initialize := func() {
		mu.Lock()
		count++
		mu.Unlock()
	}
	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			once.Do(initialize)
		}()
	}
	wg.Wait()
	fmt.Println("count:", count)
}
