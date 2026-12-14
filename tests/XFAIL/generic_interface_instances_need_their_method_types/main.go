package main

import "fmt"

type Getter[T any] interface{ Get() T }

type IntBox struct{ v int }

func (b IntBox) Get() int { return b.v }

type StrBox struct{ v string }

func (b StrBox) Get() string { return b.v }

// An instance of a generic interface in a generic function, Getter[T],
// needs Get to return T: StrBox is not a Getter[int].
func Value[T any](x any) (T, bool) {
	g, ok := x.(Getter[T])
	if !ok {
		var zero T
		return zero, false
	}
	return g.Get(), true
}

func Count[T any](xs []any) int {
	n := 0
	for _, x := range xs {
		switch x.(type) {
		case Getter[T]:
			n++
		}
	}
	return n
}

func main() {
	fmt.Println(Value[int](IntBox{7}))
	fmt.Println(Value[int](StrBox{"s"}))
	fmt.Println(Value[string](StrBox{"s"}))
	xs := []any{IntBox{1}, StrBox{"a"}, IntBox{2}, 3}
	fmt.Println(Count[int](xs), Count[string](xs), Count[bool](xs))
}
