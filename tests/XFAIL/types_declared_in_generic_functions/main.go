package main

import (
	"fmt"
	"reflect"
)

// A type declared in a generic function takes the function's type
// parameters, all of them, as gc's do: its fields may be of them, it
// prints with the type arguments, and two instances' types differ.
func Pairs[T any](xs []T) []any {
	type pair struct {
		i int
		v T
	}
	var out []any
	for i, x := range xs {
		out = append(out, pair{i, x})
	}
	return out
}

func Kinds[K comparable, V any](k K) []any {
	type key struct{ k K }
	type plain struct{ n int }
	type both struct {
		k K
		v V
	}
	return []any{key{k}, plain{1}, both{}}
}

type Stack[T any] struct{ items []T }

func (s *Stack[T]) Push(v T) any {
	type entry struct {
		v     T
		depth int
	}
	s.items = append(s.items, v)
	return entry{v, len(s.items)}
}

func main() {
	a := Pairs([]string{"x", "y"})
	b := Pairs([]float64{1.5})
	fmt.Println(a, b)
	fmt.Printf("%T %T\n", a[0], b[0])
	m := map[any]int{}
	m[a[0]] = 1
	m[b[0]] = 2
	m[a[0]]++
	fmt.Println(len(m), m[a[0]])
	for _, x := range Kinds[string, float64]("a") {
		fmt.Printf("%T %v %s\n", x, x, reflect.TypeOf(x).Name())
	}
	fmt.Println(reflect.TypeOf(Kinds[string, float64]("a")[1]) == reflect.TypeOf(Kinds[int, bool](1)[1]))
	var s Stack[rune]
	s.Push('a')
	fmt.Printf("%v %T\n", s.Push('b'), s.Push('c'))
}
