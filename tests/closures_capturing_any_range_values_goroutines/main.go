package main

import (
	"fmt"
	"strings"
	"sync"
)

func run(f func()) { f() }

func main() {
	var wg sync.WaitGroup
	out := make([]string, 5)
	for i, v := range []any{1, "a", 2.5, nil, []int{7}} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			run(func() { out[i] = fmt.Sprintf("%d=%v:%T", i, v, v) })
		}()
	}
	wg.Wait()
	fmt.Println(strings.Join(out, " "))

	results := make(chan string, 3)
	for _, v := range []any{"x", 3, true} {
		go func() {
			describe := func() string { return fmt.Sprint("got ", v) }
			results <- describe()
		}()
	}
	var got []string
	for range 3 {
		got = append(got, <-results)
	}
	for i := 0; i < len(got); i++ {
		for j := i + 1; j < len(got); j++ {
			if got[j] < got[i] {
				got[i], got[j] = got[j], got[i]
			}
		}
	}
	fmt.Println(got)
}
