// The rows of a [][]T sorted by goroutines, each through the range variable
// that holds its row: the sorts reach the rows.
package main

import (
	"fmt"
	"sort"
	"sync"
)

func main() {
	groups := [][]int{{3, 1, 2}, {9, 7, 8}, {5}, {6, 4}}
	var wg sync.WaitGroup
	for _, g := range groups {
		wg.Add(1)
		go func() {
			defer wg.Done()
			sort.Slice(g, func(a, b int) bool { return g[a] < g[b] })
		}()
	}
	wg.Wait()
	fmt.Println(groups)

	names := [][]string{{"pear", "apple", "fig"}, {"kiwi", "date"}}
	sorted := make(chan bool, len(names))
	for _, row := range names {
		go func() {
			sort.SliceStable(row, func(a, b int) bool { return len(row[a]) < len(row[b]) })
			sorted <- sort.SliceIsSorted(row, func(a, b int) bool { return len(row[a]) < len(row[b]) })
		}()
	}
	for range names {
		fmt.Println(<-sorted)
	}
	fmt.Println(names)

	var mu sync.Mutex
	for i, g := range groups {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			copy(g, []int{i * 10})
		}()
	}
	wg.Wait()
	fmt.Println(groups)
}
