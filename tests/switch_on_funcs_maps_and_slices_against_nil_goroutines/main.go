package main

import (
	"fmt"
	"sort"
	"sync"
)

type Middleware func(string) string

// Switches on a func, a map and a slice compare them with nil, on
// goroutines.
func run(mw Middleware, tags map[string]bool, items []int) string {
	out := ""
	switch mw {
	case nil:
		out += "plain"
	default:
		out += mw("wrapped")
	}
	switch tags {
	case nil:
		out += " untagged"
	default:
		out += fmt.Sprint(" tags=", len(tags))
	}
	switch items {
	case nil:
		out += " no items"
	default:
		out += fmt.Sprint(" items=", len(items))
	}
	return out
}

func main() {
	results := make([]string, 3)
	var wg sync.WaitGroup
	inputs := []struct {
		mw    Middleware
		tags  map[string]bool
		items []int
	}{
		{nil, nil, nil},
		{func(s string) string { return "[" + s + "]" }, map[string]bool{"a": true}, []int{}},
		{func(s string) string { return s + "!" }, map[string]bool{}, []int{1, 2}},
	}
	for i, in := range inputs {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			results[i] = run(in.mw, in.tags, in.items)
		}(i)
	}
	wg.Wait()
	sort.Strings(results)
	for _, r := range results {
		fmt.Println(r)
	}
}
