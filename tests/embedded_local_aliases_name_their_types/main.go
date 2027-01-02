// An embedded field's type is the type its alias stands for: two local
// aliases both named C make different struct types when they stand for
// different types (Go's test/fixedbugs/issue50190.go).
package main

import "fmt"

type Int = int

type A = struct{ int }
type B = struct{ Int }

func main() {
	var x, y interface{} = A{}, B{}
	fmt.Println(x == y)
	{
		type C = int32
		x = struct{ C }{-1}
	}
	{
		type C = uint32
		y = struct{ C }{7}
	}
	fmt.Println(x == y)
	fmt.Printf("%v %T\n", x, x)
	fmt.Printf("%v %T\n", y, y)
}
