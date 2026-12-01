package main

import "fmt"

type grid [2]int

type row [3]string

var calls int

// counted counts its calls: len(*counted(p)) is not a constant, so the
// call is made.
func counted(p *[3]int) *[3]int {
	calls++
	return p
}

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
	var ps [1]*[3]int
	fmt.Println(len(*ps[0]))
	n := len(*counted(&[3]int{}))
	fmt.Println(n, calls)
	pick := func(i int) *grid { calls++; return pg }
	n = cap(*pick(0)) + len(*[]*[3]int{&[3]int{}}[len(ps)-1])
	fmt.Println(n, calls)
}
