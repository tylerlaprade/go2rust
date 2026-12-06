// The results of sync.OnceValue's func value, called from goroutines, are
// each call's own copy.
package main

import (
	"fmt"
	"sync"
)

type Stats struct {
	Hits  int
	Label string
}

func main() {
	initial := sync.OnceValue(func() Stats { return Stats{Label: "start"} })
	var wg sync.WaitGroup
	results := make([]Stats, 4)
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			s := initial()
			s.Hits += i
			results[i] = s
		}(i)
	}
	wg.Wait()
	fmt.Println(results, initial())
}
