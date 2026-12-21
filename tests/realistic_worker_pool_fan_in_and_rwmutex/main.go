package main

import (
	"context"
	"errors"
	"fmt"
	"sort"
	"strings"
	"sync"
	"sync/atomic"
)

type Job struct {
	ID   int
	Text string
}

type Result struct {
	JobID  int
	Words  int
	Upper  string
	Worker int
	Err    error
}

var errEmpty = errors.New("empty job")

func worker(ctx context.Context, id int, jobs <-chan Job, results chan<- Result, processed *atomic.Int64, wg *sync.WaitGroup) {
	defer wg.Done()
	for {
		select {
		case <-ctx.Done():
			return
		case j, ok := <-jobs:
			if !ok {
				return
			}
			r := Result{JobID: j.ID, Worker: id}
			if strings.TrimSpace(j.Text) == "" {
				r.Err = fmt.Errorf("job %d: %w", j.ID, errEmpty)
			} else {
				r.Words = len(strings.Fields(j.Text))
				r.Upper = strings.ToUpper(j.Text)
			}
			processed.Add(1)
			select {
			case results <- r:
			case <-ctx.Done():
				return
			}
		}
	}
}

type Stats struct {
	mu     sync.Mutex
	counts map[string]int
	once   sync.Once
}

func (s *Stats) Add(word string) {
	s.once.Do(func() { s.counts = make(map[string]int) })
	s.mu.Lock()
	defer s.mu.Unlock()
	s.counts[word]++
}

func (s *Stats) Top(n int) []string {
	s.mu.Lock()
	defer s.mu.Unlock()
	type kv struct {
		k string
		v int
	}
	var all []kv
	for k, v := range s.counts {
		all = append(all, kv{k, v})
	}
	sort.Slice(all, func(i, j int) bool {
		if all[i].v != all[j].v {
			return all[i].v > all[j].v
		}
		return all[i].k < all[j].k
	})
	var out []string
	for i := 0; i < n && i < len(all); i++ {
		out = append(out, fmt.Sprintf("%s=%d", all[i].k, all[i].v))
	}
	return out
}

func generate(ctx context.Context, texts []string) <-chan Job {
	out := make(chan Job)
	go func() {
		defer close(out)
		for i, t := range texts {
			select {
			case out <- Job{i, t}:
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}

func fanIn[T any](chans ...<-chan T) <-chan T {
	out := make(chan T)
	var wg sync.WaitGroup
	wg.Add(len(chans))
	for _, c := range chans {
		go func(c <-chan T) {
			defer wg.Done()
			for v := range c {
				out <- v
			}
		}(c)
	}
	go func() { wg.Wait(); close(out) }()
	return out
}

func squares(n int) <-chan int {
	c := make(chan int, 2)
	go func() {
		defer close(c)
		for i := 1; i <= n; i++ {
			c <- i * i
		}
	}()
	return c
}

func main() {
	texts := []string{
		"the quick brown fox",
		"jumps over the lazy dog",
		"   ",
		"the dog barks",
		"a fox is quick and the dog is lazy",
		"",
		"go channels compose nicely",
	}
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()

	jobs := generate(ctx, texts)
	results := make(chan Result)
	var processed atomic.Int64
	var wg sync.WaitGroup
	for w := 1; w <= 3; w++ {
		wg.Add(1)
		go worker(ctx, w, jobs, results, &processed, &wg)
	}
	go func() { wg.Wait(); close(results) }()

	var all []Result
	stats := &Stats{}
	for r := range results {
		all = append(all, r)
		for _, w := range strings.Fields(strings.ToLower(r.Upper)) {
			stats.Add(w)
		}
	}
	sort.Slice(all, func(i, j int) bool { return all[i].JobID < all[j].JobID })
	errs := 0
	for _, r := range all {
		if r.Err != nil {
			errs++
			fmt.Printf("job %d failed: %v (empty: %t)\n", r.JobID, r.Err, errors.Is(r.Err, errEmpty))
			continue
		}
		fmt.Printf("job %d: %d words: %s\n", r.JobID, r.Words, r.Upper)
	}
	fmt.Println("processed:", processed.Load(), "errors:", errs)
	fmt.Println("top words:", stats.Top(5))

	sum := 0
	for v := range fanIn(squares(5), squares(3), squares(4)) {
		sum += v
	}
	fmt.Println("sum of squares:", sum)

	ctx2, cancel2 := context.WithCancel(context.Background())
	cancel2()
	<-ctx2.Done()
	fmt.Println("ctx2:", ctx2.Err(), errors.Is(ctx2.Err(), context.Canceled))

	var mu sync.RWMutex
	shared := map[int]int{}
	var wg2 sync.WaitGroup
	for i := 0; i < 50; i++ {
		wg2.Add(1)
		go func() {
			defer wg2.Done()
			mu.Lock()
			shared[i%7]++
			mu.Unlock()
			mu.RLock()
			_ = shared[0]
			mu.RUnlock()
		}()
	}
	wg2.Wait()
	fmt.Println(shared)

	done := make(chan struct{})
	ticks := make(chan int, 10)
	go func() {
		defer close(done)
		for t := range ticks {
			if t == 3 {
				fmt.Println("got three")
			}
		}
	}()
	for i := 0; i < 5; i++ {
		ticks <- i
	}
	close(ticks)
	<-done
	select {
	case v, ok := <-ticks:
		fmt.Println("closed channel gives", v, ok)
	default:
		fmt.Println("unreachable")
	}
}
