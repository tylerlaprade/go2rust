// Goroutines calling a pointer method that replaces its struct with a
// call's result under a mutex: each replacement sees the one before.
package main

import (
	"fmt"
	"sync"
)

type Stats struct {
	Count int
	Sum   int
	Max   int
}

func (s Stats) Add(v int) Stats {
	s.Count++
	s.Sum += v
	if v > s.Max {
		s.Max = v
	}
	return s
}

type Collector struct {
	mu    sync.Mutex
	stats Stats
}

func (c *Collector) Record(v int) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.stats = c.stats.Add(v)
}

func (s *Stats) Merge(o Stats) {
	*s = s.Add(o.Sum)
	s.Count += o.Count - 1
}

func main() {
	c := &Collector{}
	var wg sync.WaitGroup
	for i := 1; i <= 10; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			c.Record(i * i)
		}()
	}
	wg.Wait()
	fmt.Println(c.stats)
	total := Stats{}
	parts := make(chan Stats, 3)
	for p := 0; p < 3; p++ {
		go func() {
			s := Stats{}
			for v := p * 10; v < p*10+5; v++ {
				s = s.Add(v)
			}
			parts <- s
		}()
	}
	for range 3 {
		total.Merge(<-parts)
	}
	fmt.Println(total.Count, total.Sum)
}
