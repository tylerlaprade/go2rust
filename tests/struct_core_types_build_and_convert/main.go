package main

import "fmt"

type Point struct{ X, Y int }

type Celsius struct{ Degrees float64 }

// A type parameter whose core type is a struct: a literal of it, and a
// conversion to and from the unnamed struct type, as Go allows.
func Make[S ~struct{ X, Y int }](x, y int) S {
	return S{X: x, Y: y}
}

func Sum[S ~struct{ X, Y int }](s S) int {
	p := struct{ X, Y int }(s)
	return p.X + p.Y
}

func Swap[S ~struct{ X, Y int }](s S) S {
	p := struct{ X, Y int }(s)
	return S(struct{ X, Y int }{p.Y, p.X})
}

func Warm[T ~float64, S ~struct{ Degrees T }](d T) S {
	return S{Degrees: d + 1}
}

func main() {
	p := Make[Point](3, 4)
	fmt.Println(p, Sum(p), Swap(p))
	fmt.Printf("%T %+v\n", Make[struct{ X, Y int }](1, 2), Make[struct{ X, Y int }](1, 2))
	fmt.Println(Warm[float64, Celsius](20.5))
}
