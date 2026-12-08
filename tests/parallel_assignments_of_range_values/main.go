package main

import "fmt"

type Seg struct {
	From, To int
	Label    string
}

func longest(segs []Seg) (Seg, int, bool) {
	var best Seg
	at, found := -1, false
	for i, s := range segs {
		if !found || s.To-s.From > best.To-best.From {
			best, at, found = s, i, true
		}
	}
	return best, at, found
}

func main() {
	segs := []Seg{{0, 3, "a"}, {1, 9, "b"}, {2, 4, "c"}}
	best, at, ok := longest(segs)
	segs[1].Label = "changed"
	fmt.Println(best, at, ok, segs[1])

	var first, last string
	var n int
	for _, w := range []string{"x", "yy", "zzz"} {
		if first == "" {
			first, n = w, len(w)
		}
		last, n = w, n+len(w)
	}
	fmt.Println(first, last, n)

	grid := [][2]int{{1, 2}, {3, 4}}
	var lo, hi [2]int
	for _, row := range grid {
		lo, hi = hi, row
	}
	grid[1][0] = 99
	fmt.Println(lo, hi, grid)

	byName := map[string]Seg{"p": {5, 6, "p"}, "q": {7, 8, "q"}}
	var keep Seg
	var key string
	for k, v := range byName {
		if k == "q" {
			keep, key = v, k
		}
	}
	keep.Label = "local"
	fmt.Println(key, keep, byName["q"])
}
