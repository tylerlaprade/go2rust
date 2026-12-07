// Goroutines that receive interface{} values, nil among them, and switch
// on each with a nil case.
package main

import (
	"fmt"
	"sort"
	"sync"
)

func describe(v any) string {
	switch v {
	case nil:
		return "missing"
	case 0:
		return "zero"
	case "":
		return "empty"
	}
	return fmt.Sprint(v)
}

func main() {
	inputs := []any{nil, 0, "", 5, "go", nil}
	jobs := make(chan any)
	results := make(chan string, len(inputs))
	var wg sync.WaitGroup
	for w := 0; w < 2; w++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for v := range jobs {
				results <- describe(v)
			}
		}()
	}
	for _, v := range inputs {
		jobs <- v
	}
	close(jobs)
	wg.Wait()
	close(results)
	var got []string
	for r := range results {
		got = append(got, r)
	}
	sort.Strings(got)
	fmt.Println(got)
}
