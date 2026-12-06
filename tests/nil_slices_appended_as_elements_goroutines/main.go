// append(all, v) to a [][]T with v a nil slice, in goroutines that each
// build their own rows.
package main

import (
	"fmt"
	"sync"
)

type Doc struct {
	Tags []string
}

func main() {
	docs := []Doc{{}, {Tags: []string{"a"}}, {}}
	rows := make([][][]string, len(docs))
	var wg sync.WaitGroup
	for i, d := range docs {
		wg.Add(1)
		go func() {
			defer wg.Done()
			var none []string
			var all [][]string
			all = append(all, d.Tags)
			all = append(all, none, []string{"x"})
			rows[i] = all
		}()
	}
	wg.Wait()
	fmt.Println(rows, rows[0][0] == nil, rows[1][0] == nil, rows[2][1] == nil)
}
