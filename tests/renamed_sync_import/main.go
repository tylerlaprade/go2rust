package main

import (
	"fmt"
	s "sync"
)

// A sync imported under another name is sync: its Mutex, RWMutex,
// WaitGroup and Once work as sync's do (#398).
type K struct {
	Name string
	Mu   *s.Mutex
}

type counter struct {
	mu s.Mutex
	rw s.RWMutex
	n  int
}

func main() {
	var p *s.Mutex
	fmt.Println(p == nil)
	p = &s.Mutex{}
	p.Lock()
	p.Unlock()
	fmt.Println(p == nil)
	p = nil
	k := K{"a", nil}
	fmt.Println(k.Mu == nil, k == K{"a", nil})

	var c counter
	var wg s.WaitGroup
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

	var once s.Once
	for i := 0; i < 3; i++ {
		once.Do(func() { fmt.Println("once") })
	}
}
