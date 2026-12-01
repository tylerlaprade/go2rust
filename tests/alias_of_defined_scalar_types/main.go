// An alias of a defined scalar type is that type, its newtype, in a map,
// a slice, a struct field, a parameter and a variable, and so is an alias
// of a function's own defined type (#475).
package main

import "fmt"

type Count int
type Alias = Count

type holder struct{ n Alias }

func double(a Alias) Alias { return a * 2 }

func main() {
	c := Count(1)
	m := map[string]Alias{"a": c}
	fmt.Println(m["a"])
	s := []Alias{c, 2}
	fmt.Println(s, len(s))
	st := holder{n: 5}
	fmt.Println(st.n, double(st.n))
	var a Alias = 3
	fmt.Printf("%v %T\n", a, a)
	func() {
		type Local int
		type LA = Local
		lm := map[string]LA{"x": Local(4)}
		fmt.Println(lm["x"])
	}()
}
