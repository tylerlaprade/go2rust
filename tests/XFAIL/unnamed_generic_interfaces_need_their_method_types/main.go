package main

import "fmt"

type myint int

func (x myint) foo() int { return int(x) }

type myfloat float64

func (x myfloat) foo() float64 { return float64(x) }

// In a generic function, an unnamed interface whose method mentions a
// type parameter needs the method of that type: a myfloat is not an
// interface{ foo() int }.
func f[T any](i any) {
	switch x := i.(type) {
	case interface{ foo() T }:
		fmt.Println("fooer", x.foo())
	default:
		fmt.Println("other")
	}
	if _, ok := i.(interface{ foo() T }); ok {
		fmt.Println("asserted")
	}
}

func main() {
	f[int](myint(6))
	f[int](myfloat(7))
	f[float64](myint(8))
	f[float64](myfloat(9))
}
