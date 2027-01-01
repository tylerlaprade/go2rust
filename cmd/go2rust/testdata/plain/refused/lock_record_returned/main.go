package main

import (
	"fmt"
	"sync"
)

type count struct {
	mu sync.Mutex
	n  int
}

func (c *count) add(n int) *count {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.n += n
	return c
}

func (c *count) value() int {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.n
}

func main() {
	c := &count{}
	fmt.Println(c.add(2).add(3).value())
}
