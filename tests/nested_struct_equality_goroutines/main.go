// == on a struct compares the structs and arrays of structs its fields
// hold, whether the comparison is written out or reached through a
// comparable type parameter.
package main

import (
	"fmt"
	"sync"
)

type inner struct {
	y int64
	z int32
}

type obj4 struct {
	x int32
	s inner
	a [2]inner
}

type wrapper struct {
	o    obj4
	name string
}

func Index[T comparable](s []T, x T) int {
	for i, v := range s {
		if v == x {
			return i
		}
	}
	return -1
}

func main() {
	a := obj4{1, inner{2, 3}, [2]inner{{4, 5}}}
	b := a
	b.a[1].z = 9
	fmt.Println(a == b, a != obj4{}, a.s == inner{2, 3})
	v := []obj4{a, b}
	fmt.Println(Index(v, b), Index(v, obj4{}))
	w := []wrapper{{a, "a"}, {b, "b"}}
	fmt.Println(Index(w, wrapper{b, "b"}), w[0] == wrapper{a, "a"})

	var wg sync.WaitGroup
	found := make([]int, 2)
	for i := range 2 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			found[i] = Index(v, v[i])
		}()
	}
	wg.Wait()
	fmt.Println(found)
}
