// A type switch's case any, or interface{}, matches every value but nil,
// whichever cases come before it.
package main

import "fmt"

type fooer interface{ foo() }

type myint int

func (myint) foo() {}

func kind(i interface{}) string {
	switch v := i.(type) {
	case fooer:
		return fmt.Sprintf("fooer %v", v)
	case string, int:
		return fmt.Sprintf("string or int %v", v)
	case any:
		return fmt.Sprintf("any %v", v)
	default:
		return "nil"
	}
}

func describe(err error) string {
	switch err.(type) {
	case nil:
		return "no error"
	case interface{}:
		return "some error: " + err.Error()
	}
	return "unreachable"
}

func main() {
	for _, v := range []any{myint(1), "s", 2, 3.5, []int{1}, nil} {
		fmt.Println(kind(v))
	}
	fmt.Println(describe(nil), "|", describe(fmt.Errorf("boom")))
}
