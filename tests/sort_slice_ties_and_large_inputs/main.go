package main

import (
	"fmt"
	"sort"
)

type Entry struct {
	Word  string
	Count int
}

type Index struct {
	entries []Entry
}

// Top sorts by count only, so words with the same count come out in the
// order Go's pdqsort leaves them.
func (ix *Index) Top(n int) []Entry {
	sort.Slice(ix.entries, func(i, j int) bool { return ix.entries[i].Count > ix.entries[j].Count })
	return ix.entries[:n]
}

type Scores []int

func main() {
	words := []string{"go", "rust", "c", "zig", "java", "lisp", "ml", "d", "nim", "ada", "cobol", "perl", "lua", "ruby", "php", "sql"}
	ix := &Index{}
	for i, w := range words {
		ix.entries = append(ix.entries, Entry{w, i % 4})
	}
	fmt.Println(ix.Top(16))

	stable := []Entry{{"b", 2}, {"a", 1}, {"d", 2}, {"c", 1}, {"e", 2}}
	sort.SliceStable(stable, func(i, j int) bool { return stable[i].Count < stable[j].Count })
	fmt.Println(stable)

	big := make([]int, 50000)
	for i := range big {
		big[i] = (i * 7919) % 50021
	}
	less := func(i, j int) bool { return big[i] < big[j] }
	fmt.Println(sort.SliceIsSorted(big, less))
	sort.Slice(big, less)
	fmt.Println(big[0], big[1], big[len(big)-1], sort.SliceIsSorted(big, less))

	scores := Scores{5, 3, 9, 3, 1}
	sort.Slice(scores, func(i, j int) bool { return scores[i] < scores[j] })
	fmt.Println(scores, sort.SliceIsSorted(scores, func(i, j int) bool { return scores[i] < scores[j] }))
}
