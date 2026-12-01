package main

import (
	"fmt"
	"sync"
)

type Level int

func main() {
	levels := []Level{2, 0, 1}
	counts := []int{0, 0}
	var mu sync.Mutex
	var wg sync.WaitGroup
	for i := 0; i < 4; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			p := &levels[i%3]
			*p += Level(i)
			c := &counts[i%2]
			*c++
			*c *= 2
		}(i)
	}
	wg.Wait()
	fmt.Println(levels, counts)

	vals := []int{1, 2}
	wg.Add(1)
	go func() {
		defer wg.Done()
		p := &vals[1]
		*p = *p + 10
		x := *p
		fmt.Println(x)
	}()
	wg.Wait()
	fmt.Println(vals)

	names := []string{"a"}
	n := &names[0]
	*n += "b"
	grid := [2]float64{1, 2}
	g := &grid[1]
	*g *= 1.5
	fmt.Println(names, grid)
}
