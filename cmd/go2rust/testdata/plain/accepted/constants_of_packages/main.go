package main

import (
	"fmt"
	"os"

	"example.org/p_constants_of_packages/limits"
)

const cells = limits.Rows * limits.Columns

const name = "grid"

const wide = 300

func kind(n int64) string {
	switch n {
	case limits.Rows:
		return "rows"
	case limits.Columns + 1:
		return "past"
	case cells:
		return "cells"
	}
	return "other"
}

func share(n int) float64 {
	const parts = 4
	return float64(n) / parts
}

func main() {
	fmt.Println(name, cells, limits.Cells(), limits.Mark, limits.Rows)
	fmt.Printf("%s %d %5d|%03d\n", name, cells, limits.Columns, limits.Rows)
	fmt.Println(kind(6), kind(13), kind(72), kind(1))
	var b byte = limits.Rows + 1
	b += limits.Small
	var w int64 = wide
	fmt.Println(b, w-limits.Rows, share(10) == 2.5, wide&0xff)
	grid := [limits.Rows]int{limits.Rows - 1: limits.Columns}
	fmt.Println(len(grid), grid[limits.Rows-1])
	ages := map[string]int{name: cells}
	ages[name] += limits.Rows
	fmt.Println(ages[name], name+"!")
	if len(ages) == 1 {
		os.Exit(limits.Code)
	}
}
