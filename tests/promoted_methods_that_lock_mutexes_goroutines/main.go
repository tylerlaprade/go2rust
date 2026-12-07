package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"

	"example.com/promotedlocks/events"
	"example.com/promotedlocks/store"
)

type Audit struct {
	mu    sync.Mutex
	lines []string
}

func (a *Audit) Record(e events.Event) {
	a.mu.Lock()
	a.lines = append(a.lines, fmt.Sprintf("%v:%s", e.Kind, e.Key))
	a.mu.Unlock()
}

func main() {
	s := store.New[int]()
	var a Audit
	var cmu sync.Mutex
	counts := map[events.Kind]int{}
	s.On(a.Record)
	s.On(func(e events.Event) {
		cmu.Lock()
		counts[e.Kind]++
		cmu.Unlock()
	})
	fmt.Println(s.On(func(events.Event) {}), s.On(func(events.Event) {}))
	var smu sync.Mutex
	var wg sync.WaitGroup
	for i, k := range []string{"a", "b", "c"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			smu.Lock()
			s.Put(k, i*10)
			smu.Unlock()
		}()
	}
	wg.Wait()
	s.Put("a", 3)
	fmt.Println(s.Delete("b"), s.Delete("zz"), s.Keys())
	sort.Strings(a.lines)
	fmt.Println(strings.Join(a.lines, " "), counts[events.Created], counts[events.Updated], counts[events.Deleted])
	fmt.Println(len(s.History), events.MaxListeners)
	close(s.Ch)
	var kinds []string
	for e := range s.Ch {
		kinds = append(kinds, e.Kind.String())
	}
	sort.Strings(kinds)
	fmt.Println(kinds)
}
