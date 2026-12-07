// A chain of method calls on a defined integer type whose arguments call,
// run in goroutines that each record the order of their own calls.
package main

import (
	"fmt"
	"strings"
	"sync"
)

type Tally int

type recorder struct {
	mu  sync.Mutex
	log []string
}

func (r *recorder) note(s string) {
	r.mu.Lock()
	r.log = append(r.log, s)
	r.mu.Unlock()
}

var rec = map[int]*recorder{}

func (t Tally) Add(id, n int) Tally {
	rec[id].note(fmt.Sprintf("add%d", n))
	return t + Tally(n)
}

func next(id, n int) int {
	rec[id].note(fmt.Sprintf("next%d", n))
	return n
}

func main() {
	for id := 0; id < 3; id++ {
		rec[id] = &recorder{}
	}
	results := make([]Tally, 3)
	var wg sync.WaitGroup
	for id := 0; id < 3; id++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			var t Tally
			results[id] = t.Add(id, next(id, 1)).Add(id, next(id, id+2))
		}()
	}
	wg.Wait()
	for id := 0; id < 3; id++ {
		fmt.Println(results[id], strings.Join(rec[id].log, " "))
	}
}
