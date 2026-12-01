// make([]any, n) and make([]interface{}, n, c) start with nil interface
// values, each its own (#422).
package main

import "fmt"

func main() {
	a := make([]any, 2)
	b := make([]interface{}, 1, 3)
	a[0] = 1
	b = append(b, "x")
	fmt.Println(a, b, len(a), cap(b))
	c := make([]any, 0, 2)
	c = append(c, 2.5, nil)
	fmt.Println(c, c[1] == nil, a[1] == nil, a[0] == nil)
	n := 3
	d := make([]any, n)
	d[2] = []int{1}
	fmt.Println(d, len(d))
	e := make([]any, len(d))
	e[2] = "s"
	fmt.Println(d, e)
	var grid [][]any
	for i := 0; i < 2; i++ {
		row := make([]any, i+1)
		row[i] = i
		grid = append(grid, row)
	}
	fmt.Println(grid)
	shared := make([]any, 2)
	done := make(chan bool)
	go func() {
		shared[1] = "from goroutine"
		done <- true
	}()
	<-done
	fmt.Println(shared)
}
