package main

import (
	"fmt"
	"runtime"
	"sync"
	"sync/atomic"
	"time"
)

var wakings = []struct {
	name string
	wake func(ran func()) func()
}{
	{"a send", func(ran func()) func() {
		c := make(chan bool)
		go func() { <-c; ran() }()
		return func() { c <- true }
	}},
	{"a receive", func(ran func()) func() {
		c := make(chan bool)
		go func() { c <- true; ran() }()
		return func() { <-c }
	}},
	{"a close seen by a select", func(ran func()) func() {
		c, never := make(chan bool), make(chan bool)
		go func() {
			select {
			case <-c:
				ran()
			case <-never:
			}
		}()
		return func() { close(c) }
	}},
	{"an unlock", func(ran func()) func() {
		var m sync.Mutex
		m.Lock()
		go func() { m.Lock(); ran() }()
		return m.Unlock
	}},
	{"a wait group's last done", func(ran func()) func() {
		var w sync.WaitGroup
		w.Add(1)
		go func() { w.Wait(); ran() }()
		return w.Done
	}},
	{"a condition's signal", func(ran func()) func() {
		var m sync.Mutex
		c := sync.NewCond(&m)
		waiting := false
		go func() { m.Lock(); waiting = true; c.Wait(); m.Unlock(); ran() }()
		return func() {
			for m.Lock(); !waiting; m.Lock() {
				m.Unlock()
				time.Sleep(time.Millisecond)
			}
			c.Signal()
			m.Unlock()
		}
	}},
	{"a go statement", func(ran func()) func() {
		return func() { go ran() }
	}},
}

func main() {
	for _, processors := range []int{0, 1} {
		runtime.GOMAXPROCS(processors)
		for _, w := range wakings {
			var ran atomic.Int32
			for range 3 {
				before := ran.Load()
				wake := w.wake(func() { ran.Add(1) })
				time.Sleep(10 * time.Millisecond)
				wake()
				for ran.Load() == before {
				}
			}
			fmt.Printf("woken by %s: %d\n", w.name, ran.Load())
		}
	}
}
