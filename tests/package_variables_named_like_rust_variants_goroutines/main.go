package main

import (
	"errors"
	"fmt"
	"sync"

	"example.com/rustvariantnamesgo/status"
)

var (
	Err  = fmt.Errorf("main: %w", status.Err)
	None = 0
	Ok   = true
	Some = map[string]int{"x": 1}
	mu   sync.Mutex
)

func lookup(k string) (int, error) {
	mu.Lock()
	defer mu.Unlock()
	if v, ok := Some[k]; ok {
		return v, nil
	}
	return None, Err
}

func main() {
	results := make(chan string, 2)
	var wg sync.WaitGroup
	for _, k := range []string{"x", "y"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			v, err := lookup(k)
			results <- fmt.Sprint(k, v, err, errors.Is(err, status.Err), err == Err)
		}()
	}
	wg.Wait()
	close(results)
	got := map[string]bool{}
	for r := range results {
		got[r] = true
	}
	fmt.Println(len(got), got["x1 <nil> false false"], got["y0 main: status: failed true true"])
	done := make(chan bool)
	go func() {
		mu.Lock()
		None = 5
		Ok = !Ok
		status.None = 7
		status.Some = append(status.Some, "c")
		mu.Unlock()
		done <- true
	}()
	<-done
	fmt.Println(None, Ok, status.None, status.Ok, status.Some, status.Check(7), status.Check(1))
}
