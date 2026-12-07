// The value variable of a range over a slice or a map of structs,
// redeclared in the body, it := it, and addressed, &it: each pointer is to
// a copy of its own, which a write through it doesn't share with the
// slice or the map.
package main

import (
	"fmt"
	"sort"
)

type Item struct {
	Name string
	Tags []string
}

func main() {
	items := []Item{{"c", nil}, {"d", nil}}
	var ps []*Item
	for _, it := range items {
		it := it
		ps = append(ps, &it)
	}
	ps[0].Name = "C"
	fmt.Println(items[0].Name, ps[0].Name, ps[1].Name)

	m := map[string]Item{"a": {"apple", []string{"x"}}, "b": {"banana", nil}}
	var ptrs []*Item
	for _, it := range m {
		if it.Name != "" {
			it := it
			ptrs = append(ptrs, &it)
		}
	}
	sort.Slice(ptrs, func(i, j int) bool { return ptrs[i].Name < ptrs[j].Name })
	ptrs[0].Name = "APPLE"
	fmt.Println(len(ptrs), ptrs[0].Name, ptrs[1].Name, m["a"].Name)

	grid := [][2]int{{1, 2}, {3, 4}}
	var cells []*[2]int
	for _, row := range grid {
		row := row
		cells = append(cells, &row)
	}
	cells[1][0] = 30
	fmt.Println(grid, *cells[0], *cells[1])
}
