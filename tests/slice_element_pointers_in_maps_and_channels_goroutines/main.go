package main

import (
	"fmt"
	"sort"
	"sync"
)

type Item struct {
	Name string
	Qty  int
}

type Store struct {
	mu    sync.Mutex
	stock map[string]*Item
}

func (s *Store) Take(name string, n int) bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	it := s.stock[name]
	if it == nil || it.Qty < n {
		return false
	}
	it.Qty -= n
	return true
}

func main() {
	items := []Item{{"a", 10}, {"b", 4}, {"c", 1}}
	st := &Store{stock: map[string]*Item{}}
	for i := range items {
		st.stock[items[i].Name] = &items[i]
	}
	var wg sync.WaitGroup
	results := make([]bool, 6)
	for i, name := range []string{"a", "a", "b", "b", "c", "c"} {
		wg.Add(1)
		go func(i int, name string) {
			defer wg.Done()
			results[i] = st.Take(name, 3)
		}(i, name)
	}
	wg.Wait()
	ok := 0
	for _, r := range results {
		if r {
			ok++
		}
	}
	fmt.Println(ok, items[0].Qty, items[1].Qty, items[2].Qty)

	work := make(chan *Item)
	done := make(chan string, len(items))
	for w := 0; w < 2; w++ {
		go func() {
			for it := range work {
				it.Qty *= 10
				done <- it.Name
			}
		}()
	}
	for i := range items {
		work <- &items[i]
	}
	close(work)
	var names []string
	for range items {
		names = append(names, <-done)
	}
	sort.Strings(names)
	fmt.Println(names, items, st.stock["b"].Qty)
}
