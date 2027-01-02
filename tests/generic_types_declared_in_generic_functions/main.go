package main

import "fmt"

// A generic type declared in a generic function takes the function's
// type arguments as well as its own: T[int] in F[int] and in F[string]
// are two types, as gc names them, main.T[int;int] and
// main.T[string;int].
func F[A any](a A) []any {
	type T[B any] struct {
		a A
		b B
	}
	type Int int
	return []any{T[int]{a, 1}, T[A]{a, a}, Int(2)}
}

func main() {
	x, y := F(1), F("s")
	for _, v := range append(x, y...) {
		fmt.Printf("%T %v\n", v, v)
	}
	fmt.Println(x[0] == y[0], x[0] == F(1)[0], x[2] == y[2], x[2] == F(1)[2])
}
