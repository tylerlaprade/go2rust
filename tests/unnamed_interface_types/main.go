package main

import (
	"fmt"
	"reflect"
	"strings"
)

type T int

func (t T) String() string { return fmt.Sprintf("T(%d)", int(t)) }
func (T) foo()             {}

type U struct{ s string }

func (u U) String() string { return strings.ToUpper(u.s) }

// is reports whether v's type is X, or implements X when X is an
// interface type.
func is[X any](v any) bool {
	_, ok := v.(X)
	return ok
}

func kind[X any](v any) string {
	switch v.(type) {
	case X:
		return "X"
	case int:
		return "int"
	}
	return "other"
}

func main() {
	// A value of an unnamed interface type, its method, and back to any.
	var s interface{ String() string } = T(3)
	fmt.Println(s.String(), s, s == interface{ String() string }(T(3)))
	var a any = s
	if s2, ok := a.(interface{ String() string }); ok {
		fmt.Println("asserted", s2.String())
	}
	ss := []interface{ String() string }{T(1), U{"u"}}
	for _, x := range ss {
		fmt.Print(x, " ")
	}
	fmt.Println()

	// Its own type in %T and reflect.
	fmt.Printf("%T %T\n", ss, map[string]interface{ foo() }{})
	fmt.Println(reflect.TypeOf((*interface{ foo() })(nil)).Elem(), reflect.TypeOf(ss).Elem().NumMethod())

	// As a type argument, it is matched by what implements it.
	fmt.Println(is[interface{ foo() }](T(1)), is[interface{ foo() }](U{}), is[interface{ String() string }](U{}))
	fmt.Println(kind[interface{ foo() }](T(1)), kind[interface{ foo() }](7), kind[any](7))
}
