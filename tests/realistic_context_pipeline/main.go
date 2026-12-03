// A program of the everyday kind: a pipeline of a generator and workers
// over channels that stop on a context, results gathered and sorted, a
// mutex-guarded counter, a context deadline, a ticker and sync.Once.
package main

import (
	"context"
	"errors"
	"fmt"
	"sort"
	"strings"
	"sync"
	"time"
)

type Task struct {
	ID   int
	Name string
}

type Result struct {
	TaskID int
	Out    string
	Err    error
}

func generate(ctx context.Context, names []string) <-chan Task {
	out := make(chan Task)
	go func() {
		defer close(out)
		for i, n := range names {
			select {
			case out <- Task{ID: i, Name: n}:
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}

func worker(ctx context.Context, id int, in <-chan Task, out chan<- Result, wg *sync.WaitGroup) {
	defer wg.Done()
	for t := range in {
		var r Result
		r.TaskID = t.ID
		if strings.HasPrefix(t.Name, "bad") {
			r.Err = fmt.Errorf("worker %d: task %q: %w", id%1, t.Name, errBad)
		} else {
			r.Out = strings.ToUpper(t.Name)
		}
		select {
		case out <- r:
		case <-ctx.Done():
			return
		}
	}
}

var errBad = errors.New("bad input")

type Counter struct {
	mu sync.Mutex
	m  map[string]int
}

func (c *Counter) Inc(k string) {
	c.mu.Lock()
	c.m[k]++
	c.mu.Unlock()
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	names := []string{"alpha", "bad1", "gamma", "delta", "bad2", "eps"}
	tasks := generate(ctx, names)
	results := make(chan Result)
	var wg sync.WaitGroup
	for i := 0; i < 3; i++ {
		wg.Add(1)
		go worker(ctx, i, tasks, results, &wg)
	}
	go func() {
		wg.Wait()
		close(results)
	}()
	var all []Result
	for r := range results {
		all = append(all, r)
	}
	sort.Slice(all, func(i, j int) bool { return all[i].TaskID < all[j].TaskID })
	bad := 0
	for _, r := range all {
		if errors.Is(r.Err, errBad) {
			bad++
			fmt.Println(r.TaskID, "error:", r.Err)
			continue
		}
		fmt.Println(r.TaskID, r.Out)
	}
	fmt.Println("bad:", bad)

	c := Counter{m: map[string]int{}}
	var wg2 sync.WaitGroup
	for i := 0; i < 100; i++ {
		wg2.Add(1)
		go func(i int) {
			defer wg2.Done()
			c.Inc([]string{"x", "y"}[i%2])
		}(i)
	}
	wg2.Wait()
	fmt.Println(c.m)

	tctx, tcancel := context.WithTimeout(context.Background(), 30*time.Millisecond)
	defer tcancel()
	select {
	case <-tctx.Done():
		fmt.Println("timed out:", tctx.Err(), errors.Is(tctx.Err(), context.DeadlineExceeded))
	case <-time.After(5 * time.Second):
		fmt.Println("too slow")
	}
	cancel()
	<-ctx.Done()
	fmt.Println(ctx.Err())

	done := make(chan struct{})
	ticker := time.NewTicker(5 * time.Millisecond)
	n := 0
	go func() {
		for range ticker.C {
			n++
			if n == 3 {
				ticker.Stop()
				close(done)
				return
			}
		}
	}()
	<-done
	fmt.Println("ticks", n)
	var once sync.Once
	for i := 0; i < 3; i++ {
		once.Do(func() { fmt.Println("once", i) })
	}
}
