// Goroutines calling a pointer method that changes its struct only by
// calling a method promoted from an embedded field, under the struct's
// mutex: every call's change is kept.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Event struct {
	ID   int
	Kind string
}

type Bag struct {
	items []Event
}

func (b *Bag) Put(v Event) { b.items = append(b.items, v) }
func (b *Bag) Size() int   { return len(b.items) }

type Log struct {
	mu sync.Mutex
	Bag
}

func (l *Log) Record(e Event) {
	l.mu.Lock()
	defer l.mu.Unlock()
	l.Put(e)
}

func main() {
	l := &Log{}
	var wg sync.WaitGroup
	for i := 1; i <= 4; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			l.Record(Event{i, fmt.Sprint("k", i%2)})
		}()
	}
	wg.Wait()
	ids := []int{}
	for _, e := range l.Bag.items {
		ids = append(ids, e.ID)
	}
	sort.Ints(ids)
	fmt.Println(l.Size(), ids)
}
