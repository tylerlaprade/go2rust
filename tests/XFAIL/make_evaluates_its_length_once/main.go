package main

import "fmt"

type reader struct {
	data []int
	pos  int
}

func (r *reader) next() int {
	v := r.data[r.pos]
	r.pos++
	return v
}

// make([]T, n) evaluates n once: a length read from a stream reads one
// value (go/internal/gcimporter reads export data so).
func main() {
	r := &reader{data: []int{2, 3, 4, 5}}
	a := make([]string, r.next())
	b := make([]int, r.next(), r.next()+1)
	fmt.Println(len(a), cap(a), len(b), cap(b), r.pos)
	calls := 0
	n := func() int { calls++; return 3 }
	m := make(map[int]int, n())
	c := make(chan int, n())
	fmt.Println(len(m), cap(c), calls)
}
