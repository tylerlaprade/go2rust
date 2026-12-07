// Goroutines each given a copy of a map's struct value, made in the range
// loop, to change: the map's values stay as they were.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Job struct {
	Name  string
	Tries int
	Log   [2]string
}

func main() {
	jobs := map[string]Job{"build": {Name: "build"}, "test": {Name: "test", Tries: 2}}
	var mu sync.Mutex
	var wg sync.WaitGroup
	var done []Job
	for name, job := range jobs {
		j := job
		j.Tries++
		j.Log[0] = "started " + name
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			done = append(done, j)
			mu.Unlock()
		}()
	}
	wg.Wait()
	sort.Slice(done, func(a, b int) bool { return done[a].Name < done[b].Name })
	fmt.Println(done)
	fmt.Println(jobs["build"], jobs["test"])
}
