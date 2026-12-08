// A range variable of a defined type goes into an interface as a copy of
// its value, whether the loop ranges over the defined type itself or over a
// type parameter bound to an interface.
package main

import (
	"fmt"
	"sync"
)

type myint int

func (m myint) String() string { return fmt.Sprint("#", int(m)) }

type Stringer interface{ String() string }

func stringify[T Stringer](s []T) (ret []string) {
	for _, v := range s {
		v1 := Stringer(v)
		f1 := T.String
		ret = append(ret, v.String()+v1.String()+f1(v))
	}
	return ret
}

func collect(s []myint) []Stringer {
	var out []Stringer
	for _, v := range s {
		var st Stringer = v
		out = append(out, st, Stringer(v))
	}
	return out
}

func main() {
	fmt.Println(stringify([]myint{1, 2}))
	for _, s := range collect([]myint{3, 5}) {
		fmt.Print(s.String(), " ")
	}
	fmt.Println()

	var wg sync.WaitGroup
	parts := make([][]string, 2)
	for i := range 2 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			parts[i] = stringify([]myint{myint(i)})
		}()
	}
	wg.Wait()
	fmt.Println(parts)
}
