// Goroutines each wrapping the func a range variable holds, h = retry(h),
// before calling it: the slice's elements keep their own funcs.
package main

import (
	"errors"
	"fmt"
	"sort"
	"sync"
)

type Task func(attempt int) error

func retry(t Task, times int) Task {
	return func(int) error {
		var err error
		for a := 1; a <= times; a++ {
			if err = t(a); err == nil {
				return nil
			}
		}
		return err
	}
}

func main() {
	tasks := []Task{
		func(a int) error { return nil },
		func(a int) error {
			if a < 3 {
				return errors.New("flaky")
			}
			return nil
		},
		func(a int) error { return fmt.Errorf("always fails on %d", a) },
	}
	results := make([]string, len(tasks))
	var wg sync.WaitGroup
	for i, t := range tasks {
		t = retry(t, 3)
		wg.Add(1)
		go func() {
			defer wg.Done()
			if err := t(0); err != nil {
				results[i] = "error: " + err.Error()
			} else {
				results[i] = "ok"
			}
		}()
	}
	wg.Wait()
	fmt.Println(results)
	direct := make(chan string, len(tasks))
	for _, t := range tasks {
		go func() {
			if err := t(1); err != nil {
				direct <- err.Error()
				return
			}
			direct <- "ok"
		}()
	}
	var got []string
	for range tasks {
		got = append(got, <-direct)
	}
	sort.Strings(got)
	fmt.Println(got)
}
