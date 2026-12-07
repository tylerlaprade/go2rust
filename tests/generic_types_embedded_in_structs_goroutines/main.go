// Goroutines calling the promoted methods of a generic type's instance
// embedded in a struct, under the struct's mutex.
package main

import (
	"fmt"
	"sync"
)

type Bag[T any] struct {
	items []T
}

func (b *Bag[T]) Put(v T)   { b.items = append(b.items, v) }
func (b *Bag[T]) Size() int { return len(b.items) }

type Event struct {
	ID   int
	Kind string
}

type Log struct {
	mu sync.Mutex
	Bag[Event]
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
	sum := 0
	for _, e := range l.Bag.items {
		sum += e.ID
	}
	fmt.Println(l.Size(), sum)
}
