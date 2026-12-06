// once.Do(g) with g a func variable, a parameter or a field runs the
// closure g holds, once, from a function or from another closure.
package main

import (
	"fmt"
	"sync"
)

type loader struct {
	once sync.Once
	load func()
}

func runOnce(once *sync.Once, f func()) {
	once.Do(f)
}

func main() {
	var once sync.Once
	count := 0
	g := func() { count++; fmt.Println("g runs") }
	h := func() { once.Do(g) }
	h()
	h()
	once.Do(g)
	fmt.Println("count:", count)

	var other sync.Once
	runOnce(&other, func() { fmt.Println("param runs") })
	runOnce(&other, func() { fmt.Println("never") })

	l := &loader{load: func() { fmt.Println("field func runs") }}
	f := l.load
	l.once.Do(f)
	l.once.Do(f)
}
