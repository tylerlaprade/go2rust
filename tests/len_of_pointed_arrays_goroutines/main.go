package main

import "fmt"

type grid [2]int

type row [3]string

// len and cap of an array a pointer points to are the array's length, a
// constant: the pointer is not evaluated, so a nil one does not panic
// (#546).
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	gr := grid{7, 8}
	pg := &gr
	var nilGrid *grid
	pa := &[4]int{1, 2, 3, 4}
	rows := []row{{"a", "b", "c"}}
	pr := &rows[0]
	fmt.Println((*pg)[1], len(*pg), len(gr), cap(*pg))
	fmt.Println(len(*nilGrid), len(*pa), len(pa), len(*pr))
	total := 0
	for i := 0; i < len(*pa); i++ {
		total += (*pa)[i]
	}
	fmt.Println(total)
}
