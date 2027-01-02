package main

import (
	"fmt"
	"reflect"

	ap "example/a/p"
	bp "example/b/p"
	"example/gen"
)

type wide[T any] struct{ v T }

func (w wide[T]) Fifteen(a, b, c, d, e, f, g, h, i, j, k, l, m, n T, o int) T { return o2(w.v, n) }

func o2[T any](a, b T) T { return b }

type fifteen[T any] interface {
	Fifteen(a, b, c, d, e, f, g, h, i, j, k, l, m, n T, o int) T
}

func one() (any, any) {
	type T struct{ a int }
	type holder struct{ gen.Box[T] }
	return &holder{}, gen.Empty[T]{}
}

func two(v any) (bool, bool, bool) {
	type T struct{ a int }
	_, a := v.(interface{ Load() T })
	_, b := v.(interface{ Make() T })
	_, c := v.(gen.Empty[T])
	return a, b, c
}

func three() (any, any, func(any) (bool, bool, bool)) {
	{
		type T struct{ b string }
		_ = T{}
	}
	type T struct{ a int }
	type holder struct{ gen.Box[T] }
	return &holder{}, gen.Empty[T]{}, func(v any) (bool, bool, bool) {
		_, a := v.(interface{ Load() T })
		_, b := v.(interface{ Make() T })
		_, c := v.(gen.Empty[T])
		return a, b, c
	}
}

func sameNames() {
	as := []any{ap.Named(), ap.Shape(), ap.Hidden(), ap.Iface(), ap.Empty(), ap.Nested()}
	bs := []any{bp.Named(), bp.Shape(), bp.Hidden(), bp.Iface(), bp.Empty(), bp.Nested()}
	for i := range as {
		fmt.Println(i, "a in a", ap.Is(as[i]))
		fmt.Println(i, "a in b", bp.Is(as[i]))
		fmt.Println(i, "b in a", ap.Is(bs[i]))
		fmt.Println(i, "b in b", bp.Is(bs[i]))
	}
	fmt.Println(reflect.TypeOf(as[0]).Implements(reflect.TypeFor[ap.Loads]()), reflect.TypeOf(as[0]).Implements(reflect.TypeFor[bp.Loads]()))
	h, e := one()
	fmt.Println(two(h))
	fmt.Println(two(e))
	h3, e3, is := three()
	fmt.Println(is(h3))
	fmt.Println(is(e3))
	fmt.Println(is(h))
	fmt.Println(is(e))
	fmt.Println(two(h3))
	fmt.Println(e == e3, e == e)
}

func manyParameters() {
	w := any(wide[int]{1})
	f, ok := w.(fifteen[int])
	fmt.Println(ok, f.Fifteen(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15))
	_, ok = w.(fifteen[string])
	fmt.Println(ok)
	fmt.Println(reflect.TypeOf(w).Implements(reflect.TypeFor[fifteen[int]]()), reflect.TypeOf(w).Implements(reflect.TypeFor[fifteen[string]]()))
}
