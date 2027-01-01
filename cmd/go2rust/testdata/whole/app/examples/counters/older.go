//go:build !go1.28

package main

import (
	"os"
	"sync"
)

type counter[T ~float64 | ~int64 | ~uint64] struct {
	mu  sync.Mutex
	sum T
}

func (c *counter[T]) Add(delta T) {
	if c == nil {
		println("fatal error: unexpected signal during runtime execution")
		os.Exit(2)
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	c.sum += delta
}

func (c *counter[T]) Value() T {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.sum
}
