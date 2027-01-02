package main

import "fmt"

type IntPtr *int
type Name string
type Shape interface{ Area() float64 }
type Square float64

func (s Square) Area() float64 { return float64(s * s) }

func main() {
	n := 7
	var p IntPtr = &n
	q := &n
	// One operand assignable to the other's type.
	fmt.Println(p == q, q != p)

	var a any = Name("x")
	fmt.Println(a == Name("x"), Name("y") != a)

	var sh Shape = Square(2)
	var e any = sh
	fmt.Println(e == sh, sh == Square(2))

	// A tagless switch whose case is an interface-typed boolean.
	var flag any = true
	switch {
	case flag:
		fmt.Println("flag case taken")
	default:
		fmt.Println("default")
	}
	var off any = false
	switch {
	case off:
		fmt.Println("off case taken")
	default:
		fmt.Println("default for off")
	}
}
