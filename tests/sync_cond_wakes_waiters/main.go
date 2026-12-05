package main

import (
	"fmt"
	"sort"
	"sync"
)

// A work queue whose consumers sleep on a sync.Cond until an item arrives
// or the queue closes. Put wakes one consumer with Signal; Close wakes them
// all with Broadcast.
type Queue struct {
	mu     sync.Mutex
	cond   *sync.Cond
	items  []int
	closed bool
	waits  int
}

func NewQueue() *Queue {
	q := &Queue{}
	q.cond = sync.NewCond(&q.mu)
	return q
}

func (q *Queue) Put(v int) {
	q.mu.Lock()
	q.items = append(q.items, v)
	q.mu.Unlock()
	q.cond.Signal()
}

func (q *Queue) Close() {
	q.mu.Lock()
	q.closed = true
	q.mu.Unlock()
	q.cond.Broadcast()
}

// Get returns the next item, or false once the queue is closed and empty.
func (q *Queue) Get() (int, bool) {
	q.mu.Lock()
	defer q.mu.Unlock()
	for len(q.items) == 0 && !q.closed {
		q.waits++
		q.cond.Wait()
	}
	if len(q.items) == 0 {
		return 0, false
	}
	v := q.items[0]
	q.items = q.items[1:]
	return v, true
}

func main() {
	q := NewQueue()
	var wg sync.WaitGroup
	results := make([][]int, 3)
	for w := 0; w < 3; w++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for {
				v, ok := q.Get()
				if !ok {
					return
				}
				results[w] = append(results[w], v*v)
			}
		}()
	}
	for i := 1; i <= 9; i++ {
		q.Put(i)
	}
	q.Close()
	wg.Wait()

	var all []int
	for _, r := range results {
		all = append(all, r...)
	}
	sort.Ints(all)
	fmt.Println(all)
	fmt.Println(len(all), "items, queue empty:", len(q.items) == 0)

	// Get on a closed, empty queue returns at once.
	v, ok := q.Get()
	fmt.Println(v, ok)

	// A zero sync.Cond with its locker set after.
	var mu sync.Mutex
	c := sync.Cond{L: &mu}
	done := make(chan string)
	ready := false
	go func() {
		mu.Lock()
		for !ready {
			c.Wait()
		}
		mu.Unlock()
		done <- "woken"
	}()
	mu.Lock()
	ready = true
	c.Broadcast()
	mu.Unlock()
	fmt.Println(<-done)
}
