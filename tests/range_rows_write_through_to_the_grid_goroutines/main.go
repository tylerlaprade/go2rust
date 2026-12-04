package main

import (
	"fmt"
	"strings"
)

type Image struct {
	pixels [][]int
}

func (img *Image) Brighten(by int) {
	for _, row := range img.pixels {
		for x := range row {
			row[x] += by
		}
	}
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	matrix := [][]int{{1, 2}, {3, 4}}
	for _, row := range matrix {
		row[0] *= 10
		row[1] = row[1] + 1
		row[1]++
	}
	grid := [][]string{{"a", "-"}, {"b", "-"}}
	for i, row := range grid {
		row[0] += fmt.Sprint(i)
		row[1] = strings.ToUpper(row[0])
	}
	img := &Image{pixels: [][]int{{0, 5}, {10, 15}}}
	img.Brighten(3)
	fmt.Println(matrix, grid, img.pixels)
}
