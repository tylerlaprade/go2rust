// x+1, x*2 and -x of a defined integer type are values of the type, boxed
// as such into an interface the type implements.
package main

import "fmt"

type myint int

func (m myint) String() string { return fmt.Sprint("#", int(m)) }

type Stringer interface{ String() string }

func main() {
	x := myint(3)
	a := Stringer(x + 1)
	var b Stringer = x * 2
	c := []Stringer{x - 1, -x}
	fmt.Println(a.String(), b.String(), c[0].String(), c[1].String())
	for _, v := range []myint{7} {
		d := Stringer(v + 1)
		fmt.Println(d.String())
	}
}
