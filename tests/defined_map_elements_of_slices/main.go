package main

import (
	"fmt"
	"sort"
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
	for _, r := range rows {
		fmt.Print(get(r, "a"), r["a"], len(r), " ")
		r["seen"] = 1
	}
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
	for i, r := range rows {
		for _, c := range conds {
			fmt.Print(i, c.Col, c.match(r), " ")
		}
	}
	fmt.Println()

	grid := [2]Row{{"x": 1}, nil}
	fmt.Println(grid[0]["x"], grid[1]["x"], len(grid[1]))
}
