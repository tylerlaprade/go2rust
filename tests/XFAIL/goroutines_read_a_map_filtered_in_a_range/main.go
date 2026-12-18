package main

import (
	"fmt"
	"sync"
)

func main() {
	const n = 200000
	m := map[int]int{}
	for i := 0; i < n; i++ {
		m[i] = i
	}
	for k := range m {
		if k%4 != 0 {
			delete(m, k)
		}
	}
	want := 0
	for i := 0; i < n; i += 4 {
		want += i
	}
	const readers, rounds = 8, 20
	sums := make([]int, readers)
	found := make([]int, readers)
	var start, done sync.WaitGroup
	start.Add(1)
	for r := 0; r < readers; r++ {
		done.Add(1)
		go func() {
			defer done.Done()
			start.Wait()
			for round := 0; round < rounds; round++ {
				for _, v := range m {
					sums[r] += v
				}
				for i := 0; i < n; i += 4 {
					if v, ok := m[i]; ok && v == i {
						found[r]++
					}
				}
			}
		}()
	}
	start.Done()
	done.Wait()
	for r := 0; r < readers; r++ {
		fmt.Println(sums[r] == rounds*want, found[r] == rounds*(n/4), len(m))
	}
}
