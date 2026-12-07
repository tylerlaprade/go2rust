// Goroutines sending on channels through a generic function of another
// package, drained by another: the values arrive as they were sent.
package main

import (
	"fmt"
	"sort"
	"sync"

	"example.com/genericdepchans/dep"
)

func main() {
	ch := make(chan string, 4)
	var wg sync.WaitGroup
	for _, w := range []string{"go", "to", "rust", "!"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			dep.Send(ch, w)
		}()
	}
	wg.Wait()
	close(ch)
	words := dep.Drain(ch)
	sort.Strings(words)
	fmt.Println(words)
	rows := make(chan map[string]int)
	go func() {
		for i := 1; i <= 3; i++ {
			dep.Send(rows, map[string]int{"n": i})
		}
		close(rows)
	}()
	got := dep.Drain(rows)
	fmt.Println(dep.Rows[[]map[string]int]{S: got}.Total("n"))
}
