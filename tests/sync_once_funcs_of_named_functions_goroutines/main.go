// sync.OnceFunc, OnceValue and OnceValues of a named function, called from
// goroutines, run it once.
package main

import (
	"fmt"
	"sync"
)

var builds int

func buildTables() {
	builds++
}

var buildTablesOnce = sync.OnceFunc(buildTables)

func loadConfig() string {
	return "debug=true"
}

func compute() (int, error) {
	return 42, nil
}

func main() {
	config := sync.OnceValue(loadConfig)
	answer := sync.OnceValues(compute)
	var wg sync.WaitGroup
	results := make([]string, 8)
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			buildTablesOnce()
			n, err := answer()
			results[i] = fmt.Sprintf("%d:%s:%d:%v", i, config(), n, err)
		}(i)
	}
	wg.Wait()
	for _, r := range results {
		fmt.Println(r)
	}
	fmt.Println("builds:", builds)
}
