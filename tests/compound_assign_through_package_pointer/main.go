package main

import "fmt"

// A package-level pointer's target updated in place: *p += v, *p++ and
// *p *= v reach the value the pointer points at.
var sink *string

var count *int

var ratio *float64

func update() {
	*sink += " !"
	*count += 2
	*count++
	*count *= 3
	*ratio /= 4
	(*count)--
}

func main() {
	s := "hi"
	sink = &s
	n := 1
	count = &n
	r := 10.0
	ratio = &r
	update()
	p := &s
	*p += "?"
	fmt.Println(s, n, r)
	fmt.Println(*sink, *count, *ratio)
}
