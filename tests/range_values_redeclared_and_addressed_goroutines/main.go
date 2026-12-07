// Goroutines each get a pointer to their own copy of a range value
// redeclared in the loop body.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Job struct {
	ID   int
	Done bool
}

func main() {
	jobs := []Job{{1, false}, {2, false}, {3, false}}
	var mu sync.Mutex
	var wg sync.WaitGroup
	var done []int
	for _, j := range jobs {
		j := j
		wg.Add(1)
		go func(p *Job) {
			defer wg.Done()
			p.Done = true
			mu.Lock()
			done = append(done, p.ID)
			mu.Unlock()
		}(&j)
	}
	wg.Wait()
	sort.Ints(done)
	fmt.Println(done, jobs[0].Done)
}
