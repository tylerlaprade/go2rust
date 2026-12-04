package main

import "fmt"

type Point [2]int

type Board struct {
	cells map[string][3]string
}

var corners = map[string][2]int{
	"top-left":     [2]int{0, 0},
	"bottom-right": {7, 7},
}

var named = map[string]Point{"origin": Point{0, 0}, "unit": {1, 1}}

func main() {
	rows := map[int][3]int{0: [3]int{1, 2, 3}, 1: [...]int{4, 5, 6}}
	b := Board{cells: map[string][3]string{"row": [3]string{"x", "o", "x"}}}
	r := rows[1]
	r[0] = 40
	fmt.Println(corners, named, rows, r, b.cells["row"][1])
	grid := map[[2]int]bool{[2]int{1, 2}: true}
	fmt.Println(grid[[2]int{1, 2}], grid[[2]int{2, 1}])
}
