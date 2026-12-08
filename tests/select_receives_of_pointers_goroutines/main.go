package main

import (
	"fmt"
	"sort"
	"sync"
	"time"
)

type Job struct {
	ID     int
	Result string
}

// Workers select pointers to jobs off a queue, fill them in and hand them
// back on another channel of pointers.
func main() {
	queue := make(chan *Job)
	done := make(chan *Job)
	quit := make(chan struct{})
	var wg sync.WaitGroup
	for w := 0; w < 3; w++ {
		wg.Add(1)
		go func(w int) {
			defer wg.Done()
			for {
				select {
				case j, ok := <-queue:
					if !ok {
						return
					}
					j.Result = fmt.Sprintf("job%d", j.ID*j.ID)
					done <- j
				case <-quit:
					return
				}
			}
		}(w)
	}
	jobs := []*Job{{ID: 1}, {ID: 2}, {ID: 3}, {ID: 4}}
	go func() {
		for _, j := range jobs {
			queue <- j
		}
		close(queue)
	}()
	var got []string
	timeout := time.After(5 * time.Second)
	for len(got) < len(jobs) {
		select {
		case j := <-done:
			got = append(got, j.Result)
		case <-timeout:
			fmt.Println("timeout")
			return
		}
	}
	close(quit)
	wg.Wait()
	sort.Strings(got)
	fmt.Println(got, jobs[2].Result)
}
