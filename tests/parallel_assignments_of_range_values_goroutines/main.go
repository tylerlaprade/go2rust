package main

import (
	"fmt"
	"sync"
)

type Seg struct {
	From, To int
	Label    string
}

func longest(segs []Seg) (Seg, int) {
	var best Seg
	at := -1
	for i, s := range segs {
		if at < 0 || s.To-s.From > best.To-best.From {
			best, at = s, i
		}
	}
	return best, at
}

func main() {
	groups := [][]Seg{
		{{0, 3, "a"}, {1, 9, "b"}},
		{{2, 4, "c"}, {0, 1, "d"}, {5, 20, "e"}},
	}
	out := make([]Seg, len(groups))
	idx := make([]int, len(groups))
	var wg sync.WaitGroup
	for g, segs := range groups {
		wg.Add(1)
		go func() {
			defer wg.Done()
			out[g], idx[g] = longest(segs)
		}()
	}
	wg.Wait()
	groups[0][1].Label = "changed"
	fmt.Println(out, idx, groups[0][1])

	results := make(chan Seg, 2)
	for _, segs := range groups {
		go func(segs []Seg) {
			var lo, hi Seg
			for _, s := range segs {
				lo, hi = hi, s
			}
			_ = lo
			results <- hi
		}(segs)
	}
	got := map[string]bool{}
	for i := 0; i < 2; i++ {
		got[(<-results).Label] = true
	}
	fmt.Println(got)
}
