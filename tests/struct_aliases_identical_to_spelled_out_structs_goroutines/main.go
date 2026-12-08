package main

import (
	"fmt"
	"sort"
	"sync"
)

type pos = struct{ x, y int }

func step(p struct{ x, y int }, d pos) struct{ x, y int } {
	return pos{p.x + d.x, p.y + d.y}
}

func main() {
	dirs := []struct{ x, y int }{{1, 0}, {0, 1}, {-1, 0}, {0, -1}}
	out := make(chan pos, len(dirs))
	var wg sync.WaitGroup
	start := pos{5, 5}
	for _, d := range dirs {
		wg.Add(1)
		go func(d pos) {
			defer wg.Done()
			out <- step(start, d)
		}(d)
	}
	wg.Wait()
	close(out)
	seen := map[struct{ x, y int }]bool{}
	var got []pos
	for p := range out {
		seen[p] = true
		got = append(got, p)
	}
	sort.Slice(got, func(i, j int) bool { return got[i].x*10+got[i].y < got[j].x*10+got[j].y })
	fmt.Println(got, seen[pos{6, 5}], seen[struct{ x, y int }{0, 0}])

	var mu sync.Mutex
	visits := map[pos]int{}
	var wg2 sync.WaitGroup
	for i := 0; i < 4; i++ {
		wg2.Add(1)
		go func(i int) {
			defer wg2.Done()
			mu.Lock()
			visits[struct{ x, y int }{i % 2, 0}]++
			mu.Unlock()
		}(i)
	}
	wg2.Wait()
	fmt.Println(visits[pos{0, 0}], visits[pos{1, 0}], len(visits))
}
