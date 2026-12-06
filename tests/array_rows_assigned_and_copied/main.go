// A row of an array of arrays, grid[0] = [4]int32{...}, and copy into a row,
// copy(grid[1][:2], ...) and copy(l.counts[level][:level], ...) as
// compress/flate's Huffman code builder does, write the row in place.
package main

import "fmt"

type levels struct {
	counts [4][4]int32
}

func main() {
	var grid [3][4]int32
	grid[0] = [4]int32{1, 2, 3, 4}
	n := copy(grid[1][:2], grid[0][:3])
	copy(grid[2][1:], grid[0][:])
	fmt.Println(n, grid)
	l := &levels{}
	l.counts[0] = [4]int32{5, 6, 7, 8}
	for level := 1; level < 4; level++ {
		copy(l.counts[level][:level], l.counts[level-1][:level])
	}
	fmt.Println(l.counts)
}
