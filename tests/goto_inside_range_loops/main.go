// A goto in a range loop's body to a label in that body jumps over the
// statements between them, as one in a for loop's body does; a continue
// and a break in the body still name the range loop.
package main

import "fmt"

func find(grid [][]int, target int) (int, int) {
	for i := range grid {
		for j := range grid[i] {
			if grid[i][j] == target {
				goto found
			}
			continue
		found:
			return i, j
		}
	}
	return -1, -1
}

func firstNegative(words map[string][]int) []string {
	var out []string
	for _, k := range []string{"a", "b", "c"} {
		for _, v := range words[k] {
			if v < 0 {
				goto record
			}
			if v > 100 {
				break
			}
			continue
		record:
			out = append(out, fmt.Sprintf("%s:%d", k, v))
			break
		}
	}
	return out
}

func main() {
	fmt.Println(find([][]int{{1, 2}, {3, 4}}, 4))
	fmt.Println(find([][]int{{1}}, 9))
	fmt.Println(firstNegative(map[string][]int{"a": {1, -2, -3}, "b": {200, -1}, "c": {-9}}))
}
