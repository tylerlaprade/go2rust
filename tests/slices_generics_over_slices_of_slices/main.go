// The generic functions of slices called on a slice of slices,
// slices.SortFunc(intervals, func(a, b []int) int {...}), slices.Chunk and
// slices.Reverse of a [][]int, are copied into the program for that type
// as for any other, and so are the program's other slices calls.
package main

import (
	"fmt"
	"slices"
	"strings"
)

func merge(intervals [][]int) [][]int {
	slices.SortFunc(intervals, func(a, b []int) int { return a[0] - b[0] })
	var out [][]int
	for _, iv := range intervals {
		if n := len(out); n > 0 && iv[0] <= out[n-1][1] {
			out[n-1][1] = max(out[n-1][1], iv[1])
		} else {
			out = append(out, []int{iv[0], iv[1]})
		}
	}
	return out
}

func main() {
	fmt.Println(merge([][]int{{8, 10}, {1, 3}, {2, 6}, {15, 18}}))
	chunks := slices.Collect(slices.Chunk([]int{1, 2, 3, 4, 5}, 2))
	fmt.Println(chunks, len(chunks))
	rows := [][]string{{"a"}, {"b", "c"}, {"d", "e", "f"}}
	slices.Reverse(rows)
	long := slices.IndexFunc(rows, func(r []string) bool { return len(r) == 2 })
	fmt.Println(rows, long, slices.ContainsFunc(rows, func(r []string) bool { return strings.Join(r, "") == "def" }))
	words := []string{"pear", "fig", "apple"}
	slices.Sort(words)
	fmt.Println(words, slices.Index(words, "fig"))
}
