package main

import (
	"fmt"
	"iter"
	"reflect"
)

type Box[T any] struct{ v T }
type Fn[T any] func(T) bool
type List[T any] []T
type Pair[K comparable, V any] struct {
	K K
	V V
}

func main() {
	var s iter.Seq[int]
	var s2 iter.Seq2[string, bool]
	fmt.Printf("%T|%T|%T|%T|%T\n", Box[int]{}, Fn[string](nil), List[Box[int]]{}, Pair[string, []int]{}, &Pair[int, any]{})
	fmt.Printf("%T|%T\n", s, s2)
	fmt.Println(reflect.TypeOf(Fn[int](nil)).Name(), reflect.TypeOf(s).String())
	fmt.Printf("%v %+v\n", Pair[string, int]{"a", 1}, Box[string]{"x"})
}
