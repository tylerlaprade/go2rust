// The rows of a [][]T sorted, searched and copied into through the range
// variable that holds each row: the sorts and writes reach the rows.
package main

import (
	"fmt"
	"slices"
	"sort"
	"strings"
)

func total(xs []int) int {
	s := 0
	for _, x := range xs {
		s += x
	}
	return s
}

func main() {
	groups := [][]int{{3, 1, 2}, {9, 7, 8}, {5}}
	for _, g := range groups {
		sort.SliceStable(g, func(a, b int) bool { return g[a] > g[b] })
		fmt.Println(sort.SliceIsSorted(g, func(a, b int) bool { return g[a] > g[b] }), len(g), cap(g), total(g))
	}
	fmt.Println(groups)
	for i, g := range groups {
		slices.Sort(g)
		fmt.Println(i, slices.Contains(g, 7), slices.Index(g, 2), slices.Max(g), slices.Min(g))
		slices.Reverse(g)
		slices.SortFunc(g, func(a, b int) int { return a - b })
		copy(g, []int{100})
	}
	fmt.Println(groups)
	words := [][]string{{"pear", "apple"}, {"kiwi", "fig", "date"}}
	for _, w := range words {
		sort.Strings(w)
		fmt.Println(strings.Join(w, ","), sort.SearchStrings(w, "fig"), slices.IsSorted(w))
	}
	fmt.Println(words)
}
