// Goroutines filling the rows of a defined slice of maps in a struct
// under a mutex, then printing the struct and its rows.
package main

import (
	"fmt"
	"sync"
)

type Table []map[string]int

type Sheet struct {
	mu   sync.Mutex
	Rows Table
}

func (s *Sheet) Add(row map[string]int) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.Rows = append(s.Rows, row)
}

func main() {
	s := &Sheet{}
	var wg sync.WaitGroup
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			s.Add(map[string]int{"n": 1})
		}()
	}
	wg.Wait()
	fmt.Println(len(s.Rows), s.Rows)
	done := make(chan Table)
	go func() { done <- Table{{"x": 1}} }()
	t := <-done
	fmt.Println(t, Sheet{Rows: t}.Rows)
}
