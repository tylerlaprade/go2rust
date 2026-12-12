// Appending past the largest length a slice can have panics, as gc's
// growslice does, also for elements of size zero, whose slices can be
// that long. The append looped over every element instead, and never
// finished. A long slice of empty structs appends in no time.
package main

import "fmt"

type T struct{}

const maxInt = int(^uint(0) >> 1)

func main() {
	s := make([]T, maxInt)
	fmt.Println(panicOf(func() { s = append(s, T{}) }))
	one := make([]T, 1)
	fmt.Println(panicOf(func() { s = append(s, one...) }))
	a := make([]struct{}, maxInt)
	b := make([]struct{}, maxInt)
	fmt.Println(panicOf(func() { _ = append(a, b...) }))
	half := make([]struct{}, maxInt/2)
	c := append(half, half...)
	fmt.Println(len(c) == maxInt-1)
}

func panicOf(f func()) (msg string) {
	defer func() { msg = fmt.Sprint(recover()) }()
	f()
	return "no panic"
}
