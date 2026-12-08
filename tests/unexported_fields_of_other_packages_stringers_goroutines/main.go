package main

import (
	"fmt"
	"sort"
	"sync"
	"time"
)

type job struct {
	name    string
	took    time.Duration
	Took    time.Duration
	weekday time.Weekday
}

func main() {
	results := make(chan job, 3)
	var wg sync.WaitGroup
	for i, name := range []string{"a", "b", "c"} {
		wg.Add(1)
		go func(i int, name string) {
			defer wg.Done()
			d := time.Duration(i+1) * 250 * time.Millisecond
			results <- job{name: name, took: d, Took: d, weekday: time.Weekday(i)}
		}(i, name)
	}
	wg.Wait()
	close(results)
	var jobs []job
	for j := range results {
		jobs = append(jobs, j)
	}
	sort.Slice(jobs, func(a, b int) bool { return jobs[a].name < jobs[b].name })
	for _, j := range jobs {
		fmt.Printf("%+v %v\n", j, j.weekday)
	}
	fmt.Println(jobs)
}
