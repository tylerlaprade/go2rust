package main

import (
	"fmt"
	"sort"
	"sync"
)

// sync.NewCond returns a *sync.Cond, which is the Cond's helper itself, as a
// *sync.Mutex is the mutex's: a bounded buffer whose producers wait on
// notFull and consumers on notEmpty, both over one mutex, and which locks
// through c.L; a barrier that one Broadcast opens; and a Cond over an
// RWMutex.

// A bounded buffer: producers wait on notFull, consumers on notEmpty, both
// over one mutex.
type Buffer struct {
	mu       sync.Mutex
	notEmpty *sync.Cond
	notFull  *sync.Cond
	items    []int
	cap      int
}

func NewBuffer(n int) *Buffer {
	b := &Buffer{cap: n}
	b.notEmpty = sync.NewCond(&b.mu)
	b.notFull = sync.NewCond(&b.mu)
	return b
}

func (b *Buffer) Put(v int) {
	b.mu.Lock()
	for len(b.items) == b.cap {
		b.notFull.Wait()
	}
	b.items = append(b.items, v)
	b.notEmpty.Signal()
	b.mu.Unlock()
}

func (b *Buffer) Take() int {
	b.notEmpty.L.Lock()
	defer b.notEmpty.L.Unlock()
	for len(b.items) == 0 {
		b.notEmpty.Wait()
	}
	v := b.items[0]
	b.items = b.items[1:]
	b.notFull.Signal()
	return v
}

func main() {
	buf := NewBuffer(2)
	var wg sync.WaitGroup
	for p := 0; p < 3; p++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := 0; i < 4; i++ {
				buf.Put(p*10 + i)
			}
		}()
	}
	got := make([]int, 0, 12)
	for i := 0; i < 12; i++ {
		got = append(got, buf.Take())
	}
	wg.Wait()
	sort.Ints(got)
	fmt.Println(got)

	// A barrier: every waiter wakes on one Broadcast.
	var mu sync.Mutex
	ready := false
	start := sync.NewCond(&mu)
	var woke []int
	var done sync.WaitGroup
	arrived := make(chan struct{}, 4)
	for i := 0; i < 4; i++ {
		done.Add(1)
		go func() {
			defer done.Done()
			mu.Lock()
			arrived <- struct{}{}
			for !ready {
				start.Wait()
			}
			woke = append(woke, i)
			mu.Unlock()
		}()
	}
	for i := 0; i < 4; i++ {
		<-arrived
	}
	mu.Lock()
	ready = true
	start.Broadcast()
	mu.Unlock()
	done.Wait()
	sort.Ints(woke)
	fmt.Println(woke)

	var rw sync.RWMutex
	c := sync.NewCond(&rw)
	signaled := make(chan bool)
	go func() {
		rw.Lock()
		c.Wait()
		rw.Unlock()
		signaled <- true
	}()
	for {
		rw.Lock()
		c.Signal()
		rw.Unlock()
		select {
		case v := <-signaled:
			fmt.Println("rw", v)
			return
		default:
		}
	}
}
