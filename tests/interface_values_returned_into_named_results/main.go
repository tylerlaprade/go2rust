// A function with deferred calls whose named result is an interface{}
// returns interface values into it: x from a case that lists several
// types, and an element of a []any. The result holds the value, which the
// deferred call can read.
package main

import "fmt"

type List []any

func pick(v any, i int) (result any, err error) {
	defer func() {
		if err != nil {
			err = fmt.Errorf("pick: %w", err)
		} else if result == nil {
			result = "empty"
		}
	}()
	switch x := v.(type) {
	case float64, bool, nil:
		return x, nil
	case List:
		return x[i], nil
	}
	return nil, fmt.Errorf("bad %T", v)
}

func main() {
	fmt.Println(pick(1.5, 0))
	fmt.Println(pick(true, 0))
	fmt.Println(pick(nil, 0))
	fmt.Println(pick(List{"a", 2}, 1))
	fmt.Println(pick("s", 0))
}
