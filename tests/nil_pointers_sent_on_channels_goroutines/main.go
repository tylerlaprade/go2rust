package main

import (
	"fmt"
	"sync"
)

type Task struct{ N int }

// Workers stop at a nil task, sent once per worker; select sends one too.
func main() {
	tasks := make(chan *Task)
	results := make(chan int, 10)
	var wg sync.WaitGroup
	const workers = 3
	for w := 0; w < workers; w++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for t := range tasks {
				if t == nil {
					return
				}
				results <- t.N * t.N
			}
		}()
	}
	for i := 1; i <= 4; i++ {
		tasks <- &Task{i}
	}
	for w := 0; w < workers; w++ {
		tasks <- nil
	}
	wg.Wait()
	close(results)
	sum := 0
	for r := range results {
		sum += r
	}
	fmt.Println(sum)
	spare := make(chan *Task, 1)
	select {
	case spare <- nil:
		fmt.Println("sent nil", <-spare == nil)
	default:
		fmt.Println("full")
	}
}
