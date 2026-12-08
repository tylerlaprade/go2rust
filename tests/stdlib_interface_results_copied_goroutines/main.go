// A function that returns a variable of a standard library interface,
// fmt.Stringer here, returns a copy of its value, and a type switch
// variable its clause assigns is a new variable, as for the program's own
// interfaces.
package main

import (
	"fmt"
	"sync"
)

type N int

func (n N) String() string { return fmt.Sprintf("N%d", int(n)) }

type Name string

func (n Name) String() string { return "name:" + string(n) }

func ids(s fmt.Stringer) fmt.Stringer { return s }

func first(ss []fmt.Stringer) (fmt.Stringer, int) {
	for i, s := range ss {
		return s, i
	}
	return nil, -1
}

func relabel(s fmt.Stringer) fmt.Stringer {
	switch v := s.(type) {
	case N, Name:
		v = Name("relabeled " + v.String())
		return v
	default:
		return v
	}
}

func main() {
	var s fmt.Stringer = N(4)
	s2 := ids(s)
	s2 = N(8)
	fmt.Println(s, s2)

	list := []fmt.Stringer{N(1), Name("b")}
	var got fmt.Stringer
	var at int
	got, at = first(list)
	got = N(99)
	fmt.Println(list, got, at)

	r := relabel(s)
	fmt.Println(s, r)

	var wg sync.WaitGroup
	out := make([]fmt.Stringer, 2)
	for i := range 2 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			out[i] = relabel(list[i])
		}()
	}
	wg.Wait()
	fmt.Println(out, list)
}
