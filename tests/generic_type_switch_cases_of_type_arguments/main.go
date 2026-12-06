// In a generic function, case T of a type switch matches when the value's
// type is T or, when T is an interface type, when the value implements
// it. An instantiation where T is a type another case names, f[int] with a
// later case int, takes the first case, as Go's typeswitch6.go checks.
package main

import "fmt"

type myint int

func (myint) foo() {}

func f[T any](i interface{}) string {
	switch i.(type) {
	case T:
		return "T"
	case int:
		return "int"
	default:
		return "other"
	}
}

func g[T, U any](i interface{}) string {
	switch x := i.(type) {
	case T, U:
		return fmt.Sprintf("T or U %v", x)
	case string:
		return "string"
	}
	return "none"
}

func main() {
	fmt.Println(f[interface{}](6), f[interface{ foo() }](myint(8)), f[interface{ foo() }](7))
	fmt.Println(f[int](3), f[string](3), f[myint](myint(4)), f[any](nil))
	fmt.Println(g[int, int](1), g[string, int]("s"), g[float64, bool](true), g[int, bool](2.5))
}
