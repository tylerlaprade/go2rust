package main

import (
	"fmt"

	"example.com/pointeronlydepg/dep"
)

// A type of another package whose String has a pointer receiver prints as
// it does in its own package: the value through its fields, the pointer
// through String.

func main() {
	// A goroutine makes every variable a locked one.
	done := make(chan string, 1)
	go func() { done <- "started" }()
	fmt.Println(<-done)

	it := dep.Item{N: 3}
	fmt.Println(it, &it)
	var s fmt.Stringer = &it
	fmt.Println(s, s.String())
	var a any = &it
	fmt.Println(a)
	fmt.Printf("%v %+v %s\n", &it, &it, &it)
	items := []*dep.Item{{N: 1}, {N: 2}}
	fmt.Println(items, items[1])
	h := dep.NewHolder(5)
	fmt.Println(h.Ptr, h.Values)
	var b any = h.Values[0]
	fmt.Println(b)
}
