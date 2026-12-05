package main

import (
	"errors"
	"fmt"
	"sort"
	"strings"
	"sync"
)

type Job struct {
	ID   int
	Text string
}

type Result struct {
	JobID  int
	Words  int
	Upper  string
	Vowels map[rune]int
	Err    error
}

var errEmpty = errors.New("empty text")

func process(j Job) Result {
	if strings.TrimSpace(j.Text) == "" {
		return Result{JobID: j.ID, Err: fmt.Errorf("job %d: %w", j.ID, errEmpty)}
	}
	vowels := map[rune]int{}
	for _, r := range strings.ToLower(j.Text) {
		switch r {
		case 'a', 'e', 'i', 'o', 'u':
			vowels[r]++
		}
	}
	return Result{JobID: j.ID, Words: len(strings.Fields(j.Text)), Upper: strings.ToUpper(j.Text), Vowels: vowels}
}

type Stats struct {
	mu        sync.Mutex
	processed int
	failed    int
	byWorker  map[int]int
}

func (s *Stats) record(worker int, ok bool) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.processed++
	if !ok {
		s.failed++
	}
	s.byWorker[worker]++
}

func worker(id int, jobs <-chan Job, results chan<- Result, stats *Stats, wg *sync.WaitGroup) {
	defer wg.Done()
	for j := range jobs {
		r := process(j)
		stats.record(id, r.Err == nil)
		results <- r
	}
}

func stage(in <-chan Result, keep func(Result) bool) <-chan Result {
	out := make(chan Result)
	go func() {
		defer close(out)
		for r := range in {
			if keep(r) {
				out <- r
			}
		}
	}()
	return out
}

func main() {
	texts := []string{
		"the quick brown fox",
		"",
		"jumps over the lazy dog",
		"go is a language",
		"   ",
		"rust is another one",
		"channels and goroutines",
		"a e i o u",
	}
	jobs := make(chan Job, len(texts))
	results := make(chan Result)
	stats := &Stats{byWorker: map[int]int{}}
	var wg sync.WaitGroup
	const workers = 3
	for w := 1; w <= workers; w++ {
		wg.Add(1)
		go worker(w, jobs, results, stats, &wg)
	}
	for i, t := range texts {
		jobs <- Job{ID: i + 1, Text: t}
	}
	close(jobs)
	go func() {
		wg.Wait()
		close(results)
	}()

	var failures []error
	var mu sync.Mutex
	ok := stage(results, func(r Result) bool {
		if r.Err != nil {
			mu.Lock()
			failures = append(failures, r.Err)
			mu.Unlock()
			return false
		}
		return true
	})
	long := stage(ok, func(r Result) bool { return r.Words >= 3 })

	var collected []Result
	for r := range long {
		collected = append(collected, r)
	}
	sort.Slice(collected, func(i, j int) bool { return collected[i].JobID < collected[j].JobID })
	for _, r := range collected {
		keys := make([]rune, 0, len(r.Vowels))
		for k := range r.Vowels {
			keys = append(keys, k)
		}
		sort.Slice(keys, func(i, j int) bool { return keys[i] < keys[j] })
		var parts []string
		for _, k := range keys {
			parts = append(parts, fmt.Sprintf("%c=%d", k, r.Vowels[k]))
		}
		fmt.Printf("#%d %-26q words=%d vowels[%s]\n", r.JobID, r.Upper, r.Words, strings.Join(parts, " "))
	}
	sort.Slice(failures, func(i, j int) bool { return failures[i].Error() < failures[j].Error() })
	for _, err := range failures {
		fmt.Println("failed:", err, errors.Is(err, errEmpty))
	}
	total := 0
	for w := 1; w <= workers; w++ {
		total += stats.byWorker[w]
	}
	fmt.Printf("processed=%d failed=%d total=%d workers=%d\n", stats.processed, stats.failed, total, len(stats.byWorker) > 0)
}
