// Goroutines that index and slice concatenations in parentheses,
// (prefix + name)[i] and (prefix + name)[n:], each over its own strings.
package main

import (
	"fmt"
	"sort"
	"sync"
)

func main() {
	prefix := "id-"
	names := []string{"ann", "bob", "cy"}
	var mu sync.Mutex
	var wg sync.WaitGroup
	results := map[string]string{}
	for _, name := range names {
		wg.Add(1)
		go func() {
			defer wg.Done()
			code := ""
			for i := 0; i < len(prefix+name); i += 2 {
				code += string((prefix + name)[i])
			}
			tail := (prefix + name)[len(prefix):]
			mu.Lock()
			results[name] = code + ":" + tail
			mu.Unlock()
		}()
	}
	wg.Wait()
	keys := make([]string, 0, len(results))
	for k := range results {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		fmt.Println(k, results[k])
	}
	sums := make(chan int, len(names))
	for _, name := range names {
		go func() {
			total := 0
			for i := range len(name + prefix) {
				total += int((name + prefix)[i])
			}
			sums <- total
		}()
	}
	var all []int
	for range names {
		all = append(all, <-sums)
	}
	sort.Ints(all)
	fmt.Println(all)
}
