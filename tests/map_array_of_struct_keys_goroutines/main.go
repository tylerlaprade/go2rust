package main

import (
	"fmt"
	"sync"
)

// A map keyed by an array of structs orders, finds and prints its keys by
// their elements (#363). Goroutines fill one under a mutex.
type K struct{ x int }

type P struct {
	Name string
	N    int
}

type Tag struct{ id int }

func (t Tag) String() string { return fmt.Sprintf("tag%d", t.id) }

func main() {
	arr := map[[2]K]string{{{1}, {2}}: "a"}
	fmt.Println(arr, len(arr))

	pairs := map[[2]P]int{}
	pairs[[2]P{{"b", 2}, {"a", 1}}] = 1
	pairs[[2]P{{"a", 1}, {"b", 2}}] = 2
	pairs[[2]P{{"a", 1}, {"b", 2}}] += 10
	fmt.Println(pairs[[2]P{{"a", 1}, {"b", 2}}], len(pairs))
	delete(pairs, [2]P{{"b", 2}, {"a", 1}})
	fmt.Println(pairs)
	_, ok := pairs[[2]P{{"b", 2}, {"a", 1}}]
	fmt.Println(ok)

	tags := map[[1]Tag]bool{{{7}}: true, {{3}}: false}
	fmt.Println(tags)

	anon := map[[2]struct{ a, b int }]string{{{1, 2}, {3, 4}}: "x"}
	fmt.Println(anon[[2]struct{ a, b int }{{1, 2}, {3, 4}}], len(anon))

	grid := map[[2][2]K]int{{{{1}, {2}}, {{3}, {4}}}: 9}
	fmt.Println(grid[[2][2]K{{{1}, {2}}, {{3}, {4}}}], len(grid))
	fmt.Println(grid)

	// Nested arrays print each level in brackets, at any depth.
	cube := map[[2][1][2]int]string{{{{1, 2}}, {{3, 4}}}: "c", {{{0, 9}}, {{5, 6}}}: "d"}
	fmt.Println(cube)

	// The stored key is a copy: a later write through the key variable
	// leaves it as it was.
	k := [1]K{{1}}
	copies := map[[1]K]int{}
	copies[k] = k[0].x * 10
	k[0].x = 2
	fmt.Println(copies[[1]K{{1}}], len(copies), copies)

	var mu sync.Mutex
	var wg sync.WaitGroup
	seen := map[[2]K]int{}
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			mu.Lock()
			seen[[2]K{{i % 2}, {0}}]++
			mu.Unlock()
		}(i)
	}
	wg.Wait()
	fmt.Println(seen)
}
