package main

import (
	"fmt"
	"sort"
	"sync"
)

type Row map[string]int

type Cond struct {
	Col string
	Min int
}

func (c Cond) match(r Row) bool { return r[c.Col] >= c.Min }

func get(r Row, k string) int { return r[k] }

func main() {
	rows := []Row{{"a": 1}, {"a": 2, "b": 5}}
	var mu sync.Mutex
	var wg sync.WaitGroup
	for _, r := range rows {
		fmt.Print(get(r, "a"), r["a"], len(r), " ")
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			r["seen"] = 1
			mu.Unlock()
		}()
	}
	wg.Wait()
	fmt.Println(rows[1]["b"], len(rows[0]))

	rows[0]["c"] = 9
	delete(rows[1], "a")
	v, ok := rows[1]["zz"]
	fmt.Println(rows[0], rows[1], v, ok)

	var keys []string
	for k := range rows[0] {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	fmt.Println(keys)

	conds := []Cond{{"seen", 1}, {"b", 3}}
	results := make(chan string, 4)
	for i, r := range rows {
		for _, c := range conds {
			wg.Add(1)
			go func() {
				defer wg.Done()
				results <- fmt.Sprint(i, c.Col, c.match(r))
			}()
		}
	}
	wg.Wait()
	close(results)
	var got []string
	for s := range results {
		got = append(got, s)
	}
	sort.Strings(got)
	fmt.Println(got)

	grid := [2]Row{{"x": 1}, nil}
	fmt.Println(grid[0]["x"], grid[1]["x"], len(grid[1]))
}
