package main

import "fmt"

type Level int

type Name string

func main() {
	levels := []Level{2, 0, 1}
	p := &levels[0]
	*p += 5
	*p *= 2
	ints := []int{2, 0}
	q := &ints[1]
	*q += 5
	*q++
	*q--
	*q <<= 2
	names := []string{"a", "b"}
	n := &names[1]
	*n += "c"
	typed := []Name{"x"}
	t := &typed[0]
	*t += "y"
	arr := [3]float64{1.5, 2, 3}
	f := &arr[2]
	*f /= 2
	*f++
	fmt.Println(levels, *p, ints, *q, names, *n, typed, arr, *f)
	add := func(d int) { *q += d }
	add(3)
	fmt.Println(ints)
}
