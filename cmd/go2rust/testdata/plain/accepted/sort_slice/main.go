package main

import (
	"fmt"
	"math"
	"sort"
)

type row struct {
	name  string
	score int
}

func main() {
	rows := []row{{"c", 2}, {"a", 2}, {"b", 1}}
	sort.Slice(rows, func(i, j int) bool { return rows[i].name < rows[j].name })
	sort.SliceStable(rows, func(i, j int) bool { return rows[i].score > rows[j].score })
	for _, r := range rows {
		fmt.Println(r.name, r.score)
	}
	values := []int{11, 2, 7}
	sort.Slice(values, func(x, y int) bool { return values[x] < values[y] })
	for _, v := range values {
		fmt.Println(v, math.Log10(float64(v)) > 1)
	}
}
