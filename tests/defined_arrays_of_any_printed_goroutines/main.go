// A defined array of interface values prints each element as the value it
// holds, alone, in a slice, in a struct and in a map, copies as an array
// does, and gives each element as a copy of the interface value (#616). The
// goroutine makes the program use thread-safe cells.
package main

import "fmt"

type Row [3]any

type Table struct {
	Name string
	Head Row
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	r := Row{1, "b", 2.5}
	r2 := r
	r2[0] = 9
	r2[2] = nil
	fmt.Println(r, r2, len(r))
	rows := []Row{r, r2}
	fmt.Println(rows)
	t := Table{"t", Row{true, 'x', []int{1}}}
	fmt.Println(t)
	fmt.Printf("%v %+v\n", t.Head, t)
	byName := map[string]Row{"a": r}
	fmt.Println(byName)
	var empty Row
	fmt.Println(empty, empty[0] == nil)
	v := r[1]
	r[1] = "changed"
	fmt.Println(v, r[1], r[0] == nil, r2[2] == nil)
	for i, cell := range r {
		fmt.Print(i, ":", cell, " ")
	}
	fmt.Println()
}
