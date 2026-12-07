// Goroutines that run method values packed into a variadic parameter of a
// defined func type: each worker calls the method bound to its receiver.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Job func(int) string

type Worker struct {
	name string
}

func (w *Worker) shout(n int) string  { return fmt.Sprintf("%s:%d!", w.name, n) }
func (w Worker) whisper(n int) string { return fmt.Sprintf("%s:%d.", w.name, n) }

type Pool struct {
	jobs []Job
}

func (p *Pool) Add(jobs ...Job) { p.jobs = append(p.jobs, jobs...) }

func (p *Pool) RunAll(n int) []string {
	var mu sync.Mutex
	var wg sync.WaitGroup
	var out []string
	for _, j := range p.jobs {
		wg.Add(1)
		go func() {
			defer wg.Done()
			r := j(n)
			mu.Lock()
			out = append(out, r)
			mu.Unlock()
		}()
	}
	wg.Wait()
	sort.Strings(out)
	return out
}

func main() {
	a := &Worker{"ann"}
	b := Worker{"bob"}
	p := &Pool{}
	p.Add(a.shout, a.whisper, b.whisper)
	fmt.Println(p.RunAll(7))
	a.name = "amy"
	fmt.Println(p.RunAll(1))
}
