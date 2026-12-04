package main

import (
	"fmt"
	"sync"
)

var counter int

var next = sync.OnceValue(func() int {
	counter++
	return counter * 10
})

func main() {
	fmt.Println(next(), next(), counter)
	f := sync.OnceFunc(func() { counter += 100 })
	f()
	f()
	fmt.Println(counter)
	pair := sync.OnceValues(func() (string, bool) { counter++; return "x", true })
	a, ok := pair()
	b, _ := pair()
	fmt.Println(a, ok, b, counter)
}
