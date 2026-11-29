// A defined basic type declared in a function of any file is the newtype a
// package-level one is, declared with its basic type when it is spelled
// with a local alias or in parentheses.
package main

import "fmt"

// Holder instantiated with a hoisted local type copies its field.
type Holder[T any] struct{ V T }

// double's parameter shares its name with a type main declares, which is
// hoisted: the binding is renamed so it doesn't shadow the tuple struct.
func double(w int) int { return w * 2 }

func main() {
	type w int
	var small w = 2
	fmt.Println(small, double(int(small)))
	type Base = int
	type Count Base
	type Name (string)
	var c Count = 3
	var n Name = "ann"
	var x any = c
	fmt.Printf("%v %T %v %T %v\n", c+1, x, n, n, len(n))
	h := Holder[Count]{V: c}
	h2 := h
	h2.V = 9
	fmt.Println(h.V, h2.V)
	report()
}
