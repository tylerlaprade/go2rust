package main

import (
	"fmt"
	"math"
	"sync"
)

type point struct{ x, y int }

func filled(n int) *sync.Map {
	m := new(sync.Map)
	for i := range n {
		m.Store(i, "old")
	}
	return m
}

func main() {
	m := filled(1000)
	visited := 0
	m.Range(func(k, _ any) bool {
		visited++
		for i := range 1000 {
			if i != k {
				m.Delete(i)
			}
		}
		return true
	})
	fmt.Println("deleted by the first call:", visited)

	m = filled(1000)
	seen := map[any]int{}
	m.Range(func(k, v any) bool {
		if len(seen) == 0 {
			for i := range 1000 {
				m.Store(i, "new")
			}
		}
		seen[v]++
		return true
	})
	fmt.Println("stored by the first call:", seen)

	m = filled(1000)
	seen = map[any]int{}
	m.Range(func(k, v any) bool {
		m.Clear()
		seen[v]++
		return true
	})
	left := 0
	m.Range(func(k, v any) bool { left++; return true })
	fmt.Println("cleared by each call:", seen, "left:", left)

	m = filled(100)
	visits := map[any]int{}
	m.Range(func(k, _ any) bool {
		visits[k]++
		for i := range 100 {
			m.Delete(i)
		}
		for i := range 100 {
			m.Store(99-i, "again")
		}
		return true
	})
	most := 0
	for _, n := range visits {
		most = max(most, n)
	}
	fmt.Println("most visits to one key:", most)

	m = new(sync.Map)
	m.Store(math.NaN(), "not a number")
	m.Store(math.NaN(), "not a number")
	m.Store(point{1, 2}, "a point")
	kinds := map[any]int{}
	m.Range(func(_, v any) bool { kinds[v]++; return true })
	fmt.Println(kinds)

	m = filled(10)
	stopped := 0
	m.Range(func(_, _ any) bool { stopped++; return stopped < 3 })
	fmt.Println("stopped after", stopped)
}
