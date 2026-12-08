// A range over a nil pointer to an array visits the array's indexes when it
// binds no value, and panics reading the first element when it does, as
// indexing through the pointer and writing a nil map or slice do.
package main

import (
	"fmt"
	"sync"
)

func shouldPanic(name string, f func()) {
	defer func() {
		fmt.Println(name, recover() != nil)
	}()
	f()
}

func main() {
	var p *[10]int
	s := 0
	for i := range p {
		s += i
	}
	fmt.Println(s, len(p))
	shouldPanic("rangeval", func() {
		for i, v := range p {
			s += i + v
		}
	})
	shouldPanic("index", func() {
		for i := 0; i < len(p); i++ {
			s += p[i]
		}
	})
	var m map[int]int
	shouldPanic("mapwrite", func() { m[2] = 3 })
	var x []int
	shouldPanic("sliceread", func() { s += x[1] })
	shouldPanic("slicewrite", func() { x[2] = s })

	var wg sync.WaitGroup
	wg.Add(1)
	go func() {
		defer wg.Done()
		shouldPanic("goroutine", func() {
			for _, v := range p {
				s += v
			}
		})
	}()
	wg.Wait()
}
