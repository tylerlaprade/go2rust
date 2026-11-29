// A comma-ok receive into a target that has operands of its own evaluates
// them in Go's order: a type assertion that copies its value runs before
// the receive's call, and of a literal only the calls run first, so a plain
// variable in it is read after the receive. Here a goroutine sends too.
package main

import "fmt"

var v any = 0

func at() int { return 0 }

func g() chan map[string]int {
	v = 1
	ch := make(chan map[string]int, 1)
	ch <- map[string]int{"x": 7}
	return ch
}

var s []map[string]int

func other() []map[string]int { return nil }

func h() chan map[string]int {
	s = []map[string]int{nil}
	ch := make(chan map[string]int, 1)
	ch <- map[string]int{"y": 8}
	return ch
}

func main() {
	maps := make([]map[string]int, 2)
	var ok bool
	maps[v.(int)+at()], ok = <-g()
	fmt.Println(maps[0], maps[1], ok)

	a := []map[string]int{nil}
	s = a
	[2][]map[string]int{s, other()}[at()][0], ok = <-h()
	fmt.Println(a[0], s[0], ok)

	done := make(chan map[string]int)
	go func() { done <- map[string]int{"z": 9} }()
	maps[v.(int)-1], ok = <-done
	fmt.Println(maps[0], ok)
}
