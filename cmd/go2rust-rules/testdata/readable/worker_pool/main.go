package main

import (
	"context"
	"errors"
	"fmt"
	"sync"
	"time"
)

type Job struct {
	ID    int
	Input int
}

type Result struct {
	Job    Job
	Output int
	Err    error
}

var errOdd = errors.New("odd input")

type Stats struct {
	mu       sync.Mutex
	finished int
	failed   int
}

func (s *Stats) record(err error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.finished++
	if err != nil {
		s.failed++
	}
}

func halve(n int) (int, error) {
	if n%2 != 0 {
		return 0, fmt.Errorf("halve %d: %w", n, errOdd)
	}
	return n / 2, nil
}

// worker halves inputs until jobs is closed or ctx is done.
func worker(ctx context.Context, jobs <-chan Job, results chan<- Result, stats *Stats) {
	for {
		select {
		case <-ctx.Done():
			return
		case job, ok := <-jobs:
			if !ok {
				return
			}
			output, err := halve(job.Input)
			stats.record(err)
			results <- Result{Job: job, Output: output, Err: err}
		}
	}
}

func run(inputs []int, workers int) ([]Result, *Stats) {
	ctx, cancel := context.WithTimeout(context.Background(), time.Minute)
	defer cancel()

	jobs := make(chan Job)
	results := make(chan Result, workers)
	stats := &Stats{}

	var wg sync.WaitGroup
	for range workers {
		wg.Add(1)
		go func() {
			defer wg.Done()
			worker(ctx, jobs, results, stats)
		}()
	}
	go func() {
		defer close(jobs)
		for i, input := range inputs {
			jobs <- Job{ID: i, Input: input}
		}
	}()
	// Close results once every worker has returned, which ends the loop below.
	go func() {
		wg.Wait()
		close(results)
	}()

	ordered := make([]Result, len(inputs))
	for result := range results {
		ordered[result.Job.ID] = result
	}
	return ordered, stats
}

func main() {
	results, stats := run([]int{4, 7, 10, 3, 0}, 3)
	for _, r := range results {
		if errors.Is(r.Err, errOdd) {
			fmt.Printf("job %d failed: %v\n", r.Job.ID, r.Err)
			continue
		}
		fmt.Printf("job %d: %d -> %d\n", r.Job.ID, r.Job.Input, r.Output)
	}
	fmt.Println(stats.finished, "finished,", stats.failed, "failed")

	quit := make(chan struct{})
	ticks := make(chan int)
	go func() {
		defer close(ticks)
		for n := 1; ; n++ {
			select {
			case ticks <- n:
			case <-quit:
				return
			}
		}
	}()
	fmt.Println(<-ticks, <-ticks, <-ticks)
	close(quit)

	select {
	case <-time.After(time.Millisecond):
		fmt.Println("timed out")
	case <-make(chan int):
		fmt.Println("never")
	}
}
