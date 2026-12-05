// A method of a sync field of a struct that a slice or a map element points
// to, list[i].rw.RLock() or m[k].wg.Add(1), reaches the struct through the
// element's pointer. The goroutine makes the program use thread-safe cells.
package main

import (
	"fmt"
	"sync"
)

type Acc struct {
	mu    sync.Mutex
	rw    sync.RWMutex
	wg    sync.WaitGroup
	reads int
	tags  []string
}

type Bank struct{ list []*Acc }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	b := &Bank{list: []*Acc{{}, {}}}
	b.list[1].reads = 5
	b.list[0].reads++
	b.list[1].tags = append(b.list[1].tags, "x")
	b.list[0].mu.Lock()
	b.list[0].mu.Unlock()
	b.list[1].rw.RLock()
	b.list[1].rw.RUnlock()
	b.list[0].wg.Add(1)
	b.list[0].wg.Done()
	b.list[0].wg.Wait()
	a := b.list[1]
	a.rw.RLock()
	a.rw.RUnlock()
	a.wg.Add(1)
	a.wg.Done()
	m := map[string]*Acc{"k": b.list[0]}
	m["k"].rw.Lock()
	m["k"].rw.Unlock()
	fmt.Println(b.list[0].reads, b.list[1].reads, b.list[1].tags)
}
