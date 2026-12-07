// Goroutines started from a func literal whose parameters are named as the
// range variables of the loop around it: each goroutine reads its own
// parameters, and the range variables are untouched.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Job struct {
	ID    int
	Items []int
}

func main() {
	jobs := []Job{{1, []int{5, 3, 4}}, {2, []int{8, 6}}, {3, []int{1}}}
	results := make([]string, len(jobs))
	var wg sync.WaitGroup
	for i, job := range jobs {
		wg.Add(1)
		go func(i int, job Job) {
			defer wg.Done()
			sort.Slice(job.Items, func(i, j int) bool { return job.Items[i] > job.Items[j] })
			sum := 0
			for _, v := range job.Items {
				sum += v
			}
			job.ID *= 10
			results[i] = fmt.Sprint(job.ID, job.Items, sum)
		}(len(jobs)-1-i, job)
		fmt.Println("started", i, job.ID)
	}
	wg.Wait()
	bumped := make(chan Job, len(jobs))
	for i, job := range jobs {
		bump := func(job Job) Job { job.ID += i * 100; return job }
		wg.Add(1)
		go func() {
			defer wg.Done()
			bumped <- bump(job)
		}()
	}
	wg.Wait()
	close(bumped)
	ids := []int{}
	for job := range bumped {
		ids = append(ids, job.ID)
	}
	sort.Ints(ids)
	fmt.Println(ids)
	for i, r := range results {
		fmt.Println(i, r)
	}
	fmt.Println(jobs)

	var mu sync.Mutex
	counts := map[string]int{}
	for _, word := range []string{"a", "b", "a"} {
		wg.Add(1)
		go func(word string) {
			defer wg.Done()
			mu.Lock()
			counts[word+word]++
			mu.Unlock()
		}(word + "!")
	}
	wg.Wait()
	keys := make([]string, 0, len(counts))
	for k := range counts {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		fmt.Println(k, counts[k])
	}
}
