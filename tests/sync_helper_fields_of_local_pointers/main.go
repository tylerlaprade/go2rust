// Methods of sync helpers held in the fields of a struct a local pointer
// points at, l.cond.Wait() and l.wg.Wait(): the wait holds no lock on the
// struct, so the goroutines it waits for can update the struct.
package main

import (
	"fmt"
	"sync"
)

type Ledger struct {
	mu    sync.Mutex
	cond  *sync.Cond
	wg    sync.WaitGroup
	done  int
	notes []string
}

func main() {
	l := &Ledger{}
	l.cond = sync.NewCond(&l.mu)
	for w := 0; w < 3; w++ {
		l.wg.Add(1)
		go func(w int) {
			defer l.wg.Done()
			l.mu.Lock()
			l.done++
			l.notes = append(l.notes, "w")
			l.cond.Broadcast()
			l.mu.Unlock()
		}(w)
	}
	l.mu.Lock()
	for l.done < 3 {
		l.cond.Wait()
	}
	l.mu.Unlock()
	l.wg.Wait()
	l.cond.Signal()
	fmt.Println(l.done, len(l.notes))
}
