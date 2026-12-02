package main

import (
	"fmt"
	"sync"
	"time"
)

// A method promoted from an embedded struct runs with the embedded struct
// free. While it waits for a mutex, the goroutine that holds the mutex can
// still call the struct's other promoted methods (#479).

type counter struct {
	mu sync.Mutex
	n  int
}

func (c *counter) Value() int {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.n
}

func (c *counter) addLocked(d int) { c.n += d }

type service struct {
	*counter
	name string
}

type plainService struct {
	counter
	name string
}

func main() {
	s := service{counter: &counter{}, name: "pointer"}
	s.mu.Lock()
	got := make(chan int)
	go func() { got <- s.Value() }()
	time.Sleep(20 * time.Millisecond)
	s.addLocked(5)
	s.mu.Unlock()
	fmt.Println(s.name, <-got)

	p := &plainService{name: "value"}
	p.mu.Lock()
	go func() { got <- p.Value() }()
	time.Sleep(20 * time.Millisecond)
	p.addLocked(7)
	p.mu.Unlock()
	fmt.Println(p.name, <-got)
}
