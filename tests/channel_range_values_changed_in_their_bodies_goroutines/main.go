package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"
)

type Job struct {
	ID    int
	Tags  [2]string
	Tries int
}

func (j *Job) Retry() { j.Tries++ }

func bump(p *int) { *p += 100 }

func transform[T any](in <-chan T, f func(T) T) []T {
	var out []T
	for v := range in {
		v = f(v)
		out = append(out, v)
	}
	return out
}

func main() {
	ch := make(chan int)
	go func() {
		for i := 1; i <= 3; i++ {
			ch <- i
		}
		close(ch)
	}()
	for v := range ch {
		v *= 10
		v++
		bump(&v)
		fmt.Print(v, " ")
	}
	fmt.Println()

	jobs := make(chan Job)
	results := make(chan Job)
	var wg sync.WaitGroup
	for w := 0; w < 2; w++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := range jobs {
				j.Tags[1] = "seen"
				j.Retry()
				j.Retry()
				label := func() { j.ID += 10 }
				label()
				results <- j
			}
		}()
	}
	go func() {
		jobs <- Job{ID: 1}
		jobs <- Job{ID: 2, Tags: [2]string{"a", "b"}}
		close(jobs)
		wg.Wait()
		close(results)
	}()
	var done []Job
	for j := range results {
		done = append(done, j)
	}
	sort.Slice(done, func(a, b int) bool { return done[a].ID < done[b].ID })
	fmt.Println(done)

	words := make(chan string)
	go func() {
		words <- " go "
		words <- "rust"
		close(words)
	}()
	fmt.Println(transform(words, strings.TrimSpace))

	sel := make(chan int)
	go func() { sel <- 5 }()
	select {
	case n := <-sel:
		n *= 2
		fmt.Println(n)
	}

	var last int
	nums := make(chan int)
	go func() {
		nums <- 7
		nums <- 8
		close(nums)
	}()
	for last = range nums {
		last--
	}
	fmt.Println(last)
}
