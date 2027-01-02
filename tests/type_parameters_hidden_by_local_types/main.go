package main

import "fmt"

func outer[R any, T any](v T, r R) any {
	type box[R any, T any] struct {
		v T
		r R
	}
	return box[T, R]{v: r, r: v}
}

func one[T any](v T) any {
	type pair[T any] struct{ a, b T }
	type own struct {
		t T
		p pair[int]
	}
	return own{v, pair[int]{1, 2}}
}

type whole interface{ ~int }

func arithmetic[T whole](x T) T { return (x*7-3)/2%5<<2 | 1&x ^ -x }

type phantom[T any] int

func inner[T whole]() {
	type own int
	type counted[_ any] int
	type list[T whole] struct{ of []T }
	fmt.Println(arithmetic(own(9)), arithmetic(counted[T](9)), arithmetic(phantom[own](9)))
	var a, b any = list[own]{}, list[T]{}
	fmt.Println(a == nil, fmt.Sprintf("%T", a) == fmt.Sprintf("%T", b))
}

func main() {
	inner[int]()
	inner[phantom[string]]()
	fmt.Println(arithmetic(phantom[bool](9)), arithmetic(9))
	fmt.Printf("%T %+v\n", outer(1, "a"), outer(1, "a"))
	fmt.Printf("%T %+v\n", outer("b", 2.5), outer("b", 2.5))
	fmt.Printf("%T %+v\n", one("x"), one("x"))
	fmt.Println(outer(1, "a") == outer(1, "a"), one(1) == one("1"))
}
