// n + "!" of a defined string type, in goroutines: n + n reads one cell
// twice, and each read ends before the next.
package main

import (
	"fmt"
	"strings"
	"sync"
)

type Name string

func (n Name) Twice() Name { return n + n }

type Pair struct{ A, B Name }

func main() {
	names := []Name{"ann", "bob", "cy"}
	out := make([]Name, len(names))
	pairs := make([]Pair, len(names))
	results := make(chan Name, len(names))
	var mu sync.Mutex
	seen := map[Name]Name{}
	var wg sync.WaitGroup
	for i, n := range names {
		wg.Add(1)
		go func(i int, n Name) {
			defer wg.Done()
			out[i] = n + "!" + n
			pairs[i] = Pair{A: n.Twice(), B: "<" + n + ">"}
			switch n + "?" {
			case "bob?":
				results <- Name(strings.ToUpper(string(n + "b")))
			default:
				results <- n + n
			}
			mu.Lock()
			seen[n+"k"] = n + "v"
			mu.Unlock()
		}(i, n)
	}
	wg.Wait()
	close(results)
	var all []string
	for r := range results {
		all = append(all, string(r))
	}
	sorted := strings.Join(sortStrings(all), ",")
	fmt.Println(out, pairs, sorted, seen)
}

func sortStrings(s []string) []string {
	for i := 1; i < len(s); i++ {
		for j := i; j > 0 && s[j] < s[j-1]; j-- {
			s[j], s[j-1] = s[j-1], s[j]
		}
	}
	return s
}
