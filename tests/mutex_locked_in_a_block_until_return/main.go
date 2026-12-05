package main

import (
	"fmt"
	"sync"
	"time"
)

// mu.Lock() and defer mu.Unlock() in an if, a switch case or a select
// case keep the mutex locked until the function returns, as the deferred
// Unlock runs then. The lock was released at the end of the block, so two
// goroutines ran the rest of the function at once.

type Counter struct {
	mu   sync.Mutex
	safe bool
	mode string
	log  []string
}

func (c *Counter) Add(who string) {
	if c.safe {
		c.mu.Lock()
		defer c.mu.Unlock()
	}
	c.log = append(c.log, who+" start")
	time.Sleep(3 * time.Millisecond)
	c.log = append(c.log, who+" end")
}

func (c *Counter) AddMode(who string) {
	switch c.mode {
	case "locked":
		c.mu.Lock()
		defer c.mu.Unlock()
	default:
	}
	c.log = append(c.log, who+" start")
	time.Sleep(3 * time.Millisecond)
	c.log = append(c.log, who+" end")
}

func (c *Counter) AddUnlessDone(who string, done chan struct{}) {
	select {
	case <-done:
		return
	default:
		c.mu.Lock()
		defer c.mu.Unlock()
	}
	c.log = append(c.log, who+" start")
	time.Sleep(3 * time.Millisecond)
	c.log = append(c.log, who+" end")
}

func paired(log []string) bool {
	for i := 0; i+1 < len(log); i += 2 {
		if log[i][0] != log[i+1][0] {
			return false
		}
	}
	return true
}

func run(add func(string)) {
	var wg sync.WaitGroup
	for _, w := range []string{"a", "b", "c"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			add(w)
		}()
	}
	wg.Wait()
}

func main() {
	c := &Counter{safe: true}
	run(c.Add)
	fmt.Println(len(c.log), paired(c.log))

	d := &Counter{mode: "locked"}
	run(d.AddMode)
	fmt.Println(len(d.log), paired(d.log))

	e := &Counter{}
	done := make(chan struct{})
	run(func(w string) { e.AddUnlessDone(w, done) })
	close(done)
	e.AddUnlessDone("z", done)
	fmt.Println(len(e.log), paired(e.log))
}
