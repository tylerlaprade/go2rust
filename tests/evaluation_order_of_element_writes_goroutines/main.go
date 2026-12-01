package main

import "fmt"

// Go calls the functions of a statement from left to right: the map or the
// index of the target first, then the value or what is appended.
func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	order := ""
	m := map[string]int{"a": 1}
	key := func() string { order += "key "; return "a" }
	operand := func() int { order += "operand "; return 5 }
	pick := func() map[string]int { order += "map "; return m }
	pick()[key()] += operand()
	fmt.Println("compound map assignment:", order, m["a"])

	lists := map[string][]int{"a": {1}}
	value := func() int { order += "value "; return 2 }
	order = ""
	lists[key()] = append(lists[key()], value())
	fmt.Println("append to a slice in a map:", order, lists["a"])

	grid := [][]int{{1}}
	idx := func() int { order += "index "; return 0 }
	order = ""
	grid[idx()] = append(grid[idx()], value())
	fmt.Println("append to an element:", order, len(grid[0]))

	s := []int{1, 2}
	order = ""
	s[idx()] = value()
	fmt.Println("element assignment:", order, s)

	get := func() []int { order += "slice "; return s }
	order = ""
	get()[idx()] = value()
	fmt.Println("element of what a function returned:", order, s)

	table := [][]int{{1, 2}, {3, 4}}
	getTable := func() [][]int { order += "table "; return table }
	order = ""
	getTable()[idx()][idx()] = value()
	fmt.Println("element of a slice of slices that a function returned:", order, table[0][0])

	order = ""
	s = append(s, value(), idx())
	fmt.Println("append:", order, s)

	// []byte(word) makes its slice before clear runs, so the write goes
	// into that slice and word is left empty.
	word := "a"
	clear := func() int { word = ""; return 0 }
	[]byte(word)[clear()] = 'b'
	fmt.Println("element of a converted string:", len(word))
}
