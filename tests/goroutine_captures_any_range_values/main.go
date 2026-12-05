package main

import (
	"fmt"
	"strings"
	"sync"
)

type job struct {
	ID   int
	Args []string
}

func describe(v any) string {
	switch x := v.(type) {
	case int:
		return fmt.Sprintf("int %d", x*2)
	case string:
		return "string " + strings.ToUpper(x)
	case job:
		return fmt.Sprintf("job %d %v", x.ID, x.Args)
	case nil:
		return "nil"
	}
	return fmt.Sprintf("other %v", v)
}

func main() {
	inputs := []any{1, "two", 3.5, job{7, []string{"-v"}}, nil}
	results := make([]string, len(inputs))
	var wg sync.WaitGroup
	for i, v := range inputs {
		wg.Add(1)
		go func() {
			defer wg.Done()
			results[i] = fmt.Sprintf("%d: %v (%T) -> %s", i, v, v, describe(v))
		}()
	}
	wg.Wait()
	for _, r := range results {
		fmt.Println(r)
	}

	ch := make(chan string, len(inputs))
	for _, v := range inputs {
		go func(label string) {
			ch <- label + describe(v)
		}("> ")
	}
	got := make([]string, 0, len(inputs))
	for range inputs {
		got = append(got, <-ch)
	}
	fmt.Println(len(got))
}
