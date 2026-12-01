package main

import (
	"fmt"
	"sync"
)

// A local *sync.Mutex declared nil and then given a mutex locks and
// unlocks it, beside sync's other types (#398).
type K struct {
	Name string
	Mu   *sync.Mutex
}

type counter struct {
	mu sync.Mutex
	rw sync.RWMutex
	n  int
}

func main() {
	var p *sync.Mutex
	fmt.Println(p == nil)
	p = &sync.Mutex{}
	p.Lock()
	p.Unlock()
	fmt.Println(p == nil)
	p = nil
	k := K{"a", nil}
	fmt.Println(k.Mu == nil, k == K{"a", nil})

	var c counter
	var wg sync.WaitGroup
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			c.mu.Lock()
			c.n++
			c.mu.Unlock()
		}()
	}
	wg.Wait()
	c.rw.RLock()
	fmt.Println(c.n)
	c.rw.RUnlock()

	var once sync.Once
	for i := 0; i < 3; i++ {
		once.Do(func() { fmt.Println("once") })
	}
}
