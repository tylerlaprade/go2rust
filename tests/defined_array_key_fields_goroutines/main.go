package main

import (
	"fmt"
	"sync"
)

// A struct with a field of a defined array type is comparable and keys a
// map: the defined array compares its elements (#344). Goroutines count
// keys under a mutex.
type Point struct{ X int }

type Pair [2]Point

type Vec3 [3]int

type K struct{ R Pair }

type Cell struct {
	At   Vec3
	Name string
}

func main() {
	p := map[K]string{}
	p[K{Pair{{1}, {2}}}] = "pair"
	fmt.Println(p, K{} == K{})

	anon := map[struct{ R Pair }]int{}
	anon[struct{ R Pair }{Pair{{3}, {4}}}] = 7
	anon[struct{ R Pair }{Pair{{3}, {4}}}]++
	fmt.Println(len(anon), anon[struct{ R Pair }{Pair{{3}, {4}}}])

	cells := map[Cell]bool{}
	cells[Cell{Vec3{1, 2, 3}, "a"}] = true
	cells[Cell{Vec3{1, 2, 3}, "b"}] = true
	cells[Cell{Vec3{0, 2, 3}, "a"}] = false
	delete(cells, Cell{Vec3{1, 2, 3}, "b"})
	fmt.Println(len(cells), cells[Cell{Vec3{1, 2, 3}, "a"}], Cell{Vec3{1, 2, 3}, "a"} == Cell{Vec3{1, 2, 3}, "a"})

	type G struct{ Pair }
	grids := map[G]int{{Pair{{1}, {2}}}: 1}
	fmt.Println(grids[G{Pair{{1}, {2}}}], len(grids))

	k := K{Pair{{5}, {6}}}
	same := k
	fmt.Println(k == same, k == K{Pair{{5}, {7}}})

	var mu sync.Mutex
	var wg sync.WaitGroup
	counts := map[K]int{}
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			mu.Lock()
			counts[K{Pair{{i % 2}, {9}}}]++
			mu.Unlock()
		}(i)
	}
	wg.Wait()
	fmt.Println(counts)
}
