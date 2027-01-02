// A value converted to a generic interface type whose type arguments
// nothing else names, E[T](I[T](x)) or a result thrown away, is of that
// instance (Go's test/typeparam issue47925b and issue48617).
package main

import "fmt"

type Getter[T any] interface{ Get() T }

type Any[T any] interface{}

type box struct{ v int }

func (b box) Get() int { return b.v }

func erase[T any](g Getter[T]) Any[T] {
	return Any[T](Getter[T](g))
}

func main() {
	e := erase[int](box{3})
	fmt.Println(e.(box).v)
	_ = Getter[int](box{4})
	g := Getter[int](box{5})
	fmt.Println(g.Get())
}
