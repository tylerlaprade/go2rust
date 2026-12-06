// The value of a range over a map of slices is a slice variable of its
// own, read by goroutines the range starts.
package main

import (
	"fmt"
	"sort"
	"sync"
)

type Group struct {
	Name    string
	Members []string
}

func count(s []string) int { return len(s) }

func main() {
	teams := map[string][]string{"red": {"ann", "bob"}, "blue": nil, "green": {"cy"}}
	var mu sync.Mutex
	var wg sync.WaitGroup
	var groups []Group
	total := 0
	for name, members := range teams {
		wg.Add(1)
		go func() {
			defer wg.Done()
			g := Group{name, members}
			n := count(members)
			members = append(members, "late")
			mu.Lock()
			groups = append(groups, g)
			total += n
			mu.Unlock()
		}()
	}
	wg.Wait()
	sort.Slice(groups, func(i, j int) bool { return groups[i].Name < groups[j].Name })
	fmt.Println(groups, total, teams["blue"] == nil, len(teams["red"]))
}
